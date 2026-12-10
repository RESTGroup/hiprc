//! Safe RCCL communicator and collective operations.
//!
//! Mirrors cudarc's `nccl` safe surface: an [`Id`] for process-group setup,
//! a [`Comm`] rank handle bound to its stream's device, the collective
//! methods, and a [`Group`] for batching peer-matched calls.
//!
//! # Example
//!
//! ```no_run
//! use hiprc::hip::safe::HipContext;
//! use hiprc::rccl::safe::{self, Id};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let ctx = HipContext::new(0)?;
//! let stream = ctx.default_stream();
//! let id = Id::new()?;
//! let comm = safe::Comm::from_rank(stream, 0, 1, id)?;
//! # Ok(())
//! # }
//! ```

use super::result::{self, NcclResult};
use super::sys;
use crate::hip::result::HipError;
use crate::hip::safe::{DevicePtr, DevicePtrMut, HipStream};
use std::sync::Arc;

/// Maps a Rust scalar to its RCCL data type, mirroring cudarc's `NcclType`.
pub trait NcclType {
    /// The matching `ncclDataType_t` value.
    fn nccl_type() -> sys::ncclDataType_t;
}

macro_rules! nccl_type {
    ($($t:ty => $variant:ident),+ $(,)?) => {
        $(impl NcclType for $t {
            fn nccl_type() -> sys::ncclDataType_t {
                sys::ncclDataType_t::$variant
            }
        })+
    };
}

nccl_type!(
    i8 => ncclInt8,
    u8 => ncclUint8,
    i32 => ncclInt32,
    u32 => ncclUint32,
    i64 => ncclInt64,
    u64 => ncclUint64,
    f32 => ncclFloat32,
    f64 => ncclFloat64,
);

/// Reduction operation for the collective calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReduceOp {
    Sum,
    Prod,
    Max,
    Min,
    Avg,
}

fn nccl_reduce_op(op: &ReduceOp) -> sys::ncclRedOp_t {
    match op {
        ReduceOp::Sum => sys::ncclRedOp_t::ncclSum,
        ReduceOp::Prod => sys::ncclRedOp_t::ncclProd,
        ReduceOp::Max => sys::ncclRedOp_t::ncclMax,
        ReduceOp::Min => sys::ncclRedOp_t::ncclMin,
        ReduceOp::Avg => sys::ncclRedOp_t::ncclAvg,
    }
}

/// A communicator id created on one process and shared with the whole job.
#[derive(Clone, Copy)]
pub struct Id {
    id: sys::ncclUniqueId,
}

impl Default for Id {
    fn default() -> Self {
        Self::new().expect("Id::new")
    }
}

impl std::fmt::Debug for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Id(..)")
    }
}

impl Id {
    /// Generates a fresh id; the root process distributes it to every peer.
    pub fn new() -> NcclResult<Self> {
        Ok(Self {
            id: result::get_unique_id()?,
        })
    }

    /// Wraps raw id bytes received from a peer.
    #[must_use]
    pub fn from_raw(internal: [std::os::raw::c_char; 128]) -> Self {
        let mut id = unsafe { core::mem::zeroed::<sys::ncclUniqueId>() };
        id.internal = internal;
        Self { id }
    }

    /// The raw id bytes for transmission to peers.
    #[must_use]
    pub fn internal(&self) -> &[std::os::raw::c_char; 128] {
        &self.id.internal
    }

    fn into_sys(self) -> sys::ncclUniqueId {
        self.id
    }
}

/// One rank's communicator over a stream's device.
pub struct Comm {
    comm: sys::ncclComm_t,
    stream: Arc<HipStream>,
    rank: usize,
    world_size: usize,
}

unsafe impl Send for Comm {}
unsafe impl Sync for Comm {}

impl Comm {
    /// Creates the rank's communicator; `stream` selects the bound device.
    pub fn from_rank(
        stream: Arc<HipStream>,
        rank: usize,
        world_size: usize,
        id: Id,
    ) -> NcclResult<Self> {
        let ctx = stream.context();
        ctx.record_err(ctx.bind_to_thread());
        let comm = unsafe { result::comm_init_rank(world_size as _, id.into_sys(), rank as _)? };
        Ok(Self {
            comm,
            stream,
            rank,
            world_size,
        })
    }

    /// Creates one communicator per stream, in a single call.
    ///
    /// `Comm::from_rank` blocks until every rank of the job joins the
    /// bootstrap, so initializing several local ranks needs this single-call
    /// form (or one thread per rank).
    pub fn from_devices(streams: Vec<Arc<HipStream>>) -> NcclResult<Vec<Self>> {
        let ordinals: Vec<_> = streams
            .iter()
            .map(|stream| stream.context().ordinal())
            .collect();
        let ordinals: Vec<i32> = ordinals.into_iter().map(|o| o as i32).collect();
        let mut comms = vec![std::ptr::null_mut(); streams.len()];
        unsafe { result::comm_init_all(comms.as_mut_ptr(), &ordinals)? };
        Ok(comms
            .into_iter()
            .zip(streams.iter().cloned())
            .enumerate()
            .map(|(rank, (comm, stream))| Self {
                comm,
                stream,
                rank,
                world_size: streams.len(),
            })
            .collect())
    }

    /// The raw communicator handle.
    #[must_use]
    pub fn hip_comm(&self) -> sys::ncclComm_t {
        self.comm
    }

    /// This rank's index.
    #[must_use]
    pub fn rank(&self) -> usize {
        self.rank
    }

    /// The number of ranks in the job.
    #[must_use]
    pub fn world_size(&self) -> usize {
        self.world_size
    }

    /// The stream the communicator was created with.
    #[must_use]
    pub fn stream(&self) -> &Arc<HipStream> {
        &self.stream
    }

    /// The library's last error message for this communicator.
    #[must_use]
    pub fn last_error(&self) -> String {
        unsafe { result::get_last_error(self.comm) }
    }

    fn nccl_stream(&self) -> sys::hipStream_t {
        self.stream.hip_stream()
    }

    /// Broadcasts from `root` into `recvbuf` on every rank.
    ///
    /// `sendbuf` is ignored on non-root ranks and may be `None` there; it
    /// must be `Some` on the root rank.
    pub fn broadcast<S: DevicePtr<T>, R: DevicePtrMut<T>, T: NcclType>(
        &self,
        sendbuf: Option<&S>,
        recvbuf: &mut R,
        root: i32,
    ) -> NcclResult<()> {
        debug_assert!(sendbuf.is_some() || self.rank != root as usize);
        let src = sendbuf.map(|buffer| buffer.device_ptr(self.stream.as_ref()));
        let src_ptr = src.as_ref().map_or(std::ptr::null_mut(), |(ptr, _)| *ptr);
        let count = recvbuf.len();
        let (dst, _dst_event) = recvbuf.device_ptr_mut(self.stream.as_ref());
        unsafe {
            result::broadcast(
                src_ptr.cast(),
                dst.cast(),
                count,
                T::nccl_type(),
                root,
                self.comm,
                self.nccl_stream(),
            )
        }
    }

    /// In-place variant of [`Comm::broadcast`].
    pub fn broadcast_in_place<R: DevicePtrMut<T>, T: NcclType>(
        &self,
        recvbuf: &mut R,
        root: i32,
    ) -> NcclResult<()> {
        let count = recvbuf.len();
        let (dst, _dst_event) = recvbuf.device_ptr_mut(self.stream.as_ref());
        unsafe {
            result::broadcast(
                dst.cast(),
                dst.cast(),
                count,
                T::nccl_type(),
                root,
                self.comm,
                self.nccl_stream(),
            )
        }
    }

    /// Reduces `sendbuf` across ranks into `recvbuf` on `root`.
    ///
    /// `recvbuf` is ignored on non-root ranks and may be `None` there; it
    /// must be `Some` on the root rank.
    pub fn reduce<S: DevicePtr<T>, R: DevicePtrMut<T>, T: NcclType>(
        &self,
        sendbuf: &S,
        recvbuf: Option<&mut R>,
        op: &ReduceOp,
        root: i32,
    ) -> NcclResult<()> {
        debug_assert!(recvbuf.is_some() || self.rank != root as usize);
        let (src, _src_event) = sendbuf.device_ptr(self.stream.as_ref());
        let dst = recvbuf.map(|buffer| buffer.device_ptr_mut(self.stream.as_ref()));
        let dst_ptr = dst.as_ref().map_or(std::ptr::null_mut(), |(ptr, _)| *ptr);
        unsafe {
            result::reduce(
                src.cast(),
                dst_ptr.cast(),
                sendbuf.len(),
                T::nccl_type(),
                nccl_reduce_op(op),
                root,
                self.comm,
                self.nccl_stream(),
            )
        }
    }

    /// In-place variant of [`Comm::reduce`].
    pub fn reduce_in_place<R: DevicePtrMut<T>, T: NcclType>(
        &self,
        recvbuf: &mut R,
        op: &ReduceOp,
        root: i32,
    ) -> NcclResult<()> {
        let count = recvbuf.len();
        let (dst, _dst_event) = recvbuf.device_ptr_mut(self.stream.as_ref());
        unsafe {
            result::reduce(
                dst.cast(),
                dst.cast(),
                count,
                T::nccl_type(),
                nccl_reduce_op(op),
                root,
                self.comm,
                self.nccl_stream(),
            )
        }
    }

    /// Reduces `sendbuf` and scatters equal chunks into `recvbuf` per rank.
    pub fn reduce_scatter<S: DevicePtr<T>, R: DevicePtrMut<T>, T: NcclType>(
        &self,
        sendbuf: &S,
        recvbuf: &mut R,
        op: &ReduceOp,
    ) -> NcclResult<()> {
        let (src, _src_event) = sendbuf.device_ptr(self.stream.as_ref());
        let count = recvbuf.len();
        let (dst, _dst_event) = recvbuf.device_ptr_mut(self.stream.as_ref());
        unsafe {
            result::reduce_scatter(
                src.cast(),
                dst.cast(),
                count,
                T::nccl_type(),
                nccl_reduce_op(op),
                self.comm,
                self.nccl_stream(),
            )
        }
    }

    /// Gathers `sendbuf` chunks into `recvbuf` on every rank.
    pub fn all_gather<S: DevicePtr<T>, R: DevicePtrMut<T>, T: NcclType>(
        &self,
        sendbuf: &S,
        recvbuf: &mut R,
    ) -> NcclResult<()> {
        let (src, _src_event) = sendbuf.device_ptr(self.stream.as_ref());
        let (dst, _dst_event) = recvbuf.device_ptr_mut(self.stream.as_ref());
        unsafe {
            result::all_gather(
                src.cast(),
                dst.cast(),
                sendbuf.len(),
                T::nccl_type(),
                self.comm,
                self.nccl_stream(),
            )
        }
    }

    /// Reduces `sendbuf` across ranks into `recvbuf` on every rank.
    pub fn all_reduce<S: DevicePtr<T>, R: DevicePtrMut<T>, T: NcclType>(
        &self,
        sendbuf: &S,
        recvbuf: &mut R,
        op: &ReduceOp,
    ) -> NcclResult<()> {
        let (src, _src_event) = sendbuf.device_ptr(self.stream.as_ref());
        let (dst, _dst_event) = recvbuf.device_ptr_mut(self.stream.as_ref());
        unsafe {
            result::all_reduce(
                src.cast(),
                dst.cast(),
                sendbuf.len(),
                T::nccl_type(),
                nccl_reduce_op(op),
                self.comm,
                self.nccl_stream(),
            )
        }
    }

    /// In-place variant of [`Comm::all_reduce`].
    pub fn all_reduce_in_place<R: DevicePtrMut<T>, T: NcclType>(
        &self,
        recvbuf: &mut R,
        op: &ReduceOp,
    ) -> NcclResult<()> {
        let count = recvbuf.len();
        let (dst, _dst_event) = recvbuf.device_ptr_mut(self.stream.as_ref());
        unsafe {
            result::all_reduce(
                dst.cast(),
                dst.cast(),
                count,
                T::nccl_type(),
                nccl_reduce_op(op),
                self.comm,
                self.nccl_stream(),
            )
        }
    }

    /// Sends `sendbuf` to peer `peer`; pair with [`Comm::recv`].
    pub fn send<S: DevicePtr<T>, T: NcclType>(&self, sendbuf: &S, peer: i32) -> NcclResult<()> {
        let (src, _src_event) = sendbuf.device_ptr(self.stream.as_ref());
        unsafe {
            result::send(
                src.cast(),
                sendbuf.len(),
                T::nccl_type(),
                peer,
                self.comm,
                self.nccl_stream(),
            )
        }
    }

    /// Receives `recvbuf` from peer `peer`; pair with [`Comm::send`].
    pub fn recv<R: DevicePtrMut<T>, T: NcclType>(
        &self,
        recvbuf: &mut R,
        peer: i32,
    ) -> NcclResult<()> {
        let count = recvbuf.len();
        let (dst, _dst_event) = recvbuf.device_ptr_mut(self.stream.as_ref());
        unsafe {
            result::recv(
                dst.cast(),
                count,
                T::nccl_type(),
                peer,
                self.comm,
                self.nccl_stream(),
            )
        }
    }

    /// Starts a group; peer-matched calls issued until the [`Group`] ends
    /// launch together.
    ///
    /// # Errors
    ///
    /// Returns an RCCL error if RCCL refuses to open a group.
    pub fn group(&self) -> NcclResult<Group> {
        Group::start()
    }
}

impl Drop for Comm {
    fn drop(&mut self) {
        let ctx = self.stream.context();
        ctx.record_err(ctx.bind_to_thread());
        if let Err(error) = unsafe { result::comm_destroy(self.comm) } {
            ctx.record_err::<()>(Err(HipError::from(error)));
        }
    }
}

/// Batches peer-matched calls ([`Comm::send`] / [`Comm::recv`]) so they
/// launch together.
///
/// Groups are thread-local in RCCL: operations issued on this thread between
/// [`Group::start`] and the end (explicit [`Group::end`] or drop) join one
/// launch.
pub struct Group {
    started: bool,
}

impl Group {
    /// Starts a group; a matching end is provided by [`Group::end`] or drop.
    pub fn start() -> NcclResult<Self> {
        result::group_start()?;
        Ok(Self { started: true })
    }

    /// Ends the group explicitly; the drop would do the same.
    pub fn end(mut self) -> NcclResult<()> {
        self.started = false;
        result::group_end()
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        if self.started {
            // Ending an empty or partially failed group is always safe.
            let _ = result::group_end();
        }
    }
}
