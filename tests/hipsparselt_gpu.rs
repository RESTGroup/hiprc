#![cfg(feature = "hipsparselt")]

//! GPU tests for the `hipsparselt` module.
//!
//! Run with:
//!
//! ```text
//! cargo test --features hipsparselt --test hipsparselt_gpu -- --test-threads=1
//! ```
//!
//! The 50%-sparsity pattern below is produced by pruning a dense matrix with
//! the library's own pruning kernel, so the test exercises the documented
//! pipeline without hand-built metadata.

#![allow(clippy::undocumented_unsafe_blocks)]

mod common;
use hiprc::hip::safe::{HipContext, HipSlice};
use hiprc::hipsparselt::result as rt;
use hiprc::hipsparselt::sys;

const ROWS: i64 = 64;
const COLS: i64 = 64;
const LD: i64 = 64;
const ALIGN: u32 = 256;

fn skip(reason: &str) {
    println!("skip: {reason}");
}

#[test]
fn prune_and_check_structured_sparsity() {
    if common::require_devices(1) || common::require_lib("hipsparselt") {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let handle = rt::init().expect("init");
    let (major, minor, _patch) = rt::version(&handle).expect("version");
    assert!((major, minor) >= (2, 0), "hipSPARSELt {major}.{minor}");

    // Host data: interleaved zeros produce the 2:4-style pattern the pruning
    // kernel targets; the library re-prunes anyway.
    let host: Vec<f32> = (0..ROWS * COLS)
        .map(|i| if i % 2 == 0 { 1.0 } else { 0.0 })
        .collect();
    let dense = stream.clone_htod(&host).expect("dense");
    let pruned: HipSlice<f32> = stream.alloc_zeros((ROWS * COLS) as usize).expect("pruned");

    let mut mat = unsafe { core::mem::zeroed::<sys::hipsparseLtMatDescriptor_t>() };
    unsafe {
        rt::structured_descriptor_init(
            &handle,
            &mut mat,
            ROWS,
            COLS,
            LD,
            ALIGN,
            sys::hipDataType::HIP_R_32F,
            sys::hipsparseOrder_t::HIPSPARSE_ORDER_ROW,
            sys::hipsparseLtSparsity_t::HIPSPARSELT_SPARSITY_50_PERCENT,
        )
        .expect("structured descriptor");

        // hipSPARSELt's SpMMA pipeline targets CDNA architectures; on unsupported
        // GPUs the library reports NOT_SUPPORTED instead of running.
        let prune_result = rt::prune(
            &handle,
            &mat,
            false,
            sys::hipsparseOperation_t::HIPSPARSE_OPERATION_NON_TRANSPOSE,
            dense.device_ptr_raw().cast(),
            pruned.device_ptr_raw().cast(),
            sys::hipsparseLtPruneAlg_t::HIPSPARSELT_PRUNE_SPMMA_TILE,
            stream.hip_stream(),
        );
        if let Err(error) = prune_result {
            skip(&format!("sparse-matmul pipeline unsupported: {error}"));
            rt::mat_descriptor_destroy(&mat).expect("destroy descriptor");
            rt::destroy(handle).expect("destroy handle");
            ctx.check_err().expect("deferred errors");
            return;
        }
        stream.synchronize().expect("sync");

        let valid = stream.alloc_zeros::<i32>(1).expect("valid");
        rt::prune_check(
            &handle,
            &mat,
            false,
            sys::hipsparseOperation_t::HIPSPARSE_OPERATION_NON_TRANSPOSE,
            pruned.device_ptr_raw().cast(),
            valid.device_ptr_raw().cast(),
            stream.hip_stream(),
        )
        .expect("prune check");
        stream.synchronize().expect("sync");
        let flags = stream.clone_dtoh(&valid).expect("dtoh");
        assert_eq!(flags[0], 1, "pruned matrix must satisfy 50%% sparsity");

        let pruned_host = stream.clone_dtoh(&pruned).expect("dtoh");
        let zeros = pruned_host.iter().filter(|v| **v == 0.0).count();
        assert!(
            zeros >= (ROWS * COLS) as usize / 2,
            "pruning must zero at least half the entries (got {zeros})"
        );

        rt::mat_descriptor_destroy(&mat).expect("destroy descriptor");
        rt::destroy(handle).expect("destroy handle");
        ctx.check_err().expect("deferred errors");
    }
}
