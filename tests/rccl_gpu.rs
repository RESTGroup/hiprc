#![cfg(feature = "rccl")]

//! GPU tests for the `rccl` module.
//!
//! Run with:
//!
//! ```text
//! cargo test --features rccl --test rccl_gpu -- --test-threads=1
//! ```
//!
//! Single-rank tests run on one device. The multi-rank test launches both
//! local devices; RCCL falls back to host transports when peer-to-peer
//! copies are unavailable, and skips itself when fewer than two devices are
//! present or the topology cannot serve the job.

#![allow(clippy::undocumented_unsafe_blocks)]

mod common;
use hiprc::hip::safe::{HipContext, HipSlice};
use hiprc::rccl::safe::{self, Id};

fn allreduce_reference(values: &[f32], world: usize) -> Vec<f32> {
    values.iter().map(|v| v * world as f32).collect()
}

/// One rank on one device: the degenerate-world collective path.
#[test]
fn single_rank_all_reduce() {
    if common::require_devices(1) || common::require_lib("rccl") {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let id = Id::new().expect("id");

    let comm = safe::Comm::from_rank(stream.clone(), 0, 1, id).expect("comm");
    assert_eq!(comm.rank(), 0);
    assert_eq!(comm.world_size(), 1);

    let host: Vec<f32> = (0..64).map(|i| i as f32 * 0.5).collect();
    let send = stream.clone_htod(&host).expect("send");
    let mut recv = stream.alloc_zeros::<f32>(64).expect("recv");
    comm.all_reduce(&send, &mut recv, &safe::ReduceOp::Sum)
        .expect("all_reduce");
    stream.synchronize().expect("sync");

    let found = stream.clone_dtoh(&recv).expect("dtoh");
    let expected = allreduce_reference(&host, 1);
    assert!(
        found
            .iter()
            .zip(expected.iter())
            .all(|(a, b)| (a - b).abs() < 1e-4),
        "all_reduce mismatch"
    );

    // In a one-rank world, all_gather output is just a copy of the input.
    let mut gathered = stream.alloc_zeros::<f32>(64).expect("gather");
    comm.all_gather(&send, &mut gathered).expect("all_gather");
    let found = stream.clone_dtoh(&gathered).expect("dtoh");
    assert!(
        found
            .iter()
            .zip(host.iter())
            .all(|(a, b)| (a - b).abs() < 1e-4)
    );

    let mut in_place_all = stream.clone_htod(&host).expect("in place all reduce");
    comm.all_reduce_in_place(&mut in_place_all, &safe::ReduceOp::Sum)
        .expect("all_reduce in place");
    let found = stream.clone_dtoh(&in_place_all).expect("dtoh");
    assert!(
        found
            .iter()
            .zip(expected.iter())
            .all(|(a, b)| (a - b).abs() < 1e-4)
    );

    let mut target = stream.alloc_zeros::<f32>(64).expect("target");
    comm.broadcast(Some(&send), &mut target, 0)
        .expect("broadcast");
    let found = stream.clone_dtoh(&target).expect("dtoh");
    assert!(
        found
            .iter()
            .zip(host.iter())
            .all(|(a, b)| (a - b).abs() < 1e-4)
    );

    let mut in_place = stream.clone_htod(&host).expect("in place");
    comm.broadcast_in_place(&mut in_place, 0)
        .expect("broadcast in place");
    let found = stream.clone_dtoh(&in_place).expect("dtoh");
    assert!(
        found
            .iter()
            .zip(host.iter())
            .all(|(a, b)| (a - b).abs() < 1e-4)
    );

    let mut reduced = stream.alloc_zeros::<f32>(64).expect("reduced");
    comm.reduce::<HipSlice<f32>, HipSlice<f32>, f32>(
        &send,
        Some(&mut reduced),
        &safe::ReduceOp::Sum,
        0,
    )
    .expect("reduce");
    let found = stream.clone_dtoh(&reduced).expect("dtoh");
    assert!(
        found
            .iter()
            .zip(host.iter())
            .all(|(a, b)| (a - b).abs() < 1e-4)
    );

    let mut in_place_sum = stream.clone_htod(&host).expect("in place sum");
    comm.reduce_in_place(&mut in_place_sum, &safe::ReduceOp::Sum, 0)
        .expect("reduce in place");
    let found = stream.clone_dtoh(&in_place_sum).expect("dtoh");
    assert!(
        found
            .iter()
            .zip(host.iter())
            .all(|(a, b)| (a - b).abs() < 1e-4)
    );

    drop(comm);
    ctx.check_err().expect("deferred errors");
}

/// Two ranks on the two local devices, batched as one group.
#[test]
fn two_rank_all_reduce() {
    if common::require_devices(2) || common::require_lib("rccl") {
        return;
    }
    let devices = hiprc::hip::result::device::get_count().expect("device count");
    if devices < 2 {
        println!("skip: two_rank_all_reduce requires two devices, found {devices}");
        return;
    }
    let contexts: Vec<_> = (0..2)
        .map(|ordinal| HipContext::new(ordinal).expect("context"))
        .collect();
    let streams: Vec<_> = contexts.iter().map(|ctx| ctx.default_stream()).collect();
    let id = Id::new().expect("id");
    let _id_bytes = *id.internal();

    // from_rank blocks until every rank joins, so local ranks must be
    // initialized by the single-call form.
    let _ = id;
    let comms = safe::Comm::from_devices(streams.clone()).expect("comms");

    let host: Vec<f32> = (0..32).map(|i| (i as f32) * 0.25 + 1.0).collect();
    let sends: Vec<HipSlice<f32>> = streams
        .iter()
        .map(|stream| stream.clone_htod(&host).expect("send"))
        .collect();

    let mut recvs: Vec<HipSlice<f32>> = streams
        .iter()
        .map(|stream| stream.alloc_zeros(32).expect("recv"))
        .collect();

    let group = safe::Group::start().expect("group");
    for (rank, comm) in comms.iter().enumerate() {
        comm.all_reduce(&sends[rank], &mut recvs[rank], &safe::ReduceOp::Sum)
            .expect("grouped all_reduce");
    }
    group.end().expect("group end");

    for stream in &streams {
        stream.synchronize().expect("sync");
    }
    let expected = allreduce_reference(&host, 2);
    for rank in 0..2 {
        let found = streams[rank].clone_dtoh(&recvs[rank]).expect("dtoh");
        assert!(
            found
                .iter()
                .zip(expected.iter())
                .all(|(a, b)| (a - b).abs() < 1e-3),
            "rank {rank} mismatch"
        );
    }

    drop(comms);
    for ctx in &contexts {
        ctx.check_err().expect("deferred errors");
    }
}
