#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(improper_ctypes)]
#[doc = r" Newest ROCm version these bindings were generated from."]
pub const BINDINGS_ROCM_VERSION: &str = "10.2.0";
#[doc = r" ROCm header snapshots these bindings were generated from."]
pub const BINDINGS_ROCM_VERSIONS: &str = "7.14.0, 10.0.0, 10.1.0, 10.2.0";
#[doc = r" Header these bindings were generated from."]
pub const BINDINGS_HEADER: &str = "hipfile.h";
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
#[cfg(any(feature = "rocm-07140", feature = "rocm-10000", feature = "rocm-10010"))]
pub use crate::hip::sys::hipError_t;
#[cfg(any(feature = "rocm-10020"))]
pub use crate::hip::sys::hipError_t;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub use crate::hip::sys::hipStream_t;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub use crate::hip::sys::ihipStream_t;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const HIPFILE_BASE_ERR: u32 = 5000;
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
pub const HIPFILE_GPU_UUID_LEN: u32 = 16;
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
pub const HIPFILE_MAX_GPUS: u32 = 16;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const HIPFILE_RDMA_REGISTER: u32 = 1;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const HIPFILE_RDMA_RELAXED_ORDERING: u32 = 2;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const HIPFILE_STREAM_FIXED_BUF_OFFSET: u32 = 1;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const HIPFILE_STREAM_FIXED_FILE_OFFSET: u32 = 2;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const HIPFILE_STREAM_FIXED_FILE_SIZE: u32 = 4;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const HIPFILE_STREAM_FLAGS_MASK: u32 = 15;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const HIPFILE_STREAM_PAGE_ALIGNED_INPUTS: u32 = 8;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const HIPFILE_VERSION_MAJOR: u32 = 0;
#[cfg(any(feature = "rocm-07140"))]
pub const HIPFILE_VERSION_MINOR: u32 = 3;
#[cfg(any(feature = "rocm-10000"))]
pub const HIPFILE_VERSION_MINOR: u32 = 4;
#[cfg(any(feature = "rocm-10010"))]
pub const HIPFILE_VERSION_MINOR: u32 = 5;
#[cfg(any(feature = "rocm-10020"))]
pub const HIPFILE_VERSION_MINOR: u32 = 6;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub const HIPFILE_VERSION_PATCH: u32 = 0;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub type __off_t = ::std::os::raw::c_long;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub type __syscall_slong_t = ::std::os::raw::c_long;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub type __time_t = ::std::os::raw::c_long;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub type hipFileBatchHandle_t = *mut ::std::os::raw::c_void;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipFileBatchMode {
    hipFileBatch = 1,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipFileBoolConfigParameter_t {
    hipFileParamPropertiesUsePollMode = 0,
    hipFileParamPropertiesAllowCompatMode = 1,
    hipFileParamForceCompatMode = 2,
    hipFileParamFsMiscApiCheckAggressive = 3,
    hipFileParamExecutionParallelIO = 4,
    hipFileParamProfileNvtx = 5,
    hipFileParamPropertiesAllowSystemMemory = 6,
    hipFileParamUsePcip2pdma = 7,
    hipFileParamPreferIOUring = 8,
    hipFileParamForceOdirectMode = 9,
    hipFileParamSkipTopologyDetection = 10,
    hipFileParamStreamMemopsBypass = 11,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hipFileDescr {
    pub type_: hipFileFileHandleType_t,
    pub handle: hipFileDescr__bindgen_ty_1,
    pub fs_ops: *const hipFileFSOps_t,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(C)]
#[derive(Copy, Clone)]
pub union hipFileDescr__bindgen_ty_1 {
    pub fd: ::std::os::raw::c_int,
    pub hFile: *mut ::std::os::raw::c_void,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub type hipFileDescr_t = hipFileDescr;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipFileDriverControlFlags {
    hipFileUsePollMode = 0,
    hipFileAllowCompatMode = 1,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipFileDriverProps {
    pub nvfs: hipFileDriverProps__bindgen_ty_1,
    pub feature_flags: ::std::os::raw::c_uint,
    pub max_device_cache_size: u64,
    pub per_buffer_cache_size: u64,
    pub max_device_pinned_mem_size: u64,
    pub max_batch_io_count: ::std::os::raw::c_uint,
    pub max_batch_io_timeout_msecs: ::std::os::raw::c_uint,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipFileDriverProps__bindgen_ty_1 {
    pub major_version: ::std::os::raw::c_uint,
    pub minor_version: ::std::os::raw::c_uint,
    pub poll_thresh_size: u64,
    pub max_direct_io_size: u64,
    pub driver_status_flags: ::std::os::raw::c_uint,
    pub driver_control_flags: ::std::os::raw::c_uint,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub type hipFileDriverProps_t = hipFileDriverProps;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipFileDriverStatusFlags {
    hipFileLustreSupported = 0,
    hipFileWekaFSSupported = 1,
    hipFileNFSSupported = 2,
    hipFileGPFSSupported = 3,
    hipFileNVMeSupported = 4,
    hipFileNVMeoFSupported = 5,
    hipFileSCSISupported = 6,
    hipFileScaleFluxCSDSupported = 7,
    hipFileNVMeshSupported = 8,
    hipFileBeeGFSSupported = 9,
    hipFileNVMeP2PSupported = 11,
    hipFileScatefsSupported = 12,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipFileError {
    pub err: hipFileOpError_t,
    pub hip_drv_err: hipError_t,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub type hipFileError_t = hipFileError;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipFileFSOps {
    pub fs_type: ::std::option::Option<
        unsafe extern "C" fn(handle: *mut ::std::os::raw::c_void) -> *const ::std::os::raw::c_char,
    >,
    pub getRDMADeviceList: ::std::option::Option<
        unsafe extern "C" fn(
            handle: *mut ::std::os::raw::c_void,
            hostaddrs: *mut *mut sockaddr,
        ) -> ::std::os::raw::c_int,
    >,
    pub getRDMADevicePriority: ::std::option::Option<
        unsafe extern "C" fn(
            handle: *mut ::std::os::raw::c_void,
            arg1: *mut ::std::os::raw::c_char,
            arg2: usize,
            arg3: hoff_t,
            hostaddr: *mut sockaddr,
        ) -> ::std::os::raw::c_int,
    >,
    pub read: ::std::option::Option<
        unsafe extern "C" fn(
            handle: *mut ::std::os::raw::c_void,
            arg1: *mut ::std::os::raw::c_char,
            arg2: usize,
            arg3: hoff_t,
            arg4: *mut hipFileRDMAInfo_t,
        ) -> isize,
    >,
    pub write: ::std::option::Option<
        unsafe extern "C" fn(
            handle: *mut ::std::os::raw::c_void,
            arg1: *const ::std::os::raw::c_char,
            arg2: usize,
            arg3: hoff_t,
            arg4: *mut hipFileRDMAInfo_t,
        ) -> isize,
    >,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub type hipFileFSOps_t = hipFileFSOps;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipFileFeatureFlags {
    hipFileDynRoutingSupported = 0,
    hipFileBatchIOSupported = 1,
    hipFileStreamsSupported = 2,
    hipFileParallelIOSupported = 3,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipFileFileHandleType {
    hipFileHandleTypeOpaqueFD = 1,
    hipFileHandleTypeOpaqueWin32 = 2,
    hipFileHandleTypeUserspaceFS = 3,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub type hipFileHandle_t = *mut ::std::os::raw::c_void;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipFileIOEvents {
    pub cookie: *mut ::std::os::raw::c_void,
    pub status: hipFileStatus_t,
    pub ret: usize,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub type hipFileIOEvents_t = hipFileIOEvents;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hipFileIOParams {
    pub mode: hipFileBatchMode_t,
    pub u: hipFileIOParams__bindgen_ty_1,
    pub fh: hipFileHandle_t,
    pub opcode: hipFileOpcode_t,
    pub cookie: *mut ::std::os::raw::c_void,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(C)]
#[derive(Copy, Clone)]
pub union hipFileIOParams__bindgen_ty_1 {
    pub batch: hipFileIOParams__bindgen_ty_1__bindgen_ty_1,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipFileIOParams__bindgen_ty_1__bindgen_ty_1 {
    pub devPtr_base: *mut ::std::os::raw::c_void,
    pub file_offset: i64,
    pub devPtr_offset: i64,
    pub size: usize,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub type hipFileIOParams_t = hipFileIOParams;
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipFileOpCounter {
    pub ok: u64,
    pub err: u64,
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
pub type hipFileOpCounter_t = hipFileOpCounter;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipFileOpError {
    hipFileSuccess = 0,
    hipFileDriverNotInitialized = 5001,
    hipFileDriverInvalidProps = 5002,
    hipFileDriverUnsupportedLimit = 5003,
    hipFileDriverVersionMismatch = 5004,
    hipFileDriverVersionReadError = 5005,
    hipFileDriverClosing = 5006,
    hipFilePlatformNotSupported = 5007,
    hipFileIONotSupported = 5008,
    hipFileDeviceNotSupported = 5009,
    hipFileDriverError = 5010,
    hipFileHipDriverError = 5011,
    hipFileHipPointerInvalid = 5012,
    hipFileHipMemoryTypeInvalid = 5013,
    hipFileHipPointerRangeError = 5014,
    hipFileHipContextMismatch = 5015,
    hipFileInvalidMappingSize = 5016,
    hipFileInvalidMappingRange = 5017,
    hipFileInvalidFileType = 5018,
    hipFileInvalidFileOpenFlag = 5019,
    hipFileDIONotSet = 5020,
    hipFileInvalidValue = 5022,
    hipFileMemoryAlreadyRegistered = 5023,
    hipFileMemoryNotRegistered = 5024,
    hipFilePermissionDenied = 5025,
    hipFileDriverAlreadyOpen = 5026,
    hipFileHandleNotRegistered = 5027,
    hipFileHandleAlreadyRegistered = 5028,
    hipFileDeviceNotFound = 5029,
    hipFileInternalError = 5030,
    hipFileGetNewFDFailed = 5031,
    hipFileDriverSetupError = 5033,
    hipFileIODisabled = 5034,
    hipFileBatchSubmitFailed = 5035,
    hipFileGPUMemoryPinningFailed = 5036,
    hipFileBatchFull = 5037,
    hipFileAsyncNotSupported = 5038,
    hipFileIOMaxError = 5039,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipFileOpcode {
    hipFileBatchRead = 0,
    hipFileBatchWrite = 1,
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipFilePerGpuStats {
    pub uuid: [::std::os::raw::c_char; 16usize],
    pub read_bytes: u64,
    pub read_bw_bytes_per_sec: u64,
    pub read_utilization: u64,
    pub read_duration_us: u64,
    pub n_total_reads: u64,
    pub n_p2p_reads: u64,
    pub n_nvfs_reads: u64,
    pub n_posix_reads: u64,
    pub n_unaligned_reads: u64,
    pub n_dr_reads: u64,
    pub n_sparse_regions: u64,
    pub n_inline_regions: u64,
    pub n_reads_err: u64,
    pub write_bytes: u64,
    pub write_bw_bytes_per_sec: u64,
    pub write_utilization: u64,
    pub write_duration_us: u64,
    pub n_total_writes: u64,
    pub n_p2p_writes: u64,
    pub n_nvfs_writes: u64,
    pub n_posix_writes: u64,
    pub n_unaligned_writes: u64,
    pub n_dr_writes: u64,
    pub n_writes_err: u64,
    pub n_mmap: u64,
    pub n_mmap_ok: u64,
    pub n_mmap_err: u64,
    pub n_mmap_free: u64,
    pub reg_bytes: u64,
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
pub type hipFilePerGpuStats_t = hipFilePerGpuStats;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipFileRDMAInfo {
    pub version: ::std::os::raw::c_int,
    pub desc_len: ::std::os::raw::c_int,
    pub desc_str: *const ::std::os::raw::c_char,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub type hipFileRDMAInfo_t = hipFileRDMAInfo;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipFileSizeTConfigParameter_t {
    hipFileParamProfileStats = 0,
    hipFileParamExecutionMaxIOQueueDepth = 1,
    hipFileParamExecutionMaxIOThreads = 2,
    hipFileParamExecutionMinIOThresholdSizeKB = 3,
    hipFileParamExecutionMaxRequestParallelism = 4,
    hipFileParamPropertiesMaxDirectIOSizeKB = 5,
    hipFileParamPropertiesMaxDeviceCacheSizeKB = 6,
    hipFileParamPropertiesPerBufferCacheSizeKB = 7,
    hipFileParamPropertiesMaxDevicePinnedMemSizeKB = 8,
    hipFileParamPropertiesIOBatchsize = 9,
    hipFileParamPollthresholdSizeKB = 10,
    hipFileParamPropertiesBatchIOTimeoutMs = 11,
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipFileStatsLevel1 {
    pub read_ops: hipFileOpCounter_t,
    pub write_ops: hipFileOpCounter_t,
    pub hdl_register_ops: hipFileOpCounter_t,
    pub hdl_deregister_ops: hipFileOpCounter_t,
    pub buf_register_ops: hipFileOpCounter_t,
    pub buf_deregister_ops: hipFileOpCounter_t,
    pub read_bytes: u64,
    pub write_bytes: u64,
    pub read_bw_bytes_per_sec: u64,
    pub write_bw_bytes_per_sec: u64,
    pub read_lat_avg_us: u64,
    pub write_lat_avg_us: u64,
    pub read_ops_per_sec: u64,
    pub write_ops_per_sec: u64,
    pub read_lat_sum_us: u64,
    pub write_lat_sum_us: u64,
    pub batch_submit_ops: hipFileOpCounter_t,
    pub batch_complete_ops: hipFileOpCounter_t,
    pub batch_setup_ops: hipFileOpCounter_t,
    pub batch_cancel_ops: hipFileOpCounter_t,
    pub batch_destroy_ops: hipFileOpCounter_t,
    pub batch_enqueued_ops: hipFileOpCounter_t,
    pub batch_posix_enqueued_ops: hipFileOpCounter_t,
    pub batch_processed_ops: hipFileOpCounter_t,
    pub batch_posix_processed_ops: hipFileOpCounter_t,
    pub batch_nvfs_submit_ops: hipFileOpCounter_t,
    pub batch_p2p_submit_ops: hipFileOpCounter_t,
    pub batch_aio_submit_ops: hipFileOpCounter_t,
    pub batch_iouring_submit_ops: hipFileOpCounter_t,
    pub batch_mixed_io_submit_ops: hipFileOpCounter_t,
    pub batch_total_submit_ops: hipFileOpCounter_t,
    pub batch_read_bytes: u64,
    pub batch_write_bytes: u64,
    pub batch_read_bw_bytes: u64,
    pub batch_write_bw_bytes: u64,
    pub batch_submit_lat_avg_us: u64,
    pub batch_completion_lat_avg_us: u64,
    pub batch_submit_ops_per_sec: u64,
    pub batch_complete_ops_per_sec: u64,
    pub batch_submit_lat_sum_us: u64,
    pub batch_completion_lat_sum_us: u64,
    pub last_batch_read_bytes: u64,
    pub last_batch_write_bytes: u64,
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
pub type hipFileStatsLevel1_t = hipFileStatsLevel1;
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipFileStatsLevel2 {
    pub basic: hipFileStatsLevel1_t,
    pub read_size_kb_hist: [u64; 32usize],
    pub write_size_kb_hist: [u64; 32usize],
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
pub type hipFileStatsLevel2_t = hipFileStatsLevel2;
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct hipFileStatsLevel3 {
    pub detailed: hipFileStatsLevel2_t,
    pub num_gpus: u32,
    pub per_gpu_stats: [hipFilePerGpuStats_t; 16usize],
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
pub type hipFileStatsLevel3_t = hipFileStatsLevel3;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipFileStatus {
    hipFileWaiting = 1,
    hipFilePending = 2,
    hipFileInvalid = 4,
    hipFileCanceled = 8,
    hipFileComplete = 16,
    hipFileTimeout = 32,
    hipFileFailed = 64,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hipFileStringConfigParameter_t {
    hipFileParamLoggingLevel = 0,
    hipFileParamEnvLogfilePath = 1,
    hipFileParamLogDir = 2,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub type hoff_t = off_t;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub type off_t = __off_t;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub type sa_family_t = ::std::os::raw::c_ushort;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct sockaddr {
    pub sa_family: sa_family_t,
    pub sa_data: [::std::os::raw::c_char; 14usize],
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub use self::hipFileBatchMode as hipFileBatchMode_t;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub use self::hipFileDriverControlFlags as hipFileDriverControlFlags_t;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub use self::hipFileDriverStatusFlags as hipFileDriverStatusFlags_t;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub use self::hipFileFeatureFlags as hipFileFeatureFlags_t;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub use self::hipFileFileHandleType as hipFileFileHandleType_t;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub use self::hipFileOpError as hipFileOpError_t;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub use self::hipFileOpcode as hipFileOpcode_t;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub use self::hipFileStatus as hipFileStatus_t;
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileBatchIOCancel(batch_idp: hipFileBatchHandle_t) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hipFileBatchHandle_t) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileBatchIOCancel") });
        unsafe { _f(batch_idp) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileBatchIOCancel(batch_idp: hipFileBatchHandle_t) -> hipFileError_t;
        }
        unsafe { hipFileBatchIOCancel(batch_idp) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileBatchIODestroy(batch_idp: hipFileBatchHandle_t) {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hipFileBatchHandle_t);
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileBatchIODestroy") });
        unsafe { _f(batch_idp) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileBatchIODestroy(batch_idp: hipFileBatchHandle_t);
        }
        unsafe { hipFileBatchIODestroy(batch_idp) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileBatchIOGetStatus(
    batch_idp: hipFileBatchHandle_t,
    min_nr: ::std::os::raw::c_uint,
    nr: *mut ::std::os::raw::c_uint,
    iocbp: *mut hipFileIOEvents_t,
    timeout: *mut timespec,
) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipFileBatchHandle_t,
            ::std::os::raw::c_uint,
            *mut ::std::os::raw::c_uint,
            *mut hipFileIOEvents_t,
            *mut timespec,
        ) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileBatchIOGetStatus") });
        unsafe { _f(batch_idp, min_nr, nr, iocbp, timeout) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileBatchIOGetStatus(
                batch_idp: hipFileBatchHandle_t,
                min_nr: ::std::os::raw::c_uint,
                nr: *mut ::std::os::raw::c_uint,
                iocbp: *mut hipFileIOEvents_t,
                timeout: *mut timespec,
            ) -> hipFileError_t;
        }
        unsafe { hipFileBatchIOGetStatus(batch_idp, min_nr, nr, iocbp, timeout) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileBatchIOSetUp(
    batch_idp: *mut hipFileBatchHandle_t,
    max_nr: ::std::os::raw::c_uint,
) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *mut hipFileBatchHandle_t,
            ::std::os::raw::c_uint,
        ) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileBatchIOSetUp") });
        unsafe { _f(batch_idp, max_nr) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileBatchIOSetUp(
                batch_idp: *mut hipFileBatchHandle_t,
                max_nr: ::std::os::raw::c_uint,
            ) -> hipFileError_t;
        }
        unsafe { hipFileBatchIOSetUp(batch_idp, max_nr) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileBatchIOSubmit(
    batch_idp: hipFileBatchHandle_t,
    nr: ::std::os::raw::c_uint,
    iocbp: *mut hipFileIOParams_t,
    flags: ::std::os::raw::c_uint,
) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipFileBatchHandle_t,
            ::std::os::raw::c_uint,
            *mut hipFileIOParams_t,
            ::std::os::raw::c_uint,
        ) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileBatchIOSubmit") });
        unsafe { _f(batch_idp, nr, iocbp, flags) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileBatchIOSubmit(
                batch_idp: hipFileBatchHandle_t,
                nr: ::std::os::raw::c_uint,
                iocbp: *mut hipFileIOParams_t,
                flags: ::std::os::raw::c_uint,
            ) -> hipFileError_t;
        }
        unsafe { hipFileBatchIOSubmit(batch_idp, nr, iocbp, flags) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileBufDeregister(buffer_base: *const ::std::os::raw::c_void) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*const ::std::os::raw::c_void) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileBufDeregister") });
        unsafe { _f(buffer_base) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileBufDeregister(buffer_base: *const ::std::os::raw::c_void) -> hipFileError_t;
        }
        unsafe { hipFileBufDeregister(buffer_base) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileBufRegister(
    buffer_base: *const ::std::os::raw::c_void,
    length: usize,
    flags: ::std::os::raw::c_int,
) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *const ::std::os::raw::c_void,
            usize,
            ::std::os::raw::c_int,
        ) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileBufRegister") });
        unsafe { _f(buffer_base, length, flags) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileBufRegister(
                buffer_base: *const ::std::os::raw::c_void,
                length: usize,
                flags: ::std::os::raw::c_int,
            ) -> hipFileError_t;
        }
        unsafe { hipFileBufRegister(buffer_base, length, flags) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileDriverClose() -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn() -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileDriverClose") });
        unsafe { _f() }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileDriverClose() -> hipFileError_t;
        }
        unsafe { hipFileDriverClose() }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileDriverGetProperties(props: *mut hipFileDriverProps_t) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut hipFileDriverProps_t) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileDriverGetProperties") });
        unsafe { _f(props) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileDriverGetProperties(props: *mut hipFileDriverProps_t) -> hipFileError_t;
        }
        unsafe { hipFileDriverGetProperties(props) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileDriverOpen() -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn() -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileDriverOpen") });
        unsafe { _f() }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileDriverOpen() -> hipFileError_t;
        }
        unsafe { hipFileDriverOpen() }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileDriverSetMaxCacheSize(max_cache_size: usize) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(usize) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileDriverSetMaxCacheSize") });
        unsafe { _f(max_cache_size) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileDriverSetMaxCacheSize(max_cache_size: usize) -> hipFileError_t;
        }
        unsafe { hipFileDriverSetMaxCacheSize(max_cache_size) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileDriverSetMaxDirectIOSize(max_direct_io_size: usize) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(usize) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileDriverSetMaxDirectIOSize") });
        unsafe { _f(max_direct_io_size) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileDriverSetMaxDirectIOSize(max_direct_io_size: usize) -> hipFileError_t;
        }
        unsafe { hipFileDriverSetMaxDirectIOSize(max_direct_io_size) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileDriverSetMaxPinnedMemSize(max_pinned_size: usize) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(usize) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileDriverSetMaxPinnedMemSize") });
        unsafe { _f(max_pinned_size) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileDriverSetMaxPinnedMemSize(max_pinned_size: usize) -> hipFileError_t;
        }
        unsafe { hipFileDriverSetMaxPinnedMemSize(max_pinned_size) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileDriverSetPollMode(poll: bool, poll_threshold_size: usize) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(bool, usize) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileDriverSetPollMode") });
        unsafe { _f(poll, poll_threshold_size) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileDriverSetPollMode(poll: bool, poll_threshold_size: usize) -> hipFileError_t;
        }
        unsafe { hipFileDriverSetPollMode(poll, poll_threshold_size) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileGetOpErrorString(status: hipFileOpError_t) -> *const ::std::os::raw::c_char {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hipFileOpError_t) -> *const ::std::os::raw::c_char;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileGetOpErrorString") });
        unsafe { _f(status) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileGetOpErrorString(status: hipFileOpError_t) -> *const ::std::os::raw::c_char;
        }
        unsafe { hipFileGetOpErrorString(status) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileGetParameterBool(
    param: hipFileBoolConfigParameter_t,
    value: *mut bool,
) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hipFileBoolConfigParameter_t, *mut bool) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileGetParameterBool") });
        unsafe { _f(param, value) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileGetParameterBool(
                param: hipFileBoolConfigParameter_t,
                value: *mut bool,
            ) -> hipFileError_t;
        }
        unsafe { hipFileGetParameterBool(param, value) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileGetParameterSizeT(
    param: hipFileSizeTConfigParameter_t,
    value: *mut usize,
) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hipFileSizeTConfigParameter_t, *mut usize) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileGetParameterSizeT") });
        unsafe { _f(param, value) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileGetParameterSizeT(
                param: hipFileSizeTConfigParameter_t,
                value: *mut usize,
            ) -> hipFileError_t;
        }
        unsafe { hipFileGetParameterSizeT(param, value) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileGetParameterString(
    param: hipFileStringConfigParameter_t,
    desc_str: *mut ::std::os::raw::c_char,
    len: ::std::os::raw::c_int,
) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipFileStringConfigParameter_t,
            *mut ::std::os::raw::c_char,
            ::std::os::raw::c_int,
        ) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileGetParameterString") });
        unsafe { _f(param, desc_str, len) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileGetParameterString(
                param: hipFileStringConfigParameter_t,
                desc_str: *mut ::std::os::raw::c_char,
                len: ::std::os::raw::c_int,
            ) -> hipFileError_t;
        }
        unsafe { hipFileGetParameterString(param, desc_str, len) }
    }
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
pub unsafe fn hipFileGetStatsL1(stats: *mut hipFileStatsLevel1_t) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut hipFileStatsLevel1_t) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileGetStatsL1") });
        unsafe { _f(stats) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileGetStatsL1(stats: *mut hipFileStatsLevel1_t) -> hipFileError_t;
        }
        unsafe { hipFileGetStatsL1(stats) }
    }
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
pub unsafe fn hipFileGetStatsL2(stats: *mut hipFileStatsLevel2_t) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut hipFileStatsLevel2_t) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileGetStatsL2") });
        unsafe { _f(stats) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileGetStatsL2(stats: *mut hipFileStatsLevel2_t) -> hipFileError_t;
        }
        unsafe { hipFileGetStatsL2(stats) }
    }
}
#[cfg(any(feature = "rocm-10010", feature = "rocm-10020"))]
pub unsafe fn hipFileGetStatsL3(stats: *mut hipFileStatsLevel3_t) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut hipFileStatsLevel3_t) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileGetStatsL3") });
        unsafe { _f(stats) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileGetStatsL3(stats: *mut hipFileStatsLevel3_t) -> hipFileError_t;
        }
        unsafe { hipFileGetStatsL3(stats) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileGetVersion(
    major: *mut ::std::os::raw::c_uint,
    minor: *mut ::std::os::raw::c_uint,
    patch: *mut ::std::os::raw::c_uint,
) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            *mut ::std::os::raw::c_uint,
            *mut ::std::os::raw::c_uint,
            *mut ::std::os::raw::c_uint,
        ) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileGetVersion") });
        unsafe { _f(major, minor, patch) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileGetVersion(
                major: *mut ::std::os::raw::c_uint,
                minor: *mut ::std::os::raw::c_uint,
                patch: *mut ::std::os::raw::c_uint,
            ) -> hipFileError_t;
        }
        unsafe { hipFileGetVersion(major, minor, patch) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileHandleDeregister(fh: hipFileHandle_t) {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hipFileHandle_t);
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileHandleDeregister") });
        unsafe { _f(fh) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileHandleDeregister(fh: hipFileHandle_t);
        }
        unsafe { hipFileHandleDeregister(fh) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileHandleRegister(
    fh: *mut hipFileHandle_t,
    descr: *mut hipFileDescr_t,
) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*mut hipFileHandle_t, *mut hipFileDescr_t) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileHandleRegister") });
        unsafe { _f(fh, descr) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileHandleRegister(
                fh: *mut hipFileHandle_t,
                descr: *mut hipFileDescr_t,
            ) -> hipFileError_t;
        }
        unsafe { hipFileHandleRegister(fh, descr) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileRead(
    fh: hipFileHandle_t,
    buffer_base: *mut ::std::os::raw::c_void,
    size: usize,
    file_offset: hoff_t,
    buffer_offset: hoff_t,
) -> isize {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipFileHandle_t,
            *mut ::std::os::raw::c_void,
            usize,
            hoff_t,
            hoff_t,
        ) -> isize;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileRead") });
        unsafe { _f(fh, buffer_base, size, file_offset, buffer_offset) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileRead(
                fh: hipFileHandle_t,
                buffer_base: *mut ::std::os::raw::c_void,
                size: usize,
                file_offset: hoff_t,
                buffer_offset: hoff_t,
            ) -> isize;
        }
        unsafe { hipFileRead(fh, buffer_base, size, file_offset, buffer_offset) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileReadAsync(
    fh: hipFileHandle_t,
    buffer_base: *mut ::std::os::raw::c_void,
    size_p: *mut usize,
    file_offset_p: *mut hoff_t,
    buffer_offset_p: *mut hoff_t,
    bytes_read_p: *mut isize,
    stream: hipStream_t,
) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipFileHandle_t,
            *mut ::std::os::raw::c_void,
            *mut usize,
            *mut hoff_t,
            *mut hoff_t,
            *mut isize,
            hipStream_t,
        ) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileReadAsync") });
        unsafe {
            _f(
                fh,
                buffer_base,
                size_p,
                file_offset_p,
                buffer_offset_p,
                bytes_read_p,
                stream,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileReadAsync(
                fh: hipFileHandle_t,
                buffer_base: *mut ::std::os::raw::c_void,
                size_p: *mut usize,
                file_offset_p: *mut hoff_t,
                buffer_offset_p: *mut hoff_t,
                bytes_read_p: *mut isize,
                stream: hipStream_t,
            ) -> hipFileError_t;
        }
        unsafe {
            hipFileReadAsync(
                fh,
                buffer_base,
                size_p,
                file_offset_p,
                buffer_offset_p,
                bytes_read_p,
                stream,
            )
        }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileSetParameterBool(
    param: hipFileBoolConfigParameter_t,
    value: bool,
) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hipFileBoolConfigParameter_t, bool) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileSetParameterBool") });
        unsafe { _f(param, value) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileSetParameterBool(
                param: hipFileBoolConfigParameter_t,
                value: bool,
            ) -> hipFileError_t;
        }
        unsafe { hipFileSetParameterBool(param, value) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileSetParameterSizeT(
    param: hipFileSizeTConfigParameter_t,
    value: usize,
) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hipFileSizeTConfigParameter_t, usize) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileSetParameterSizeT") });
        unsafe { _f(param, value) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileSetParameterSizeT(
                param: hipFileSizeTConfigParameter_t,
                value: usize,
            ) -> hipFileError_t;
        }
        unsafe { hipFileSetParameterSizeT(param, value) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileSetParameterString(
    param: hipFileStringConfigParameter_t,
    desc_str: *const ::std::os::raw::c_char,
) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipFileStringConfigParameter_t,
            *const ::std::os::raw::c_char,
        ) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileSetParameterString") });
        unsafe { _f(param, desc_str) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileSetParameterString(
                param: hipFileStringConfigParameter_t,
                desc_str: *const ::std::os::raw::c_char,
            ) -> hipFileError_t;
        }
        unsafe { hipFileSetParameterString(param, desc_str) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileStreamDeregister(stream: hipStream_t) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hipStream_t) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileStreamDeregister") });
        unsafe { _f(stream) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileStreamDeregister(stream: hipStream_t) -> hipFileError_t;
        }
        unsafe { hipFileStreamDeregister(stream) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileStreamRegister(
    stream: hipStream_t,
    flags: ::std::os::raw::c_uint,
) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(hipStream_t, ::std::os::raw::c_uint) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileStreamRegister") });
        unsafe { _f(stream, flags) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileStreamRegister(
                stream: hipStream_t,
                flags: ::std::os::raw::c_uint,
            ) -> hipFileError_t;
        }
        unsafe { hipFileStreamRegister(stream, flags) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileUseCount() -> i64 {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn() -> i64;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileUseCount") });
        unsafe { _f() }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileUseCount() -> i64;
        }
        unsafe { hipFileUseCount() }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileWrite(
    fh: hipFileHandle_t,
    buffer_base: *const ::std::os::raw::c_void,
    size: usize,
    file_offset: hoff_t,
    buffer_offset: hoff_t,
) -> isize {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipFileHandle_t,
            *const ::std::os::raw::c_void,
            usize,
            hoff_t,
            hoff_t,
        ) -> isize;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileWrite") });
        unsafe { _f(fh, buffer_base, size, file_offset, buffer_offset) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileWrite(
                fh: hipFileHandle_t,
                buffer_base: *const ::std::os::raw::c_void,
                size: usize,
                file_offset: hoff_t,
                buffer_offset: hoff_t,
            ) -> isize;
        }
        unsafe { hipFileWrite(fh, buffer_base, size, file_offset, buffer_offset) }
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn hipFileWriteAsync(
    fh: hipFileHandle_t,
    buffer_base: *mut ::std::os::raw::c_void,
    size_p: *mut usize,
    file_offset_p: *mut hoff_t,
    buffer_offset_p: *mut hoff_t,
    bytes_written_p: *mut isize,
    stream: hipStream_t,
) -> hipFileError_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(
            hipFileHandle_t,
            *mut ::std::os::raw::c_void,
            *mut usize,
            *mut hoff_t,
            *mut hoff_t,
            *mut isize,
            hipStream_t,
        ) -> hipFileError_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("hipFileWriteAsync") });
        unsafe {
            _f(
                fh,
                buffer_base,
                size_p,
                file_offset_p,
                buffer_offset_p,
                bytes_written_p,
                stream,
            )
        }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn hipFileWriteAsync(
                fh: hipFileHandle_t,
                buffer_base: *mut ::std::os::raw::c_void,
                size_p: *mut usize,
                file_offset_p: *mut hoff_t,
                buffer_offset_p: *mut hoff_t,
                bytes_written_p: *mut isize,
                stream: hipStream_t,
            ) -> hipFileError_t;
        }
        unsafe {
            hipFileWriteAsync(
                fh,
                buffer_base,
                size_p,
                file_offset_p,
                buffer_offset_p,
                bytes_written_p,
                stream,
            )
        }
    }
}
#[cfg(feature = "dynamic-loading")]
pub unsafe fn is_lib_present() -> bool {
    let choices = crate::get_lib_name_candidates("hipfile", &["libhipfile.so.0", "libhipfile.so"]);
    choices
        .iter()
        .any(|choice| ::libloading::Library::new(choice).is_ok())
}
#[cfg(feature = "dynamic-loading")]
pub unsafe fn lib() -> &'static ::libloading::Library {
    static LIB: OnceLock<::libloading::Library> = OnceLock::new();
    LIB.get_or_init(|| {
        let choices =
            crate::get_lib_name_candidates("hipfile", &["libhipfile.so.0", "libhipfile.so"]);
        for choice in choices.iter() {
            if let Ok(lib) = ::libloading::Library::new(choice) {
                return lib;
            }
        }
        crate::panic_no_lib_found("hipfile", &choices);
    })
}
