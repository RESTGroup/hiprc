//! Thin `Result` wrappers over [`crate::rccl::sys`].
//!
//! Functions returning `ncclResult_t` map to `Result` with [`NcclError`];
//! void entry points (the group markers) are plain calls. Functions taking
//! raw buffers are `unsafe`: the caller must uphold the NCCL collective
//! contract (counts in elements, device pointers live on the communicator's
//! device, matched peer operations).
#![allow(clippy::missing_safety_doc)]
// The wrappers mirror the NCCL entry points one to one.
#![allow(clippy::too_many_arguments)]

use super::sys;
use core::ffi::{CStr, c_int, c_void};
use core::mem::MaybeUninit;

pub type NcclResult<T> = Result<T, NcclError>;

/// An RCCL status code.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct NcclError(pub sys::ncclResult_t);

impl NcclError {
    /// Treats `ncclSuccess` as `Ok(())`.
    pub fn result(self) -> NcclResult<()> {
        if self.0 == sys::ncclResult_t::ncclSuccess {
            Ok(())
        } else {
            Err(self)
        }
    }

    /// The raw status code.
    pub fn code(&self) -> sys::ncclResult_t {
        self.0
    }

    /// The library's own error string.
    pub fn description(&self) -> String {
        let text = unsafe { sys::ncclGetErrorString(self.0) };
        if text.is_null() {
            return format!("{self:?}");
        }
        unsafe { CStr::from_ptr(text.cast()) }
            .to_string_lossy()
            .into_owned()
    }
}

impl std::fmt::Debug for NcclError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "NcclError({:?}: {})", self.0, self.description())
    }
}

impl std::fmt::Display for NcclError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.description())
    }
}

impl std::error::Error for NcclError {}

/// Maps an RCCL status to the closest HIP error for deferred Drop reporting.
impl From<NcclError> for crate::hip::result::HipError {
    fn from(error: NcclError) -> Self {
        use sys::ncclResult_t as R;
        let code = match error.0 {
            R::ncclSuccess => crate::hip::sys::hipError_t::hipSuccess,
            R::ncclUnhandledCudaError | R::ncclSystemError => {
                crate::hip::sys::hipError_t::hipErrorUnknown
            }
            R::ncclInternalError => crate::hip::sys::hipError_t::hipErrorUnknown,
            R::ncclInvalidUsage | R::ncclInvalidArgument => {
                crate::hip::sys::hipError_t::hipErrorInvalidValue
            }
            R::ncclRemoteError | R::ncclInProgress => crate::hip::sys::hipError_t::hipErrorNotReady,
            _ => crate::hip::sys::hipError_t::hipErrorUnknown,
        };
        Self(code)
    }
}

trait StatusExt {
    fn result(self) -> NcclResult<()>;
}

impl StatusExt for sys::ncclResult_t {
    fn result(self) -> NcclResult<()> {
        NcclError(self).result()
    }
}

/// The library version as `(major, minor, patch)`.
#[must_use]
pub fn version() -> (u32, u32, u32) {
    let mut raw = MaybeUninit::uninit();
    unsafe { sys::ncclGetVersion(raw.as_mut_ptr()) }
        .result()
        .expect("ncclGetVersion");
    let raw = unsafe { raw.assume_init() };
    (
        (raw / 10_000) as u32,
        ((raw % 10_000) / 100) as u32,
        (raw % 100) as u32,
    )
}

/// The library's last error message for `comm`.
///
/// # Safety
///
/// `comm` must be valid.
pub unsafe fn get_last_error(comm: sys::ncclComm_t) -> String {
    let text = unsafe { sys::ncclGetLastError(comm) };
    if text.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(text.cast()) }
        .to_string_lossy()
        .into_owned()
}

/// Generates a fresh communicator id (root-only; distribute it to peers).
pub fn get_unique_id() -> NcclResult<sys::ncclUniqueId> {
    let mut id = MaybeUninit::uninit();
    unsafe { sys::ncclGetUniqueId(id.as_mut_ptr()) }.result()?;
    Ok(unsafe { id.assume_init() })
}

/// Creates a communicator for one rank of `nranks`.
///
/// The caller must have bound the rank's HIP device first
/// ([`crate::hip::safe::HipContext`] does this on construction).
///
/// # Safety
///
/// All ranks of the job must call this together with matching `nranks` and a
/// broadcast `id`.
pub unsafe fn comm_init_rank(
    nranks: c_int,
    id: sys::ncclUniqueId,
    rank: c_int,
) -> NcclResult<sys::ncclComm_t> {
    let mut comm = MaybeUninit::uninit();
    unsafe { sys::ncclCommInitRank(comm.as_mut_ptr(), nranks, id, rank) }.result()?;
    Ok(unsafe { comm.assume_init() })
}

/// Destroys a communicator.
///
/// # Safety
///
/// `comm` must not have been destroyed already.
pub unsafe fn comm_destroy(comm: sys::ncclComm_t) -> NcclResult<()> {
    unsafe { sys::ncclCommDestroy(comm) }.result()
}

/// Initializes one communicator per device ordinal in a single call, so the
/// per-rank bootstrap rendezvous completes without multiple threads.
///
/// # Safety
///
/// `comms` must point to `nstreams` writable handles; each ordinal must name
/// a device usable by this process.
pub unsafe fn comm_init_all(comms: *mut sys::ncclComm_t, ordinals: &[c_int]) -> NcclResult<()> {
    unsafe { sys::ncclCommInitAll(comms, ordinals.len() as c_int, ordinals.as_ptr()) }.result()
}

/// Requests an asynchronous abort of the communicator's pending work.
///
/// # Safety
///
/// `comm` must be valid.
pub unsafe fn comm_abort(comm: sys::ncclComm_t) -> NcclResult<()> {
    unsafe { sys::ncclCommAbort(comm) }.result()
}

/// The number of ranks in `comm`.
///
/// # Safety
///
/// `comm` must be valid.
pub unsafe fn comm_count(comm: sys::ncclComm_t) -> NcclResult<c_int> {
    let mut count = MaybeUninit::uninit();
    unsafe { sys::ncclCommCount(comm, count.as_mut_ptr()) }.result()?;
    Ok(unsafe { count.assume_init() })
}

/// The rank's bound HIP device ordinal.
///
/// # Safety
///
/// `comm` must be valid.
pub unsafe fn comm_cu_device(comm: sys::ncclComm_t) -> NcclResult<c_int> {
    let mut device = MaybeUninit::uninit();
    unsafe { sys::ncclCommCuDevice(comm, device.as_mut_ptr()) }.result()?;
    Ok(unsafe { device.assume_init() })
}

/// This rank's index in `comm`.
///
/// # Safety
///
/// `comm` must be valid.
pub unsafe fn comm_user_rank(comm: sys::ncclComm_t) -> NcclResult<c_int> {
    let mut rank = MaybeUninit::uninit();
    unsafe { sys::ncclCommUserRank(comm, rank.as_mut_ptr()) }.result()?;
    Ok(unsafe { rank.assume_init() })
}

/// Starts a group of calls that must be joined by [`group_end`].
pub fn group_start() -> NcclResult<()> {
    unsafe { sys::ncclGroupStart() }.result()
}

/// Ends the group started by [`group_start`], launching the batched work.
pub fn group_end() -> NcclResult<()> {
    unsafe { sys::ncclGroupEnd() }.result()
}

/// Broadcasts `sendbuf` from `root` into `recvbuf` on every rank.
///
/// # Safety
///
/// `sendbuf` (root only) and `recvbuf` must point to `count` elements of
/// `dtype` in device memory.
pub unsafe fn broadcast(
    sendbuf: *const c_void,
    recvbuf: *mut c_void,
    count: usize,
    dtype: sys::ncclDataType_t,
    root: c_int,
    comm: sys::ncclComm_t,
    stream: sys::hipStream_t,
) -> NcclResult<()> {
    unsafe { sys::ncclBroadcast(sendbuf, recvbuf, count, dtype, root, comm, stream.cast()) }
        .result()
}

/// Reduces `sendbuf` across ranks into `recvbuf` on `root`.
///
/// # Safety
///
/// Same contract as [`broadcast`], with `op` applied element-wise.
pub unsafe fn reduce(
    sendbuf: *const c_void,
    recvbuf: *mut c_void,
    count: usize,
    dtype: sys::ncclDataType_t,
    op: sys::ncclRedOp_t,
    root: c_int,
    comm: sys::ncclComm_t,
    stream: sys::hipStream_t,
) -> NcclResult<()> {
    unsafe {
        sys::ncclReduce(
            sendbuf,
            recvbuf,
            count,
            dtype,
            op,
            root,
            comm,
            stream.cast(),
        )
    }
    .result()
}

/// Reduces `sendbuf` across ranks and scatters equal chunks to every rank.
///
/// # Safety
///
/// `recvbuf` holds `count` elements; `sendbuf` holds `count * nranks`.
pub unsafe fn reduce_scatter(
    sendbuf: *const c_void,
    recvbuf: *mut c_void,
    count: usize,
    dtype: sys::ncclDataType_t,
    op: sys::ncclRedOp_t,
    comm: sys::ncclComm_t,
    stream: sys::hipStream_t,
) -> NcclResult<()> {
    unsafe { sys::ncclReduceScatter(sendbuf, recvbuf, count, dtype, op, comm, stream.cast()) }
        .result()
}

/// Gathers `sendbuf` chunks into `recvbuf` on every rank.
///
/// # Safety
///
/// `recvbuf` holds `count * nranks` elements.
pub unsafe fn all_gather(
    sendbuf: *const c_void,
    recvbuf: *mut c_void,
    count: usize,
    dtype: sys::ncclDataType_t,
    comm: sys::ncclComm_t,
    stream: sys::hipStream_t,
) -> NcclResult<()> {
    unsafe { sys::ncclAllGather(sendbuf, recvbuf, count, dtype, comm, stream.cast()) }.result()
}

/// Reduces `sendbuf` across ranks into `recvbuf` on every rank.
///
/// # Safety
///
/// Same contract as [`broadcast`], with `op` applied element-wise.
pub unsafe fn all_reduce(
    sendbuf: *const c_void,
    recvbuf: *mut c_void,
    count: usize,
    dtype: sys::ncclDataType_t,
    op: sys::ncclRedOp_t,
    comm: sys::ncclComm_t,
    stream: sys::hipStream_t,
) -> NcclResult<()> {
    unsafe { sys::ncclAllReduce(sendbuf, recvbuf, count, dtype, op, comm, stream.cast()) }.result()
}

/// Sends `count` elements to peer `peer`.
///
/// # Safety
///
/// Must be matched by a [`recv`] on `peer`, grouped or not.
pub unsafe fn send(
    sendbuf: *const c_void,
    count: usize,
    dtype: sys::ncclDataType_t,
    peer: c_int,
    comm: sys::ncclComm_t,
    stream: sys::hipStream_t,
) -> NcclResult<()> {
    unsafe { sys::ncclSend(sendbuf, count, dtype, peer, comm, stream.cast()) }.result()
}

/// Receives `count` elements from peer `peer`.
///
/// # Safety
///
/// Must be matched by a [`send`] on `peer`.
pub unsafe fn recv(
    recvbuf: *mut c_void,
    count: usize,
    dtype: sys::ncclDataType_t,
    peer: c_int,
    comm: sys::ncclComm_t,
    stream: sys::hipStream_t,
) -> NcclResult<()> {
    unsafe { sys::ncclRecv(recvbuf, count, dtype, peer, comm, stream.cast()) }.result()
}

/// Creates a custom sum-with-pre-multiplied-factor reduction operator.
///
/// # Safety
///
/// `scalar` must point to a host scalar of `dtype` for
/// [`sys::ncclScalarResidence_t::ncclScalarHostImmediate`] (or per-call host memory), or device memory
/// otherwise; it must outlive the operator.
pub unsafe fn red_op_create_pre_mul_sum(
    scalar: *mut c_void,
    dtype: sys::ncclDataType_t,
    comm: sys::ncclComm_t,
    residence: sys::ncclScalarResidence_t,
) -> NcclResult<sys::ncclRedOp_t> {
    let mut op = MaybeUninit::uninit();
    unsafe { sys::ncclRedOpCreatePreMulSum(op.as_mut_ptr(), scalar, dtype, residence, comm) }
        .result()?;
    Ok(unsafe { op.assume_init() })
}

/// Destroys an operator created by [`red_op_create_pre_mul_sum`].
///
/// # Safety
///
/// `op` must have been created on `comm` and must not be in flight.
pub unsafe fn red_op_destroy(op: sys::ncclRedOp_t, comm: sys::ncclComm_t) -> NcclResult<()> {
    unsafe { sys::ncclRedOpDestroy(op, comm) }.result()
}
