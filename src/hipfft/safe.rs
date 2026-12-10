//! Safe hipFFT plan wrapper.
//!
//! [`HipFft`] owns a classic hipFFT plan and a [`HipStream`]. Plans are
//! created with [`HipFft::plan_1d`], [`HipFft::plan_2d`],
//! [`HipFft::plan_3d`], or [`HipFft::plan_many`], and executed with the
//! matching `exec_*` method.
//!
//! The wrapper is out-of-place: each execution takes distinct input and
//! output slices. In-place transforms, explicit work areas, and the extended
//! `hipfftXt.h` descriptor API are available at the
//! [`result`] level.

use crate::hip::result::HipError;
use crate::hip::safe::{DevicePtr, DevicePtrMut, HipContext, HipStream};
use core::ffi::c_int;
use std::sync::Arc;

use super::result::{self, HipfftError, HipfftResult};
use super::sys;

pub use crate::types::{Complex32, Complex64};
pub use sys::hipfftType;

/// The direction of a complex-to-complex transform.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FftDirection {
    /// Forward transform (negative exponent).
    Forward = -1,
    /// Inverse transform (positive exponent), without normalization.
    Inverse = 1,
}

/// A safe hipFFT plan.
///
/// The plan keeps its stream alive. Dropping the plan destroys the handle;
/// errors from destruction are deferred to the context and can be read with
/// [`HipContext::check_err`].
#[derive(Debug)]
pub struct HipFft {
    handle: sys::hipfftHandle,
    stream: Arc<HipStream>,
}

unsafe impl Send for HipFft {}
unsafe impl Sync for HipFft {}

impl HipFft {
    fn from_plan(
        stream: Arc<HipStream>,
        make_plan: impl FnOnce(sys::hipfftHandle) -> HipfftResult<usize>,
    ) -> HipfftResult<Self> {
        let ctx = stream.context();
        ctx.record_err(ctx.bind_to_thread());

        let handle = result::create()?;
        let setup = make_plan(handle)
            .and_then(|_| unsafe { result::set_stream(handle, stream.hip_stream()) });
        if let Err(error) = setup {
            if let Err(destroy_error) = unsafe { result::destroy(handle) } {
                defer_error(ctx, Err(destroy_error));
            }
            return Err(error);
        }
        Ok(Self { handle, stream })
    }

    /// Creates a one-dimensional plan.
    ///
    /// `batch` is the number of transforms in each execution.
    pub fn plan_1d(
        nx: c_int,
        type_: hipfftType,
        batch: c_int,
        stream: Arc<HipStream>,
    ) -> HipfftResult<Self> {
        Self::from_plan(stream, |handle| unsafe {
            result::make_plan_1d(handle, nx, type_, batch)
        })
    }

    /// Creates a two-dimensional plan (one transform per execution).
    pub fn plan_2d(
        nx: c_int,
        ny: c_int,
        type_: hipfftType,
        stream: Arc<HipStream>,
    ) -> HipfftResult<Self> {
        Self::from_plan(stream, |handle| unsafe {
            result::make_plan_2d(handle, nx, ny, type_)
        })
    }

    /// Creates a three-dimensional plan (one transform per execution).
    pub fn plan_3d(
        nx: c_int,
        ny: c_int,
        nz: c_int,
        type_: hipfftType,
        stream: Arc<HipStream>,
    ) -> HipfftResult<Self> {
        Self::from_plan(stream, |handle| unsafe {
            result::make_plan_3d(handle, nx, ny, nz, type_)
        })
    }

    /// Creates an advanced batched plan.
    ///
    /// `n` describes the transform dimensions and must contain one to three
    /// entries. `inembed` and `onembed` optionally override the physical
    /// input and output layouts; when present they must have the same length
    /// as `n`. Pass `None` for the compact layout. `istride`, `idist`, `ostride`, and `odist` are the
    /// element strides and batch distances of the input and output.
    #[allow(clippy::too_many_arguments)]
    pub fn plan_many(
        n: &[c_int],
        inembed: Option<&[c_int]>,
        istride: c_int,
        idist: c_int,
        onembed: Option<&[c_int]>,
        ostride: c_int,
        odist: c_int,
        type_: hipfftType,
        batch: c_int,
        stream: Arc<HipStream>,
    ) -> HipfftResult<Self> {
        if n.is_empty() || n.len() > 3 {
            return Err(HipfftError(sys::hipfftResult::HIPFFT_INVALID_VALUE));
        }
        if inembed.is_some_and(|v| v.len() < n.len()) || onembed.is_some_and(|v| v.len() < n.len())
        {
            return Err(HipfftError(sys::hipfftResult::HIPFFT_INVALID_VALUE));
        }
        let rank = n.len() as c_int;
        Self::from_plan(stream, |handle| unsafe {
            result::make_plan_many(
                handle,
                rank,
                n.as_ptr() as *mut c_int,
                inembed.map_or(std::ptr::null_mut(), |v| v.as_ptr() as *mut c_int),
                istride,
                idist,
                onembed.map_or(std::ptr::null_mut(), |v| v.as_ptr() as *mut c_int),
                ostride,
                odist,
                type_,
                batch,
            )
        })
    }

    /// The raw plan handle.
    pub fn handle(&self) -> sys::hipfftHandle {
        self.handle
    }

    /// The stream associated with the plan.
    pub fn stream(&self) -> &Arc<HipStream> {
        &self.stream
    }

    /// Associates a different stream with the plan.
    ///
    /// # Safety
    ///
    /// `stream` must belong to the plan's device and have no outstanding
    /// transforms using the plan; the caller must synchronize before rebinding.
    pub unsafe fn set_stream(&mut self, stream: Arc<HipStream>) -> HipfftResult<()> {
        let ctx = stream.context();
        ctx.record_err(ctx.bind_to_thread());
        unsafe { result::set_stream(self.handle, stream.hip_stream())? };
        self.stream = stream;
        Ok(())
    }

    /// Executes a single-precision complex-to-complex transform.
    pub fn exec_c2c<Src: DevicePtrMut<Complex32>, Dst: DevicePtrMut<Complex32>>(
        &self,
        input: &mut Src,
        output: &mut Dst,
        direction: FftDirection,
    ) -> HipfftResult<()> {
        let (idata, _record_src) = input.device_ptr_mut(&self.stream);
        let (odata, _record_dst) = output.device_ptr_mut(&self.stream);
        unsafe {
            result::exec_c2c(
                self.handle,
                idata as *mut sys::hipfftComplex,
                odata as *mut sys::hipfftComplex,
                direction as c_int,
            )
        }
    }

    /// Executes a single-precision real-to-complex transform.
    pub fn exec_r2c<Src: DevicePtr<f32>, Dst: DevicePtrMut<Complex32>>(
        &self,
        input: &Src,
        output: &mut Dst,
    ) -> HipfftResult<()> {
        let (idata, _record_src) = input.device_ptr(&self.stream);
        let (odata, _record_dst) = output.device_ptr_mut(&self.stream);
        unsafe {
            result::exec_r2c(
                self.handle,
                idata as *mut sys::hipfftReal,
                odata as *mut sys::hipfftComplex,
            )
        }
    }

    /// Executes a single-precision complex-to-real transform.
    pub fn exec_c2r<Src: DevicePtrMut<Complex32>, Dst: DevicePtrMut<f32>>(
        &self,
        input: &mut Src,
        output: &mut Dst,
    ) -> HipfftResult<()> {
        let (idata, _record_src) = input.device_ptr_mut(&self.stream);
        let (odata, _record_dst) = output.device_ptr_mut(&self.stream);
        unsafe {
            result::exec_c2r(
                self.handle,
                idata as *mut sys::hipfftComplex,
                odata as *mut sys::hipfftReal,
            )
        }
    }

    /// Executes a double-precision real-to-complex transform.
    pub fn exec_d2z<Src: DevicePtr<f64>, Dst: DevicePtrMut<Complex64>>(
        &self,
        input: &Src,
        output: &mut Dst,
    ) -> HipfftResult<()> {
        let (idata, _record_src) = input.device_ptr(&self.stream);
        let (odata, _record_dst) = output.device_ptr_mut(&self.stream);
        unsafe {
            result::exec_d2z(
                self.handle,
                idata as *mut sys::hipfftDoubleReal,
                odata as *mut sys::hipfftDoubleComplex,
            )
        }
    }

    /// Executes a double-precision complex-to-real transform.
    pub fn exec_z2d<Src: DevicePtrMut<Complex64>, Dst: DevicePtrMut<f64>>(
        &self,
        input: &mut Src,
        output: &mut Dst,
    ) -> HipfftResult<()> {
        let (idata, _record_src) = input.device_ptr_mut(&self.stream);
        let (odata, _record_dst) = output.device_ptr_mut(&self.stream);
        unsafe {
            result::exec_z2d(
                self.handle,
                idata as *mut sys::hipfftDoubleComplex,
                odata as *mut sys::hipfftDoubleReal,
            )
        }
    }

    /// Executes a double-precision complex-to-complex transform.
    pub fn exec_z2z<Src: DevicePtrMut<Complex64>, Dst: DevicePtrMut<Complex64>>(
        &self,
        input: &mut Src,
        output: &mut Dst,
        direction: FftDirection,
    ) -> HipfftResult<()> {
        let (idata, _record_src) = input.device_ptr_mut(&self.stream);
        let (odata, _record_dst) = output.device_ptr_mut(&self.stream);
        unsafe {
            result::exec_z2z(
                self.handle,
                idata as *mut sys::hipfftDoubleComplex,
                odata as *mut sys::hipfftDoubleComplex,
                direction as c_int,
            )
        }
    }
}

impl Drop for HipFft {
    fn drop(&mut self) {
        let handle = std::mem::replace(&mut self.handle, std::ptr::null_mut());
        if handle.is_null() {
            return;
        }
        let ctx = self.stream.context();
        ctx.record_err(ctx.bind_to_thread());
        defer_error(ctx, unsafe { result::destroy(handle) });
    }
}

fn defer_error(ctx: &HipContext, result: HipfftResult<()>) {
    if let Err(error) = result {
        ctx.record_err::<()>(Err(HipError::from(error)));
    }
}
