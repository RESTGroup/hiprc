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

#[test]
fn z_compress_passes_double2_by_value() {
    if common::require_devices(1) || common::require_lib("hipsparse") {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.default_stream();

    let mut handle = core::mem::MaybeUninit::uninit();
    unsafe {
        rt::hipsparseCreate(handle.as_mut_ptr()).expect("create");
    }
    let handle = unsafe { handle.assume_init() };
    let mut descr = core::mem::MaybeUninit::uninit();
    unsafe {
        rt::hipsparseCreateMatDescr(descr.as_mut_ptr()).expect("create mat descr");
    }
    let descr = unsafe { descr.assume_init() };

    unsafe {
        rt::hipsparseSetStream(handle, stream.hip_stream()).expect("set stream");
        rt::hipsparseSetPointerMode(
            handle,
            sys::hipsparsePointerMode_t::HIPSPARSE_POINTER_MODE_HOST,
        )
        .expect("pointer mode");
    }

    // 2x2 dense CSR: row 0 = [(1, 0), (5, 0)], row 1 = [(0.5, 0), (4, 0)].
    // With tol = (2.0, 0.0), only (5, 0) and (4, 0) survive compression.
    let row_ptr_a = stream.clone_htod(&[0i32, 2, 4]).expect("row_ptr_a");
    let col_ind_a = stream.clone_htod(&[0i32, 1, 0, 1]).expect("col_ind_a");
    let val_a_host = [
        hiprc::types::Complex64::new(1.0, 0.0),
        hiprc::types::Complex64::new(5.0, 0.0),
        hiprc::types::Complex64::new(0.5, 0.0),
        hiprc::types::Complex64::new(4.0, 0.0),
    ];
    let val_a = stream.clone_htod(&val_a_host).expect("val_a");
    let nnz_per_row: HipSlice<i32> = stream.alloc_zeros(2).expect("nnz_per_row");
    let mut nnz_c = -1i32;
    let tol = sys::hipDoubleComplex { x: 2.0, y: 0.0 };

    unsafe {
        rt::hipsparseZnnz_compress(
            handle,
            2,
            descr,
            val_a.device_ptr_raw().cast(),
            row_ptr_a.device_ptr_raw().cast(),
            nnz_per_row.device_ptr_raw().cast(),
            &mut nnz_c,
            tol,
        )
        .expect("hipsparseZnnz_compress");
    }
    stream.synchronize().expect("sync nnz_compress");

    let per_row = stream.clone_dtoh(&nnz_per_row).expect("dtoh nnz_per_row");
    assert_eq!(per_row, vec![1, 1]);
    assert_eq!(nnz_c, 2);

    let val_c: HipSlice<hiprc::types::Complex64> = stream.alloc_zeros(2).expect("val_c");
    let col_ind_c: HipSlice<i32> = stream.alloc_zeros(2).expect("col_ind_c");
    let row_ptr_c: HipSlice<i32> = stream.alloc_zeros(3).expect("row_ptr_c");
    unsafe {
        rt::hipsparseZcsr2csr_compress(
            handle,
            2,
            2,
            descr,
            val_a.device_ptr_raw().cast(),
            col_ind_a.device_ptr_raw().cast(),
            row_ptr_a.device_ptr_raw().cast(),
            4,
            nnz_per_row.device_ptr_raw().cast(),
            val_c.device_ptr_raw().cast(),
            col_ind_c.device_ptr_raw().cast(),
            row_ptr_c.device_ptr_raw().cast(),
            tol,
        )
        .expect("hipsparseZcsr2csr_compress");
    }
    stream.synchronize().expect("sync csr2csr_compress");

    let found_val = stream.clone_dtoh(&val_c).expect("dtoh val_c");
    let found_col = stream.clone_dtoh(&col_ind_c).expect("dtoh col_ind_c");
    let found_row = stream.clone_dtoh(&row_ptr_c).expect("dtoh row_ptr_c");
    assert_eq!(found_row, vec![0, 1, 2]);
    assert_eq!(found_col, vec![1, 1]);
    assert_eq!(found_val, vec![val_a_host[1], val_a_host[3]]);

    unsafe {
        rt::hipsparseDestroyMatDescr(descr).expect("destroy mat descr");
        rt::hipsparseDestroy(handle).expect("destroy handle");
    }
    ctx.check_err().expect("deferred errors");
}
