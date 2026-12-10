//! Safe abstractions around [`crate::hipblaslt::result`] for doing matmul.

use super::{result, result::HipblasLtError, sys};
use crate::hip::{DevicePtr, DevicePtrMut, HipContext, HipSlice, HipStream};
use core::ffi::{c_int, c_void};
use core::mem::{self, size_of};
use std::sync::Arc;

/// Default per-handle workspace size: 4 MiB.
pub const DEFAULT_WORKSPACE_SIZE: usize = 4 * 1024 * 1024;

/// `hipblasOperation_t` values; the transpose attributes are `int32_t`.
const HIPBLAS_OP_N: i32 = 111;
const HIPBLAS_OP_T: i32 = 112;

/// Wrapper around [`sys::hipblasLtHandle_t`].
///
/// 1. Create with [`HipBlasLt::new`].
/// 2. Execute a matmul with [`Matmul::matmul`].
///
/// The handle owns a per-handle workspace and an [`Arc<HipStream>`]; all
/// kernels are launched on that stream.
#[derive(Debug)]
pub struct HipBlasLt {
    handle: sys::hipblasLtHandle_t,
    workspace: Workspace,
    stream: Arc<HipStream>,
}

unsafe impl Send for HipBlasLt {}
unsafe impl Sync for HipBlasLt {}

impl HipBlasLt {
    /// Creates a handle with the default workspace size.
    pub fn new(stream: Arc<HipStream>) -> Result<Self, HipblasLtError> {
        Self::with_workspace_size(stream, DEFAULT_WORKSPACE_SIZE)
    }

    /// Creates a handle with an explicit workspace size in bytes.
    pub fn with_workspace_size(
        stream: Arc<HipStream>,
        workspace_size: usize,
    ) -> Result<Self, HipblasLtError> {
        stream.context().bind_to_thread()?;
        let handle = result::create_handle()?;
        let workspace = match Workspace::new_with_size(stream.clone(), workspace_size) {
            Ok(workspace) => workspace,
            Err(error) => {
                let _ = unsafe { result::destroy_handle(handle) };
                return Err(error.into());
            }
        };
        Ok(Self {
            handle,
            workspace,
            stream,
        })
    }

    /// The raw hipBLASLt handle.
    pub fn handle(&self) -> &sys::hipblasLtHandle_t {
        &self.handle
    }

    /// The per-handle workspace.
    pub fn workspace(&self) -> &Workspace {
        &self.workspace
    }

    /// The stream this handle submits work to.
    pub fn stream(&self) -> &Arc<HipStream> {
        &self.stream
    }
}

impl Drop for HipBlasLt {
    fn drop(&mut self) {
        let handle = mem::replace(&mut self.handle, std::ptr::null_mut());
        if !handle.is_null() {
            let ctx = self.stream.context();
            ctx.record_err(ctx.bind_to_thread());
            ctx.record_err(unsafe { result::destroy_handle(handle) }.map_err(Into::into));
        }
    }
}

/// Device buffer used as hipBLASLt scratch space.
#[derive(Debug, Clone)]
pub struct Workspace {
    pub(crate) buffer: HipSlice<u8>,
    pub(crate) size: usize,
}

impl Workspace {
    /// Allocates a workspace of [`DEFAULT_WORKSPACE_SIZE`] bytes.
    pub fn new(stream: Arc<HipStream>) -> Result<Self, crate::hip::result::HipError> {
        Self::new_with_size(stream, DEFAULT_WORKSPACE_SIZE)
    }

    /// Allocates a workspace of `size` bytes.
    pub fn new_with_size(
        stream: Arc<HipStream>,
        size: usize,
    ) -> Result<Self, crate::hip::result::HipError> {
        stream.context().bind_to_thread()?;
        let buffer = unsafe { stream.alloc::<u8>(size)? };
        Ok(Self { buffer, size })
    }

    /// The workspace size in bytes.
    pub fn size(&self) -> usize {
        self.size
    }

    /// The underlying device buffer.
    pub fn buffer(&self) -> &HipSlice<u8> {
        &self.buffer
    }
}

/// Activation fused into the matmul epilogue.
#[derive(Debug, Clone)]
pub enum Activation {
    Relu,
    Gelu,
}

/// Matrix layout helper.
struct MatrixLayout {
    handle: sys::hipblasLtMatrixLayout_t,
    ctx: Arc<HipContext>,
}

impl MatrixLayout {
    fn new(
        ctx: Arc<HipContext>,
        matrix_type: sys::hipDataType,
        rows: u64,
        cols: u64,
        ld: i64,
    ) -> Result<Self, HipblasLtError> {
        let handle = result::create_matrix_layout(matrix_type, rows, cols, ld)?;
        Ok(Self { handle, ctx })
    }

    fn set_batch(&self, size: c_int, stride: i64) -> Result<(), HipblasLtError> {
        unsafe {
            result::set_matrix_layout_attribute(
                self.handle,
                sys::hipblasLtMatrixLayoutAttribute_t::HIPBLASLT_MATRIX_LAYOUT_BATCH_COUNT,
                (&size as *const c_int).cast(),
                size_of::<c_int>(),
            )?;
            result::set_matrix_layout_attribute(
                self.handle,
                sys::hipblasLtMatrixLayoutAttribute_t::HIPBLASLT_MATRIX_LAYOUT_STRIDED_BATCH_OFFSET,
                (&stride as *const i64).cast(),
                size_of::<i64>(),
            )?;
        }
        Ok(())
    }
}

impl Drop for MatrixLayout {
    fn drop(&mut self) {
        let handle = mem::replace(&mut self.handle, std::ptr::null_mut());
        if !handle.is_null() {
            self.ctx
                .record_err(unsafe { result::destroy_matrix_layout(handle) }.map_err(Into::into));
        }
    }
}

enum Matrix {
    A,
    B,
}

/// Matmul descriptor helper.
struct MatmulDesc {
    handle: sys::hipblasLtMatmulDesc_t,
    ctx: Arc<HipContext>,
}

impl MatmulDesc {
    fn new(
        ctx: Arc<HipContext>,
        compute_type: sys::hipblasComputeType_t,
        scale_type: sys::hipDataType,
    ) -> Result<Self, HipblasLtError> {
        let handle = result::create_matmul_desc(compute_type, scale_type)?;
        Ok(Self { handle, ctx })
    }

    fn set_transpose(&self, transpose: bool, matrix: Matrix) -> Result<(), HipblasLtError> {
        let op = if transpose {
            HIPBLAS_OP_T
        } else {
            HIPBLAS_OP_N
        };
        let attr = match matrix {
            Matrix::A => sys::hipblasLtMatmulDescAttributes_t::HIPBLASLT_MATMUL_DESC_TRANSA,
            Matrix::B => sys::hipblasLtMatmulDescAttributes_t::HIPBLASLT_MATMUL_DESC_TRANSB,
        };
        unsafe {
            result::set_matmul_desc_attribute(
                self.handle,
                attr,
                (&op as *const i32).cast(),
                size_of::<i32>(),
            )
        }
    }

    fn set_epilogue(
        &self,
        act: Option<&Activation>,
        bias_ptr: Option<*const c_void>,
        stride_bias: Option<i64>,
        bias_data_type: sys::hipDataType,
    ) -> Result<(), HipblasLtError> {
        let epilogue = if let Some(bias_ptr) = bias_ptr {
            let epilogue = act
                .map(|act| match act {
                    Activation::Relu => sys::hipblasLtEpilogue_t::HIPBLASLT_EPILOGUE_RELU_BIAS,
                    Activation::Gelu => sys::hipblasLtEpilogue_t::HIPBLASLT_EPILOGUE_GELU_BIAS,
                })
                .unwrap_or(sys::hipblasLtEpilogue_t::HIPBLASLT_EPILOGUE_BIAS);

            unsafe {
                result::set_matmul_desc_attribute(
                    self.handle,
                    sys::hipblasLtMatmulDescAttributes_t::HIPBLASLT_MATMUL_DESC_BIAS_POINTER,
                    (&bias_ptr as *const *const c_void).cast(),
                    size_of::<*const c_void>(),
                )?;
                // Bias is typed as `T`, so declare it instead of relying on
                // the default (the scale type).
                let bias_data_type = bias_data_type as i32;
                result::set_matmul_desc_attribute(
                    self.handle,
                    sys::hipblasLtMatmulDescAttributes_t::HIPBLASLT_MATMUL_DESC_BIAS_DATA_TYPE,
                    (&bias_data_type as *const i32).cast(),
                    size_of::<i32>(),
                )?;
            }

            if let Some(stride_bias) = stride_bias {
                #[cfg(any(
                    feature = "rocm-07140",
                    feature = "rocm-10000",
                    feature = "rocm-10010",
                    feature = "rocm-10020"
                ))]
                unsafe {
                    result::set_matmul_desc_attribute(
                        self.handle,
                        sys::hipblasLtMatmulDescAttributes_t::HIPBLASLT_MATMUL_DESC_BIAS_BATCH_STRIDE,
                        (&stride_bias as *const i64).cast(),
                        size_of::<i64>(),
                    )?;
                }
                #[cfg(not(any(
                    feature = "rocm-07140",
                    feature = "rocm-10000",
                    feature = "rocm-10010",
                    feature = "rocm-10020"
                )))]
                {
                    let _ = stride_bias;
                    return Err(HipblasLtError(
                        sys::hipblasStatus_t::HIPBLAS_STATUS_NOT_SUPPORTED,
                    ));
                }
            }
            epilogue
        } else if let Some(act) = act {
            match act {
                Activation::Relu => sys::hipblasLtEpilogue_t::HIPBLASLT_EPILOGUE_RELU,
                Activation::Gelu => sys::hipblasLtEpilogue_t::HIPBLASLT_EPILOGUE_GELU,
            }
        } else {
            sys::hipblasLtEpilogue_t::HIPBLASLT_EPILOGUE_DEFAULT
        };

        unsafe {
            result::set_matmul_desc_attribute(
                self.handle,
                sys::hipblasLtMatmulDescAttributes_t::HIPBLASLT_MATMUL_DESC_EPILOGUE,
                (&epilogue as *const sys::hipblasLtEpilogue_t).cast(),
                size_of::<sys::hipblasLtEpilogue_t>(),
            )
        }
    }
}

impl Drop for MatmulDesc {
    fn drop(&mut self) {
        let handle = mem::replace(&mut self.handle, std::ptr::null_mut());
        if !handle.is_null() {
            self.ctx
                .record_err(unsafe { result::destroy_matmul_desc(handle) }.map_err(Into::into));
        }
    }
}

/// Matmul heuristic preference helper.
struct MatmulPref {
    handle: sys::hipblasLtMatmulPreference_t,
    ctx: Arc<HipContext>,
}

impl MatmulPref {
    fn new(ctx: Arc<HipContext>) -> Result<Self, HipblasLtError> {
        let handle = result::create_matmul_pref()?;
        Ok(Self { handle, ctx })
    }

    fn set_workspace_size(&self, size: usize) -> Result<(), HipblasLtError> {
        let size = size as u64;
        unsafe {
            result::set_matmul_pref_attribute(
                self.handle,
                sys::hipblasLtMatmulPreferenceAttributes_t::HIPBLASLT_MATMUL_PREF_MAX_WORKSPACE_BYTES,
                (&size as *const u64).cast(),
                size_of::<u64>(),
            )
        }
    }
}

impl Drop for MatmulPref {
    fn drop(&mut self) {
        let handle = mem::replace(&mut self.handle, std::ptr::null_mut());
        if !handle.is_null() {
            self.ctx
                .record_err(unsafe { result::destroy_matmul_pref(handle) }.map_err(Into::into));
        }
    }
}

/// Shared accessors for [`Matmul`].
pub trait MatmulShared {
    /// The underlying hipBLASLt handle.
    fn handle(&self) -> &sys::hipblasLtHandle_t;

    /// The underlying workspace.
    fn workspace(&self) -> &Workspace;

    /// The underlying stream.
    fn stream(&self) -> &Arc<HipStream>;
}

impl MatmulShared for HipBlasLt {
    fn handle(&self) -> &sys::hipblasLtHandle_t {
        &self.handle
    }

    fn workspace(&self) -> &Workspace {
        &self.workspace
    }

    fn stream(&self) -> &Arc<HipStream> {
        &self.stream
    }
}

/// Configuration for [`Matmul`].
#[derive(Debug, Copy, Clone)]
pub struct MatmulConfig {
    pub transa: bool,
    pub transb: bool,
    /// Not supported by hipBLASLt; must be `false`.
    pub transc: bool,
    pub m: u64,
    pub n: u64,
    pub k: u64,
    /// Scale factor; cast to the matrix compute type by `matmul`.
    pub alpha: f64,
    pub lda: i64,
    pub ldb: i64,
    /// Scale factor; cast to the matrix compute type by `matmul`.
    pub beta: f64,
    pub ldc: i64,
    pub stride_a: Option<i64>,
    pub stride_b: Option<i64>,
    pub stride_c: Option<i64>,
    pub stride_bias: Option<i64>,
    pub batch_size: Option<c_int>,
}

/// Matrix multiplication with elements of type `T`.
pub trait Matmul<T>: MatmulShared {
    /// hipBLASLt matrix data type for `T`.
    fn matrix_type() -> sys::hipDataType;

    /// hipBLASLt compute type for `T`.
    fn compute_type() -> sys::hipblasComputeType_t;

    /// Type of `alpha` and `beta`; defaults to f32.
    fn scale_type() -> sys::hipDataType {
        sys::hipDataType::HIP_R_32F
    }

    /// Computes `D = alpha * (A * B) + beta * C` into `c`.
    ///
    /// # Safety
    ///
    /// Slice lengths and leading dimensions must match `cfg`; passing
    /// inconsistent arguments may access out-of-bounds memory.
    unsafe fn matmul<I: DevicePtr<T>, O: DevicePtrMut<T>>(
        &self,
        cfg: MatmulConfig,
        a: &I,
        b: &I,
        c: &mut O,
        bias: Option<&I>,
        act: Option<&Activation>,
    ) -> Result<(), HipblasLtError> {
        if cfg.transc {
            return Err(HipblasLtError(
                sys::hipblasStatus_t::HIPBLAS_STATUS_NOT_SUPPORTED,
            ));
        }

        let stream = self.stream();
        let workspace = self.workspace();
        let ctx = stream.context().clone();

        let (a_rows, a_cols) = if cfg.transa {
            (cfg.k, cfg.m)
        } else {
            (cfg.m, cfg.k)
        };
        let (b_rows, b_cols) = if cfg.transb {
            (cfg.n, cfg.k)
        } else {
            (cfg.k, cfg.n)
        };

        let a_layout =
            MatrixLayout::new(ctx.clone(), Self::matrix_type(), a_rows, a_cols, cfg.lda)?;
        if let (Some(batch_size), Some(stride_a)) = (cfg.batch_size, cfg.stride_a) {
            a_layout.set_batch(batch_size, stride_a)?;
        }

        let b_layout =
            MatrixLayout::new(ctx.clone(), Self::matrix_type(), b_rows, b_cols, cfg.ldb)?;
        if let (Some(batch_size), Some(stride_b)) = (cfg.batch_size, cfg.stride_b) {
            b_layout.set_batch(batch_size, stride_b)?;
        }

        let c_layout = MatrixLayout::new(ctx.clone(), Self::matrix_type(), cfg.m, cfg.n, cfg.ldc)?;
        if let (Some(batch_size), Some(stride_c)) = (cfg.batch_size, cfg.stride_c) {
            c_layout.set_batch(batch_size, stride_c)?;
        }

        let matmul_desc = MatmulDesc::new(ctx.clone(), Self::compute_type(), Self::scale_type())?;
        matmul_desc.set_transpose(cfg.transa, Matrix::A)?;
        matmul_desc.set_transpose(cfg.transb, Matrix::B)?;

        let (bias_ptr, _record_bias) = match bias {
            Some(bias) => {
                let (ptr, guard) = bias.device_ptr(stream);
                (Some(ptr as *const c_void), Some(guard))
            }
            None => (None, None),
        };
        matmul_desc.set_epilogue(act, bias_ptr, cfg.stride_bias, Self::matrix_type())?;

        let matmul_pref = MatmulPref::new(ctx.clone())?;
        matmul_pref.set_workspace_size(workspace.size)?;

        let heuristic = unsafe {
            result::get_matmul_algo_heuristic(
                *self.handle(),
                matmul_desc.handle,
                a_layout.handle,
                b_layout.handle,
                c_layout.handle,
                c_layout.handle,
                matmul_pref.handle,
            )
        }?;

        let (a_ptr, _record_a) = a.device_ptr(stream);
        let (b_ptr, _record_b) = b.device_ptr(stream);
        let (c_ptr, _record_c) = c.device_ptr_mut(stream);
        let (w_ptr, _record_w) = workspace.buffer.device_ptr(stream);

        let alpha32 = cfg.alpha as f32;
        let beta32 = cfg.beta as f32;
        let alpha64 = cfg.alpha;
        let beta64 = cfg.beta;
        let (alpha, beta): (*const c_void, *const c_void) =
            if Self::scale_type() == sys::hipDataType::HIP_R_64F {
                (
                    (&alpha64 as *const f64).cast(),
                    (&beta64 as *const f64).cast(),
                )
            } else {
                (
                    (&alpha32 as *const f32).cast(),
                    (&beta32 as *const f32).cast(),
                )
            };

        unsafe {
            result::matmul(
                *self.handle(),
                matmul_desc.handle,
                alpha,
                a_ptr,
                a_layout.handle,
                b_ptr,
                b_layout.handle,
                beta,
                c_ptr,
                c_layout.handle,
                c_ptr,
                c_layout.handle,
                &heuristic.algo,
                w_ptr,
                workspace.size,
                stream.hip_stream().cast(),
            )
        }
    }
}

impl Matmul<f32> for HipBlasLt {
    fn matrix_type() -> sys::hipDataType {
        sys::hipDataType::HIP_R_32F
    }

    fn compute_type() -> sys::hipblasComputeType_t {
        sys::hipblasComputeType_t::HIPBLAS_COMPUTE_32F
    }
}

impl Matmul<f64> for HipBlasLt {
    fn matrix_type() -> sys::hipDataType {
        sys::hipDataType::HIP_R_64F
    }

    fn compute_type() -> sys::hipblasComputeType_t {
        sys::hipblasComputeType_t::HIPBLAS_COMPUTE_64F
    }

    fn scale_type() -> sys::hipDataType {
        sys::hipDataType::HIP_R_64F
    }
}

#[cfg(feature = "f16")]
impl Matmul<half::f16> for HipBlasLt {
    fn matrix_type() -> sys::hipDataType {
        sys::hipDataType::HIP_R_16F
    }

    fn compute_type() -> sys::hipblasComputeType_t {
        sys::hipblasComputeType_t::HIPBLAS_COMPUTE_32F
    }
}

#[cfg(feature = "f16")]
impl Matmul<half::bf16> for HipBlasLt {
    fn matrix_type() -> sys::hipDataType {
        sys::hipDataType::HIP_R_16BF
    }

    fn compute_type() -> sys::hipblasComputeType_t {
        sys::hipblasComputeType_t::HIPBLAS_COMPUTE_32F
    }
}
