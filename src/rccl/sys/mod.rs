#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(improper_ctypes)]
#[doc = r" Newest ROCm version these bindings were generated from."]
pub const BINDINGS_ROCM_VERSION: &str = "7.2.4";
#[doc = r" ROCm header snapshots these bindings were generated from."]
pub const BINDINGS_ROCM_VERSIONS: &str = "6.4.4, 7.0.2, 7.2.4";
#[doc = r" Header these bindings were generated from."]
pub const BINDINGS_HEADER: &str = "rccl/rccl.h";
#[cfg(feature = "dynamic-loading")]
use std::sync::OnceLock;
#[cfg(feature = "dynamic-loading")]
fn load<F: Copy>(name: &str) -> F {
    unsafe {
        *lib()
            .get::<F>(name.as_bytes())
            .unwrap_or_else(|e| panic!("Missing symbol {name}: {e}"))
    }
}
pub use crate::hip::sys::hipStream_t;
pub use crate::hip::sys::ihipStream_t;
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const NCCL_CTA_POLICY_DEFAULT: u32 = 0;
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const NCCL_CTA_POLICY_EFFICIENCY: u32 = 1;
pub const NCCL_MAJOR: u32 = 2;
#[cfg(any(feature = "rocm-06040"))]
pub const NCCL_MINOR: u32 = 22;
#[cfg(any(feature = "rocm-07000"))]
pub const NCCL_MINOR: u32 = 26;
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const NCCL_MINOR: u32 = 27;
#[cfg(any(feature = "rocm-06040"))]
pub const NCCL_PATCH: u32 = 3;
#[cfg(any(feature = "rocm-07000"))]
pub const NCCL_PATCH: u32 = 6;
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const NCCL_PATCH: u32 = 7;
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const NCCL_SHRINK_ABORT: u32 = 1;
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const NCCL_SHRINK_DEFAULT: u32 = 0;
pub const NCCL_SPLIT_NOCOLOR: i32 = -1;
pub const NCCL_SUFFIX: &[u8; 1] = b"\0";
pub const NCCL_UNDEF_FLOAT: f64 = -1.0;
pub const NCCL_UNIQUE_ID_BYTES: u32 = 128;
#[cfg(any(feature = "rocm-06040"))]
pub const NCCL_VERSION_CODE: u32 = 22203;
#[cfg(any(feature = "rocm-07000"))]
pub const NCCL_VERSION_CODE: u32 = 22606;
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const NCCL_VERSION_CODE: u32 = 22707;
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const NCCL_WIN_COLL_SYMMETRIC: u32 = 1;
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const NCCL_WIN_DEFAULT: u32 = 0;
#[repr(C)]
#[derive(Debug)]
pub struct ncclComm {
    _unused: [u8; 0],
}
pub type ncclComm_t = *mut ncclComm;
#[cfg(any(feature = "rocm-06040", feature = "rocm-07000"))]
pub type ncclConfig_t = ncclConfig_v21700;
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub type ncclConfig_t = ncclConfig_v22700;
#[cfg(any(feature = "rocm-06040"))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct ncclConfig_v21700 {
    pub size: usize,
    pub magic: ::std::os::raw::c_uint,
    pub version: ::std::os::raw::c_uint,
    pub blocking: ::std::os::raw::c_int,
    pub cgaClusterSize: ::std::os::raw::c_int,
    pub minCTAs: ::std::os::raw::c_int,
    pub maxCTAs: ::std::os::raw::c_int,
    pub netName: *const ::std::os::raw::c_char,
    pub splitShare: ::std::os::raw::c_int,
}
#[cfg(any(feature = "rocm-07000"))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct ncclConfig_v21700 {
    pub size: usize,
    pub magic: ::std::os::raw::c_uint,
    pub version: ::std::os::raw::c_uint,
    pub blocking: ::std::os::raw::c_int,
    pub cgaClusterSize: ::std::os::raw::c_int,
    pub minCTAs: ::std::os::raw::c_int,
    pub maxCTAs: ::std::os::raw::c_int,
    pub netName: *const ::std::os::raw::c_char,
    pub splitShare: ::std::os::raw::c_int,
    pub trafficClass: ::std::os::raw::c_int,
}
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct ncclConfig_v22700 {
    pub size: usize,
    pub magic: ::std::os::raw::c_uint,
    pub version: ::std::os::raw::c_uint,
    pub blocking: ::std::os::raw::c_int,
    pub cgaClusterSize: ::std::os::raw::c_int,
    pub minCTAs: ::std::os::raw::c_int,
    pub maxCTAs: ::std::os::raw::c_int,
    pub netName: *const ::std::os::raw::c_char,
    pub splitShare: ::std::os::raw::c_int,
    pub trafficClass: ::std::os::raw::c_int,
    pub commName: *const ::std::os::raw::c_char,
    pub collnetEnable: ::std::os::raw::c_int,
    pub CTAPolicy: ::std::os::raw::c_int,
    pub shrinkShare: ::std::os::raw::c_int,
    pub nvlsCTAs: ::std::os::raw::c_int,
}
#[cfg(any(feature = "rocm-06040"))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum ncclDataType_t {
    ncclInt8 = 0,
    ncclUint8 = 1,
    ncclInt32 = 2,
    ncclUint32 = 3,
    ncclInt64 = 4,
    ncclUint64 = 5,
    ncclFloat16 = 6,
    ncclFloat32 = 7,
    ncclFloat64 = 8,
    ncclBfloat16 = 9,
    ncclFp8E4M3 = 10,
    ncclFp8E5M2 = 11,
    ncclNumTypes = 12,
}
#[cfg(any(
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum ncclDataType_t {
    ncclInt8 = 0,
    ncclUint8 = 1,
    ncclInt32 = 2,
    ncclUint32 = 3,
    ncclInt64 = 4,
    ncclUint64 = 5,
    ncclFloat16 = 6,
    ncclFloat32 = 7,
    ncclFloat64 = 8,
    ncclBfloat16 = 9,
    ncclFloat8e4m3 = 10,
    ncclFloat8e5m2 = 11,
    ncclNumTypes = 12,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum ncclRedOp_dummy_t {
    ncclNumOps_dummy = 5,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum ncclRedOp_t {
    ncclSum = 0,
    ncclProd = 1,
    ncclMax = 2,
    ncclMin = 3,
    ncclAvg = 4,
    ncclNumOps = 5,
    ncclMaxRedOp = 2147483647,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum ncclResult_t {
    ncclSuccess = 0,
    ncclUnhandledCudaError = 1,
    ncclSystemError = 2,
    ncclInternalError = 3,
    ncclInvalidArgument = 4,
    ncclInvalidUsage = 5,
    ncclRemoteError = 6,
    ncclInProgress = 7,
    ncclNumResults = 8,
}
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum ncclScalarResidence_t {
    ncclScalarDevice = 0,
    ncclScalarHostImmediate = 1,
}
pub type ncclSimInfo_t = ncclSimInfo_v22200;
#[repr(C)]
#[derive(Debug, Copy, Clone, PartialOrd, PartialEq)]
pub struct ncclSimInfo_v22200 {
    pub size: usize,
    pub magic: ::std::os::raw::c_uint,
    pub version: ::std::os::raw::c_uint,
    pub estimatedTime: f32,
}
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct ncclUniqueId {
    pub internal: [::std::os::raw::c_char; 128usize],
}
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(C)]
#[derive(Debug)]
pub struct ncclWindow {
    _unused: [u8; 0],
}
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub type ncclWindow_t = *mut ncclWindow;
impl ncclDataType_t {
    pub const ncclChar: ncclDataType_t = ncclDataType_t::ncclInt8;
}
impl ncclDataType_t {
    pub const ncclDouble: ncclDataType_t = ncclDataType_t::ncclFloat64;
}
impl ncclDataType_t {
    pub const ncclFloat: ncclDataType_t = ncclDataType_t::ncclFloat32;
}
impl ncclDataType_t {
    pub const ncclHalf: ncclDataType_t = ncclDataType_t::ncclFloat16;
}
impl ncclDataType_t {
    pub const ncclInt: ncclDataType_t = ncclDataType_t::ncclInt32;
}
pub unsafe fn ncclAllGather(
    sendbuff: *const ::std::os::raw::c_void,
    recvbuff: *mut ::std::os::raw::c_void,
    sendcount: usize,
    datatype: ncclDataType_t,
    comm: ncclComm_t,
    stream: hipStream_t,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            usize,
            ncclDataType_t,
            ncclComm_t,
            hipStream_t,
        ) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclAllGather") });
        unsafe { _f(sendbuff, recvbuff, sendcount, datatype, comm, stream) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclAllGather(
                sendbuff: *const ::std::os::raw::c_void,
                recvbuff: *mut ::std::os::raw::c_void,
                sendcount: usize,
                datatype: ncclDataType_t,
                comm: ncclComm_t,
                stream: hipStream_t,
            ) -> ncclResult_t;
        }
        unsafe { ncclAllGather(sendbuff, recvbuff, sendcount, datatype, comm, stream) }
    }
}
pub unsafe fn ncclAllReduce(
    sendbuff: *const ::std::os::raw::c_void,
    recvbuff: *mut ::std::os::raw::c_void,
    count: usize,
    datatype: ncclDataType_t,
    op: ncclRedOp_t,
    comm: ncclComm_t,
    stream: hipStream_t,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            usize,
            ncclDataType_t,
            ncclRedOp_t,
            ncclComm_t,
            hipStream_t,
        ) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclAllReduce") });
        unsafe { _f(sendbuff, recvbuff, count, datatype, op, comm, stream) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclAllReduce(
                sendbuff: *const ::std::os::raw::c_void,
                recvbuff: *mut ::std::os::raw::c_void,
                count: usize,
                datatype: ncclDataType_t,
                op: ncclRedOp_t,
                comm: ncclComm_t,
                stream: hipStream_t,
            ) -> ncclResult_t;
        }
        unsafe { ncclAllReduce(sendbuff, recvbuff, count, datatype, op, comm, stream) }
    }
}
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn ncclAllReduceWithBias(
    sendbuff: *const ::std::os::raw::c_void,
    recvbuff: *mut ::std::os::raw::c_void,
    count: usize,
    datatype: ncclDataType_t,
    op: ncclRedOp_t,
    comm: ncclComm_t,
    stream: hipStream_t,
    acc: *const ::std::os::raw::c_void,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            usize,
            ncclDataType_t,
            ncclRedOp_t,
            ncclComm_t,
            hipStream_t,
            *const ::std::os::raw::c_void,
        ) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclAllReduceWithBias") });
        unsafe { _f(sendbuff, recvbuff, count, datatype, op, comm, stream, acc) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclAllReduceWithBias(
                sendbuff: *const ::std::os::raw::c_void,
                recvbuff: *mut ::std::os::raw::c_void,
                count: usize,
                datatype: ncclDataType_t,
                op: ncclRedOp_t,
                comm: ncclComm_t,
                stream: hipStream_t,
                acc: *const ::std::os::raw::c_void,
            ) -> ncclResult_t;
        }
        unsafe { ncclAllReduceWithBias(sendbuff, recvbuff, count, datatype, op, comm, stream, acc) }
    }
}
pub unsafe fn ncclAllToAll(
    sendbuff: *const ::std::os::raw::c_void,
    recvbuff: *mut ::std::os::raw::c_void,
    count: usize,
    datatype: ncclDataType_t,
    comm: ncclComm_t,
    stream: hipStream_t,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            usize,
            ncclDataType_t,
            ncclComm_t,
            hipStream_t,
        ) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclAllToAll") });
        unsafe { _f(sendbuff, recvbuff, count, datatype, comm, stream) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclAllToAll(
                sendbuff: *const ::std::os::raw::c_void,
                recvbuff: *mut ::std::os::raw::c_void,
                count: usize,
                datatype: ncclDataType_t,
                comm: ncclComm_t,
                stream: hipStream_t,
            ) -> ncclResult_t;
        }
        unsafe { ncclAllToAll(sendbuff, recvbuff, count, datatype, comm, stream) }
    }
}
pub unsafe fn ncclAllToAllv(
    sendbuff: *const ::std::os::raw::c_void,
    sendcounts: *const usize,
    sdispls: *const usize,
    recvbuff: *mut ::std::os::raw::c_void,
    recvcounts: *const usize,
    rdispls: *const usize,
    datatype: ncclDataType_t,
    comm: ncclComm_t,
    stream: hipStream_t,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const ::std::os::raw::c_void,
            *const usize,
            *const usize,
            *mut ::std::os::raw::c_void,
            *const usize,
            *const usize,
            ncclDataType_t,
            ncclComm_t,
            hipStream_t,
        ) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclAllToAllv") });
        unsafe {
            _f(
                sendbuff, sendcounts, sdispls, recvbuff, recvcounts, rdispls, datatype, comm,
                stream,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclAllToAllv(
                sendbuff: *const ::std::os::raw::c_void,
                sendcounts: *const usize,
                sdispls: *const usize,
                recvbuff: *mut ::std::os::raw::c_void,
                recvcounts: *const usize,
                rdispls: *const usize,
                datatype: ncclDataType_t,
                comm: ncclComm_t,
                stream: hipStream_t,
            ) -> ncclResult_t;
        }
        unsafe {
            ncclAllToAllv(
                sendbuff, sendcounts, sdispls, recvbuff, recvcounts, rdispls, datatype, comm,
                stream,
            )
        }
    }
}
pub unsafe fn ncclBcast(
    buff: *mut ::std::os::raw::c_void,
    count: usize,
    datatype: ncclDataType_t,
    root: ::std::os::raw::c_int,
    comm: ncclComm_t,
    stream: hipStream_t,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *mut ::std::os::raw::c_void,
            usize,
            ncclDataType_t,
            ::std::os::raw::c_int,
            ncclComm_t,
            hipStream_t,
        ) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclBcast") });
        unsafe { _f(buff, count, datatype, root, comm, stream) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclBcast(
                buff: *mut ::std::os::raw::c_void,
                count: usize,
                datatype: ncclDataType_t,
                root: ::std::os::raw::c_int,
                comm: ncclComm_t,
                stream: hipStream_t,
            ) -> ncclResult_t;
        }
        unsafe { ncclBcast(buff, count, datatype, root, comm, stream) }
    }
}
pub unsafe fn ncclBroadcast(
    sendbuff: *const ::std::os::raw::c_void,
    recvbuff: *mut ::std::os::raw::c_void,
    count: usize,
    datatype: ncclDataType_t,
    root: ::std::os::raw::c_int,
    comm: ncclComm_t,
    stream: hipStream_t,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            usize,
            ncclDataType_t,
            ::std::os::raw::c_int,
            ncclComm_t,
            hipStream_t,
        ) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclBroadcast") });
        unsafe { _f(sendbuff, recvbuff, count, datatype, root, comm, stream) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclBroadcast(
                sendbuff: *const ::std::os::raw::c_void,
                recvbuff: *mut ::std::os::raw::c_void,
                count: usize,
                datatype: ncclDataType_t,
                root: ::std::os::raw::c_int,
                comm: ncclComm_t,
                stream: hipStream_t,
            ) -> ncclResult_t;
        }
        unsafe { ncclBroadcast(sendbuff, recvbuff, count, datatype, root, comm, stream) }
    }
}
pub unsafe fn ncclCommAbort(comm: ncclComm_t) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(ncclComm_t) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclCommAbort") });
        unsafe { _f(comm) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclCommAbort(comm: ncclComm_t) -> ncclResult_t;
        }
        unsafe { ncclCommAbort(comm) }
    }
}
pub unsafe fn ncclCommCount(comm: ncclComm_t, count: *mut ::std::os::raw::c_int) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(ncclComm_t, *mut ::std::os::raw::c_int) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclCommCount") });
        unsafe { _f(comm, count) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclCommCount(comm: ncclComm_t, count: *mut ::std::os::raw::c_int) -> ncclResult_t;
        }
        unsafe { ncclCommCount(comm, count) }
    }
}
pub unsafe fn ncclCommCuDevice(
    comm: ncclComm_t,
    device: *mut ::std::os::raw::c_int,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(ncclComm_t, *mut ::std::os::raw::c_int) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclCommCuDevice") });
        unsafe { _f(comm, device) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclCommCuDevice(
                comm: ncclComm_t,
                device: *mut ::std::os::raw::c_int,
            ) -> ncclResult_t;
        }
        unsafe { ncclCommCuDevice(comm, device) }
    }
}
pub unsafe fn ncclCommDeregister(
    comm: ncclComm_t,
    handle: *mut ::std::os::raw::c_void,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(ncclComm_t, *mut ::std::os::raw::c_void) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclCommDeregister") });
        unsafe { _f(comm, handle) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclCommDeregister(
                comm: ncclComm_t,
                handle: *mut ::std::os::raw::c_void,
            ) -> ncclResult_t;
        }
        unsafe { ncclCommDeregister(comm, handle) }
    }
}
pub unsafe fn ncclCommDestroy(comm: ncclComm_t) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(ncclComm_t) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclCommDestroy") });
        unsafe { _f(comm) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclCommDestroy(comm: ncclComm_t) -> ncclResult_t;
        }
        unsafe { ncclCommDestroy(comm) }
    }
}
pub unsafe fn ncclCommFinalize(comm: ncclComm_t) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(ncclComm_t) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclCommFinalize") });
        unsafe { _f(comm) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclCommFinalize(comm: ncclComm_t) -> ncclResult_t;
        }
        unsafe { ncclCommFinalize(comm) }
    }
}
pub unsafe fn ncclCommGetAsyncError(
    comm: ncclComm_t,
    asyncError: *mut ncclResult_t,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(ncclComm_t, *mut ncclResult_t) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclCommGetAsyncError") });
        unsafe { _f(comm, asyncError) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclCommGetAsyncError(
                comm: ncclComm_t,
                asyncError: *mut ncclResult_t,
            ) -> ncclResult_t;
        }
        unsafe { ncclCommGetAsyncError(comm, asyncError) }
    }
}
pub unsafe fn ncclCommInitAll(
    comm: *mut ncclComm_t,
    ndev: ::std::os::raw::c_int,
    devlist: *const ::std::os::raw::c_int,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *mut ncclComm_t,
            ::std::os::raw::c_int,
            *const ::std::os::raw::c_int,
        ) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclCommInitAll") });
        unsafe { _f(comm, ndev, devlist) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclCommInitAll(
                comm: *mut ncclComm_t,
                ndev: ::std::os::raw::c_int,
                devlist: *const ::std::os::raw::c_int,
            ) -> ncclResult_t;
        }
        unsafe { ncclCommInitAll(comm, ndev, devlist) }
    }
}
pub unsafe fn ncclCommInitRank(
    comm: *mut ncclComm_t,
    nranks: ::std::os::raw::c_int,
    commId: ncclUniqueId,
    rank: ::std::os::raw::c_int,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *mut ncclComm_t,
            ::std::os::raw::c_int,
            ncclUniqueId,
            ::std::os::raw::c_int,
        ) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclCommInitRank") });
        unsafe { _f(comm, nranks, commId, rank) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclCommInitRank(
                comm: *mut ncclComm_t,
                nranks: ::std::os::raw::c_int,
                commId: ncclUniqueId,
                rank: ::std::os::raw::c_int,
            ) -> ncclResult_t;
        }
        unsafe { ncclCommInitRank(comm, nranks, commId, rank) }
    }
}
pub unsafe fn ncclCommInitRankConfig(
    comm: *mut ncclComm_t,
    nranks: ::std::os::raw::c_int,
    commId: ncclUniqueId,
    rank: ::std::os::raw::c_int,
    config: *mut ncclConfig_t,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *mut ncclComm_t,
            ::std::os::raw::c_int,
            ncclUniqueId,
            ::std::os::raw::c_int,
            *mut ncclConfig_t,
        ) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclCommInitRankConfig") });
        unsafe { _f(comm, nranks, commId, rank, config) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclCommInitRankConfig(
                comm: *mut ncclComm_t,
                nranks: ::std::os::raw::c_int,
                commId: ncclUniqueId,
                rank: ::std::os::raw::c_int,
                config: *mut ncclConfig_t,
            ) -> ncclResult_t;
        }
        unsafe { ncclCommInitRankConfig(comm, nranks, commId, rank, config) }
    }
}
#[cfg(any(
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn ncclCommInitRankScalable(
    newcomm: *mut ncclComm_t,
    nranks: ::std::os::raw::c_int,
    myrank: ::std::os::raw::c_int,
    nId: ::std::os::raw::c_int,
    commIds: *mut ncclUniqueId,
    config: *mut ncclConfig_t,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *mut ncclComm_t,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            *mut ncclUniqueId,
            *mut ncclConfig_t,
        ) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclCommInitRankScalable") });
        unsafe { _f(newcomm, nranks, myrank, nId, commIds, config) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclCommInitRankScalable(
                newcomm: *mut ncclComm_t,
                nranks: ::std::os::raw::c_int,
                myrank: ::std::os::raw::c_int,
                nId: ::std::os::raw::c_int,
                commIds: *mut ncclUniqueId,
                config: *mut ncclConfig_t,
            ) -> ncclResult_t;
        }
        unsafe { ncclCommInitRankScalable(newcomm, nranks, myrank, nId, commIds, config) }
    }
}
pub unsafe fn ncclCommRegister(
    comm: ncclComm_t,
    buff: *mut ::std::os::raw::c_void,
    size: usize,
    handle: *mut *mut ::std::os::raw::c_void,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            ncclComm_t,
            *mut ::std::os::raw::c_void,
            usize,
            *mut *mut ::std::os::raw::c_void,
        ) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclCommRegister") });
        unsafe { _f(comm, buff, size, handle) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclCommRegister(
                comm: ncclComm_t,
                buff: *mut ::std::os::raw::c_void,
                size: usize,
                handle: *mut *mut ::std::os::raw::c_void,
            ) -> ncclResult_t;
        }
        unsafe { ncclCommRegister(comm, buff, size, handle) }
    }
}
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn ncclCommShrink(
    comm: ncclComm_t,
    excludeRanksList: *mut ::std::os::raw::c_int,
    excludeRanksCount: ::std::os::raw::c_int,
    newcomm: *mut ncclComm_t,
    config: *mut ncclConfig_t,
    shrinkFlags: ::std::os::raw::c_int,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            ncclComm_t,
            *mut ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            *mut ncclComm_t,
            *mut ncclConfig_t,
            ::std::os::raw::c_int,
        ) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclCommShrink") });
        unsafe {
            _f(
                comm,
                excludeRanksList,
                excludeRanksCount,
                newcomm,
                config,
                shrinkFlags,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclCommShrink(
                comm: ncclComm_t,
                excludeRanksList: *mut ::std::os::raw::c_int,
                excludeRanksCount: ::std::os::raw::c_int,
                newcomm: *mut ncclComm_t,
                config: *mut ncclConfig_t,
                shrinkFlags: ::std::os::raw::c_int,
            ) -> ncclResult_t;
        }
        unsafe {
            ncclCommShrink(
                comm,
                excludeRanksList,
                excludeRanksCount,
                newcomm,
                config,
                shrinkFlags,
            )
        }
    }
}
pub unsafe fn ncclCommSplit(
    comm: ncclComm_t,
    color: ::std::os::raw::c_int,
    key: ::std::os::raw::c_int,
    newcomm: *mut ncclComm_t,
    config: *mut ncclConfig_t,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            ncclComm_t,
            ::std::os::raw::c_int,
            ::std::os::raw::c_int,
            *mut ncclComm_t,
            *mut ncclConfig_t,
        ) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclCommSplit") });
        unsafe { _f(comm, color, key, newcomm, config) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclCommSplit(
                comm: ncclComm_t,
                color: ::std::os::raw::c_int,
                key: ::std::os::raw::c_int,
                newcomm: *mut ncclComm_t,
                config: *mut ncclConfig_t,
            ) -> ncclResult_t;
        }
        unsafe { ncclCommSplit(comm, color, key, newcomm, config) }
    }
}
pub unsafe fn ncclCommUserRank(comm: ncclComm_t, rank: *mut ::std::os::raw::c_int) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(ncclComm_t, *mut ::std::os::raw::c_int) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclCommUserRank") });
        unsafe { _f(comm, rank) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclCommUserRank(comm: ncclComm_t, rank: *mut ::std::os::raw::c_int)
            -> ncclResult_t;
        }
        unsafe { ncclCommUserRank(comm, rank) }
    }
}
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn ncclCommWindowDeregister(comm: ncclComm_t, win: ncclWindow_t) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(ncclComm_t, ncclWindow_t) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclCommWindowDeregister") });
        unsafe { _f(comm, win) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclCommWindowDeregister(comm: ncclComm_t, win: ncclWindow_t) -> ncclResult_t;
        }
        unsafe { ncclCommWindowDeregister(comm, win) }
    }
}
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn ncclCommWindowRegister(
    comm: ncclComm_t,
    buff: *mut ::std::os::raw::c_void,
    size: usize,
    win: *mut ncclWindow_t,
    winFlags: ::std::os::raw::c_int,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            ncclComm_t,
            *mut ::std::os::raw::c_void,
            usize,
            *mut ncclWindow_t,
            ::std::os::raw::c_int,
        ) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclCommWindowRegister") });
        unsafe { _f(comm, buff, size, win, winFlags) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclCommWindowRegister(
                comm: ncclComm_t,
                buff: *mut ::std::os::raw::c_void,
                size: usize,
                win: *mut ncclWindow_t,
                winFlags: ::std::os::raw::c_int,
            ) -> ncclResult_t;
        }
        unsafe { ncclCommWindowRegister(comm, buff, size, win, winFlags) }
    }
}
pub unsafe fn ncclGather(
    sendbuff: *const ::std::os::raw::c_void,
    recvbuff: *mut ::std::os::raw::c_void,
    sendcount: usize,
    datatype: ncclDataType_t,
    root: ::std::os::raw::c_int,
    comm: ncclComm_t,
    stream: hipStream_t,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            usize,
            ncclDataType_t,
            ::std::os::raw::c_int,
            ncclComm_t,
            hipStream_t,
        ) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclGather") });
        unsafe { _f(sendbuff, recvbuff, sendcount, datatype, root, comm, stream) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclGather(
                sendbuff: *const ::std::os::raw::c_void,
                recvbuff: *mut ::std::os::raw::c_void,
                sendcount: usize,
                datatype: ncclDataType_t,
                root: ::std::os::raw::c_int,
                comm: ncclComm_t,
                stream: hipStream_t,
            ) -> ncclResult_t;
        }
        unsafe { ncclGather(sendbuff, recvbuff, sendcount, datatype, root, comm, stream) }
    }
}
pub unsafe fn ncclGetErrorString(result: ncclResult_t) -> *const ::std::os::raw::c_char {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(ncclResult_t) -> *const ::std::os::raw::c_char;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclGetErrorString") });
        unsafe { _f(result) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclGetErrorString(result: ncclResult_t) -> *const ::std::os::raw::c_char;
        }
        unsafe { ncclGetErrorString(result) }
    }
}
pub unsafe fn ncclGetLastError(comm: ncclComm_t) -> *const ::std::os::raw::c_char {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(ncclComm_t) -> *const ::std::os::raw::c_char;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclGetLastError") });
        unsafe { _f(comm) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclGetLastError(comm: ncclComm_t) -> *const ::std::os::raw::c_char;
        }
        unsafe { ncclGetLastError(comm) }
    }
}
pub unsafe fn ncclGetUniqueId(uniqueId: *mut ncclUniqueId) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut ncclUniqueId) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclGetUniqueId") });
        unsafe { _f(uniqueId) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclGetUniqueId(uniqueId: *mut ncclUniqueId) -> ncclResult_t;
        }
        unsafe { ncclGetUniqueId(uniqueId) }
    }
}
pub unsafe fn ncclGetVersion(version: *mut ::std::os::raw::c_int) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut ::std::os::raw::c_int) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclGetVersion") });
        unsafe { _f(version) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclGetVersion(version: *mut ::std::os::raw::c_int) -> ncclResult_t;
        }
        unsafe { ncclGetVersion(version) }
    }
}
pub unsafe fn ncclGroupEnd() -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn() -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclGroupEnd") });
        unsafe { _f() }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclGroupEnd() -> ncclResult_t;
        }
        unsafe { ncclGroupEnd() }
    }
}
pub unsafe fn ncclGroupSimulateEnd(simInfo: *mut ncclSimInfo_t) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut ncclSimInfo_t) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclGroupSimulateEnd") });
        unsafe { _f(simInfo) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclGroupSimulateEnd(simInfo: *mut ncclSimInfo_t) -> ncclResult_t;
        }
        unsafe { ncclGroupSimulateEnd(simInfo) }
    }
}
pub unsafe fn ncclGroupStart() -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn() -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclGroupStart") });
        unsafe { _f() }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclGroupStart() -> ncclResult_t;
        }
        unsafe { ncclGroupStart() }
    }
}
pub unsafe fn ncclMemAlloc(ptr: *mut *mut ::std::os::raw::c_void, size: usize) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut *mut ::std::os::raw::c_void, usize) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclMemAlloc") });
        unsafe { _f(ptr, size) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclMemAlloc(ptr: *mut *mut ::std::os::raw::c_void, size: usize) -> ncclResult_t;
        }
        unsafe { ncclMemAlloc(ptr, size) }
    }
}
pub unsafe fn ncclMemFree(ptr: *mut ::std::os::raw::c_void) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut ::std::os::raw::c_void) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclMemFree") });
        unsafe { _f(ptr) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclMemFree(ptr: *mut ::std::os::raw::c_void) -> ncclResult_t;
        }
        unsafe { ncclMemFree(ptr) }
    }
}
pub unsafe fn ncclRecv(
    recvbuff: *mut ::std::os::raw::c_void,
    count: usize,
    datatype: ncclDataType_t,
    peer: ::std::os::raw::c_int,
    comm: ncclComm_t,
    stream: hipStream_t,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *mut ::std::os::raw::c_void,
            usize,
            ncclDataType_t,
            ::std::os::raw::c_int,
            ncclComm_t,
            hipStream_t,
        ) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclRecv") });
        unsafe { _f(recvbuff, count, datatype, peer, comm, stream) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclRecv(
                recvbuff: *mut ::std::os::raw::c_void,
                count: usize,
                datatype: ncclDataType_t,
                peer: ::std::os::raw::c_int,
                comm: ncclComm_t,
                stream: hipStream_t,
            ) -> ncclResult_t;
        }
        unsafe { ncclRecv(recvbuff, count, datatype, peer, comm, stream) }
    }
}
pub unsafe fn ncclRedOpCreatePreMulSum(
    op: *mut ncclRedOp_t,
    scalar: *mut ::std::os::raw::c_void,
    datatype: ncclDataType_t,
    residence: ncclScalarResidence_t,
    comm: ncclComm_t,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *mut ncclRedOp_t,
            *mut ::std::os::raw::c_void,
            ncclDataType_t,
            ncclScalarResidence_t,
            ncclComm_t,
        ) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclRedOpCreatePreMulSum") });
        unsafe { _f(op, scalar, datatype, residence, comm) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclRedOpCreatePreMulSum(
                op: *mut ncclRedOp_t,
                scalar: *mut ::std::os::raw::c_void,
                datatype: ncclDataType_t,
                residence: ncclScalarResidence_t,
                comm: ncclComm_t,
            ) -> ncclResult_t;
        }
        unsafe { ncclRedOpCreatePreMulSum(op, scalar, datatype, residence, comm) }
    }
}
pub unsafe fn ncclRedOpDestroy(op: ncclRedOp_t, comm: ncclComm_t) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(ncclRedOp_t, ncclComm_t) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclRedOpDestroy") });
        unsafe { _f(op, comm) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclRedOpDestroy(op: ncclRedOp_t, comm: ncclComm_t) -> ncclResult_t;
        }
        unsafe { ncclRedOpDestroy(op, comm) }
    }
}
pub unsafe fn ncclReduce(
    sendbuff: *const ::std::os::raw::c_void,
    recvbuff: *mut ::std::os::raw::c_void,
    count: usize,
    datatype: ncclDataType_t,
    op: ncclRedOp_t,
    root: ::std::os::raw::c_int,
    comm: ncclComm_t,
    stream: hipStream_t,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            usize,
            ncclDataType_t,
            ncclRedOp_t,
            ::std::os::raw::c_int,
            ncclComm_t,
            hipStream_t,
        ) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclReduce") });
        unsafe { _f(sendbuff, recvbuff, count, datatype, op, root, comm, stream) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclReduce(
                sendbuff: *const ::std::os::raw::c_void,
                recvbuff: *mut ::std::os::raw::c_void,
                count: usize,
                datatype: ncclDataType_t,
                op: ncclRedOp_t,
                root: ::std::os::raw::c_int,
                comm: ncclComm_t,
                stream: hipStream_t,
            ) -> ncclResult_t;
        }
        unsafe { ncclReduce(sendbuff, recvbuff, count, datatype, op, root, comm, stream) }
    }
}
pub unsafe fn ncclReduceScatter(
    sendbuff: *const ::std::os::raw::c_void,
    recvbuff: *mut ::std::os::raw::c_void,
    recvcount: usize,
    datatype: ncclDataType_t,
    op: ncclRedOp_t,
    comm: ncclComm_t,
    stream: hipStream_t,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            usize,
            ncclDataType_t,
            ncclRedOp_t,
            ncclComm_t,
            hipStream_t,
        ) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclReduceScatter") });
        unsafe { _f(sendbuff, recvbuff, recvcount, datatype, op, comm, stream) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclReduceScatter(
                sendbuff: *const ::std::os::raw::c_void,
                recvbuff: *mut ::std::os::raw::c_void,
                recvcount: usize,
                datatype: ncclDataType_t,
                op: ncclRedOp_t,
                comm: ncclComm_t,
                stream: hipStream_t,
            ) -> ncclResult_t;
        }
        unsafe { ncclReduceScatter(sendbuff, recvbuff, recvcount, datatype, op, comm, stream) }
    }
}
#[cfg(any(
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn ncclResetDebugInit() {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn();
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclResetDebugInit") });
        unsafe { _f() }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclResetDebugInit();
        }
        unsafe { ncclResetDebugInit() }
    }
}
pub unsafe fn ncclScatter(
    sendbuff: *const ::std::os::raw::c_void,
    recvbuff: *mut ::std::os::raw::c_void,
    recvcount: usize,
    datatype: ncclDataType_t,
    root: ::std::os::raw::c_int,
    comm: ncclComm_t,
    stream: hipStream_t,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const ::std::os::raw::c_void,
            *mut ::std::os::raw::c_void,
            usize,
            ncclDataType_t,
            ::std::os::raw::c_int,
            ncclComm_t,
            hipStream_t,
        ) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclScatter") });
        unsafe { _f(sendbuff, recvbuff, recvcount, datatype, root, comm, stream) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclScatter(
                sendbuff: *const ::std::os::raw::c_void,
                recvbuff: *mut ::std::os::raw::c_void,
                recvcount: usize,
                datatype: ncclDataType_t,
                root: ::std::os::raw::c_int,
                comm: ncclComm_t,
                stream: hipStream_t,
            ) -> ncclResult_t;
        }
        unsafe { ncclScatter(sendbuff, recvbuff, recvcount, datatype, root, comm, stream) }
    }
}
pub unsafe fn ncclSend(
    sendbuff: *const ::std::os::raw::c_void,
    count: usize,
    datatype: ncclDataType_t,
    peer: ::std::os::raw::c_int,
    comm: ncclComm_t,
    stream: hipStream_t,
) -> ncclResult_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const ::std::os::raw::c_void,
            usize,
            ncclDataType_t,
            ::std::os::raw::c_int,
            ncclComm_t,
            hipStream_t,
        ) -> ncclResult_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("ncclSend") });
        unsafe { _f(sendbuff, count, datatype, peer, comm, stream) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn ncclSend(
                sendbuff: *const ::std::os::raw::c_void,
                count: usize,
                datatype: ncclDataType_t,
                peer: ::std::os::raw::c_int,
                comm: ncclComm_t,
                stream: hipStream_t,
            ) -> ncclResult_t;
        }
        unsafe { ncclSend(sendbuff, count, datatype, peer, comm, stream) }
    }
}
#[cfg(feature = "dynamic-loading")]
pub unsafe fn is_lib_present() -> bool {
    let choices = crate::get_lib_name_candidates("rccl", &["librccl.so.1", "librccl.so"]);
    choices
        .iter()
        .any(|choice| ::libloading::Library::new(choice).is_ok())
}
#[cfg(feature = "dynamic-loading")]
pub unsafe fn lib() -> &'static ::libloading::Library {
    static LIB: OnceLock<::libloading::Library> = OnceLock::new();
    LIB.get_or_init(|| {
        let choices = crate::get_lib_name_candidates("rccl", &["librccl.so.1", "librccl.so"]);
        for choice in choices.iter() {
            if let Ok(lib) = ::libloading::Library::new(choice) {
                return lib;
            }
        }
        crate::panic_no_lib_found("rccl", &choices);
    })
}
