#![cfg(feature = "hipsparse")]

//! GPU test for the `hipsparse` module: SpMV (y = A·x) on a small CSR matrix.

#![allow(clippy::undocumented_unsafe_blocks)]

mod common;
use hiprc::hip::safe::{HipContext, HipSlice};
use hiprc::hipsparse::result as rt;
use hiprc::hipsparse::sys;

/// Row-major CSR of a 4x4 matrix: row i holds values (i+1) in every column.
fn csr() -> (Vec<i32>, Vec<i32>, Vec<f64>) {
    let rows = vec![0i32, 4, 8, 12, 16];
    let cols: Vec<i32> = (0..4).flat_map(|_| 0..4).collect();
    let mut values = Vec::new();
    for i in 0..4 {
        for _ in 0..4 {
            values.push((i + 1) as f64);
        }
    }
    (rows, cols, values)
}

#[test]
fn spmv_matches_reference() {
    if common::require_devices(1) || common::require_lib("hipsparse") {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let (row_ptr, col_idx, values) = csr();

    let mut handle = core::mem::MaybeUninit::uninit();
    unsafe {
        rt::hipsparseCreate(handle.as_mut_ptr()).expect("create");
    }
    let handle = unsafe { handle.assume_init() };
    unsafe {
        rt::hipsparseSetStream(handle, stream.hip_stream()).expect("set stream");
        rt::hipsparseSetPointerMode(
            handle,
            sys::hipsparsePointerMode_t::HIPSPARSE_POINTER_MODE_HOST,
        )
        .expect("pointer mode");
    }
    let x_host: Vec<f64> = (0..4).map(|i| (i + 1) as f64).collect();
    let x = stream.clone_htod(&x_host).expect("x");
    let y: HipSlice<f64> = stream.alloc_zeros(4).expect("y");
    let values_dev = stream.clone_htod(&values).expect("values");
    let row_ptr_dev = stream.clone_htod(&row_ptr).expect("row_ptr");
    let col_idx_dev = stream.clone_htod(&col_idx).expect("col_idx");

    let mut mat = core::mem::MaybeUninit::uninit();
    unsafe {
        rt::hipsparseCreateCsr(
            mat.as_mut_ptr(),
            4,
            4,
            16,
            row_ptr_dev.device_ptr_raw().cast(),
            col_idx_dev.device_ptr_raw().cast(),
            values_dev.device_ptr_raw().cast(),
            sys::hipsparseIndexType_t::HIPSPARSE_INDEX_32I,
            sys::hipsparseIndexType_t::HIPSPARSE_INDEX_32I,
            sys::hipsparseIndexBase_t::HIPSPARSE_INDEX_BASE_ZERO,
            sys::hipDataType::HIP_R_64F,
        )
        .expect("create csr");
    }
    let mat = unsafe { mat.assume_init() };

    let mut desc = core::mem::MaybeUninit::uninit();
    unsafe {
        rt::hipsparseCreateDnVec(
            desc.as_mut_ptr(),
            4,
            x.device_ptr_raw().cast(),
            sys::hipDataType::HIP_R_64F,
        )
        .expect("create dnvec x");
    }
    let x_desc = unsafe { desc.assume_init() };

    let mut desc = core::mem::MaybeUninit::uninit();
    unsafe {
        rt::hipsparseCreateDnVec(
            desc.as_mut_ptr(),
            4,
            y.device_ptr_raw().cast(),
            sys::hipDataType::HIP_R_64F,
        )
        .expect("create dnvec y");
    }
    let y_desc = unsafe { desc.assume_init() };

    let alpha = 1.0f64;
    let beta = 0.0f64;
    let mut buffer_size = 0usize;
    unsafe {
        rt::hipsparseSpMV_bufferSize(
            handle,
            sys::hipsparseOperation_t::HIPSPARSE_OPERATION_NON_TRANSPOSE,
            (&alpha as *const f64).cast(),
            mat,
            x_desc,
            (&beta as *const f64).cast(),
            y_desc,
            sys::hipDataType::HIP_R_64F,
            sys::hipsparseSpMVAlg_t::HIPSPARSE_SPMV_ALG_DEFAULT,
            &mut buffer_size,
        )
        .expect("spmv buffer size");
        println!("spmv buffer size: {buffer_size}");
    }
    let buffer: HipSlice<u8> = stream.alloc_zeros(buffer_size.max(1)).expect("buffer");
    let buffer_ptr = if buffer_size == 0 {
        std::ptr::null_mut()
    } else {
        buffer.device_ptr_raw().cast()
    };

    unsafe {
        rt::hipsparseSpMV(
            handle,
            sys::hipsparseOperation_t::HIPSPARSE_OPERATION_NON_TRANSPOSE,
            (&alpha as *const f64).cast(),
            mat,
            x_desc,
            (&beta as *const f64).cast(),
            y_desc,
            sys::hipDataType::HIP_R_64F,
            sys::hipsparseSpMVAlg_t::HIPSPARSE_SPMV_ALG_DEFAULT,
            buffer_ptr,
        )
    }
    .expect("SpMV");
    stream.synchronize().expect("sync");

    let found = stream.clone_dtoh(&y).expect("dtoh");
    // Row i: (i+1) * (1+2+3+4) = (i+1) * 10
    for (index, value) in found.iter().enumerate() {
        let expected = (index + 1) as f64 * 10.0;
        assert!(
            (value - expected).abs() < 1e-12,
            "index {index}: {value} != {expected}"
        );
    }

    unsafe {
        rt::hipsparseDestroySpVec(x_desc).expect("destroy x desc");
        rt::hipsparseDestroyDnVec(y_desc).expect("destroy y desc");
        rt::hipsparseDestroySpMat(mat).expect("destroy mat");
        rt::hipsparseDestroy(handle).expect("destroy handle");
    }
    ctx.check_err().expect("deferred errors");
}
