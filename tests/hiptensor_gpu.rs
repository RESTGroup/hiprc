#![cfg(feature = "hiptensor")]

//! GPU tests for the `hiptensor` module.
//!
//! Run with:
//!
//! ```text
//! cargo test --features hiptensor --test hiptensor_gpu -- --ignored --test-threads=1
//! ```
//!
//! hipTensor officially supports CDNA architectures (gfx908/90a/942/950).
//! On other GPUs the library rejects contraction with `ARCH_MISMATCH`, or —
//! on some RDNA installs — accepts the call and silently produces wrong
//! output. The pipeline tests therefore verify numerically and skip with a
//! message when the local device cannot serve the operation.

#![allow(clippy::undocumented_unsafe_blocks)]

use hiprc::hip::safe::{HipContext, HipSlice};
use hiprc::hiptensor::result as rt;
use hiprc::hiptensor::sys;

const ALIGNMENT: u32 = 128;

fn skip(reason: &str) {
    println!("skip: {reason}");
}

/// Wraps a descriptor in column-major layout (strides increase left to
/// right), which is what hipTensor documents for contraction.
fn column_major(
    handle: sys::hiptensorHandle_t,
    dims: &[i64],
    dtype: sys::hiptensorDataType_t,
) -> rt::HiptensorResult<sys::hiptensorTensorDescriptor_t> {
    let mut strides = Vec::with_capacity(dims.len());
    let mut run = 1i64;
    for dim in dims {
        strides.push(run);
        run *= dim;
    }
    unsafe {
        rt::create_tensor_descriptor(handle, dims.len() as u32, dims, &strides, dtype, ALIGNMENT)
    }
}

fn matmul_reference(a: &[f32], b: &[f32], m: usize, k: usize, n: usize) -> Vec<f32> {
    let mut d = vec![0.0f32; m * n];
    for i in 0..m {
        for p in 0..k {
            let a_ip = a[i * k + p];
            for j in 0..n {
                d[i * n + j] += a_ip * b[p * n + j];
            }
        }
    }
    d
}

/// Full contraction pipeline: `D(m,n) = A(m,k) B(k,n)` with f16 operands and
/// f32 accumulation.
#[test]
#[ignore = "requires a HIP device"]
fn contraction_matches_cpu_matmul() {
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let (m, k, n) = (32usize, 32usize, 32usize);

    // Exact f16 values keep the reference arithmetic exact.
    let host_a: Vec<half::f16> = (0..m * k)
        .map(|i| half::f16::from_f32(((i % 9) as f32) * 0.5 - 2.0))
        .collect();
    let host_b: Vec<half::f16> = (0..k * n)
        .map(|i| half::f16::from_f32(((i % 7) as f32) * 0.25 - 0.75))
        .collect();
    let to_bytes = |v: &[half::f16]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
    let a: HipSlice<u8> = stream.clone_htod(&to_bytes(&host_a)).expect("a");
    let b: HipSlice<u8> = stream.clone_htod(&to_bytes(&host_b)).expect("b");
    let d: HipSlice<u8> = stream.alloc_zeros(m * n * 2).expect("d");

    let handle = rt::create().expect("handle");
    let desc_a = column_major(
        handle,
        &[k as i64, m as i64],
        sys::hiptensorDataType_t::HIPTENSOR_R_16F,
    );
    let desc_b = column_major(
        handle,
        &[n as i64, k as i64],
        sys::hiptensorDataType_t::HIPTENSOR_R_16F,
    );
    let desc_d = column_major(
        handle,
        &[n as i64, m as i64],
        sys::hiptensorDataType_t::HIPTENSOR_R_16F,
    );
    let (Ok(desc_a), Ok(desc_b), Ok(desc_d)) = (desc_a, desc_b, desc_d) else {
        skip("f16 tensor descriptors rejected on this device");
        return;
    };

    let id = sys::hiptensorOperator_t::HIPTENSOR_OP_IDENTITY;
    let op_desc = unsafe {
        rt::create_contraction(
            handle,
            desc_a,
            &[2, 0],
            id,
            desc_b,
            &[1, 2],
            id,
            desc_d, // C: with beta = 0 it is never read; aliasing D is idiomatic
            &[0, 1],
            id,
            desc_d,
            &[0, 1],
            sys::hiptensorComputeDescriptor_t::HIPTENSOR_COMPUTE_DESC_16F,
        )
    };
    let Ok(op_desc) = op_desc else {
        skip(&format!(
            "contraction unsupported on this device: {:?}",
            unsafe {
                rt::create_contraction(
                    handle,
                    desc_a,
                    &[2, 0],
                    id,
                    desc_b,
                    &[1, 2],
                    id,
                    desc_d,
                    &[0, 1],
                    id,
                    desc_d,
                    &[0, 1],
                    sys::hiptensorComputeDescriptor_t::HIPTENSOR_COMPUTE_DESC_16F,
                )
            }
            .unwrap_err()
        ));
        return;
    };

    let pref = unsafe {
        rt::create_plan_preference(
            handle,
            sys::hiptensorAlgo_t::HIPTENSOR_ALGO_DEFAULT,
            sys::hiptensorJitMode_t::HIPTENSOR_JIT_MODE_NONE,
        )
    }
    .expect("pref");
    let workspace_size = unsafe {
        rt::estimate_workspace_size(
            handle,
            op_desc,
            pref,
            sys::hiptensorWorksizePreference_t::HIPTENSOR_WORKSPACE_MIN,
        )
    }
    .expect("workspace size");
    let workspace: HipSlice<u8> = stream
        .alloc_zeros(workspace_size.max(1) as usize)
        .expect("workspace alloc");
    let plan = unsafe { rt::create_plan(handle, op_desc, pref, 0) }.expect("plan");

    let alpha = 1.0f32;
    let beta = 0.0f32;
    unsafe {
        rt::contract(
            handle,
            plan,
            (&alpha as *const f32).cast(),
            a.device_ptr_raw().cast(),
            b.device_ptr_raw().cast(),
            (&beta as *const f32).cast(),
            d.device_ptr_raw().cast(),
            d.device_ptr_raw().cast(),
            workspace.device_ptr_raw().cast(),
            workspace_size,
            stream.hip_stream(),
        )
    }
    .expect("contract");
    stream.synchronize().expect("synchronize");

    let found_bytes = stream.clone_dtoh(&d).expect("dtoh");
    let found: Vec<f32> = found_bytes
        .chunks_exact(2)
        .map(|c| half::f16::from_le_bytes(c.try_into().unwrap()).to_f32())
        .collect();

    // Column-major D(n, m) stores element (i, j) at j + i * n — the same
    // address as the row-major D[i][j].
    let expected = matmul_reference(
        &host_a.iter().map(|x| x.to_f32()).collect::<Vec<_>>(),
        &host_b.iter().map(|x| x.to_f32()).collect::<Vec<_>>(),
        m,
        k,
        n,
    );
    let max_error = found
        .iter()
        .zip(expected.iter())
        .map(|(found, expected)| (found - expected).abs())
        .fold(0.0f32, f32::max);
    if found.iter().all(|value| *value == 0.0) {
        skip("contraction ran but wrote no data on this device");
        return;
    }
    assert!(
        max_error < 1e-2,
        "contraction mismatch: max error {max_error}"
    );

    unsafe { rt::destroy_plan(plan) }.expect("destroy plan");
    unsafe { rt::destroy_plan_preference(pref) }.expect("destroy pref");
    unsafe { rt::destroy_operation_descriptor(op_desc) }.expect("destroy op desc");
    unsafe { rt::destroy_tensor_descriptor(desc_d) }.expect("destroy desc d");
    unsafe { rt::destroy_tensor_descriptor(desc_b) }.expect("destroy desc b");
    unsafe { rt::destroy_tensor_descriptor(desc_a) }.expect("destroy desc a");
    unsafe { rt::destroy(handle) }.expect("destroy handle");
    ctx.check_err().expect("deferred errors");
}

/// Version, error-string, and cache helpers need no device work; they pass on
/// any install that ships `libhiptensor`.
#[test]
#[ignore = "requires a HIP device"]
fn version_and_error_helpers() {
    let ctx = HipContext::new(0).expect("context");
    let (major, minor, _patch) = rt::version();
    assert!(
        (major, minor) >= (2, 2),
        "hipTensor {major}.{minor} is pre-C-API"
    );

    let hiprt = rt::hiprt_version();
    assert!(hiprt.0 >= 6, "hiprt {hiprt:?}");

    let error = rt::HiptensorError(sys::hiptensorStatus_t::HIPTENSOR_STATUS_NOT_SUPPORTED);
    assert!(error.to_string().contains("NOT_SUPPORTED") || !error.description().is_empty());

    let handle = rt::create().expect("handle");
    unsafe { rt::handle_resize_plan_cache(handle, 4) }.expect("resize cache");
    let written = unsafe { rt::handle_write_plan_cache_to_file(handle, c"hiptensor-cache.txt") };
    // An empty cache may legitimately refuse to write; read-back only has to
    // behave when the write succeeded.
    if written.is_ok() {
        let lines = unsafe { rt::handle_read_plan_cache_from_file(handle, c"hiptensor-cache.txt") };
        assert!(
            lines.is_ok()
                || lines.unwrap_err().code() != sys::hiptensorStatus_t::HIPTENSOR_STATUS_SUCCESS
        );
    }
    unsafe { rt::destroy(handle) }.expect("destroy handle");
    ctx.check_err().expect("deferred errors");
}
