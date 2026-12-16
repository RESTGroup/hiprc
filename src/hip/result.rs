//! Thin `Result` wrappers over [`crate::hip::sys`].
//!
//! Functions that accept raw handles are `unsafe`: the caller must pass a
//! handle obtained from the same runtime and not yet destroyed.
#![allow(clippy::missing_safety_doc)]

use crate::hip::sys;
use std::ffi::{CStr, CString, c_char};

/// Result type for HIP API calls.
pub type HipResult<T> = Result<T, HipError>;

/// Device properties type for the active toolkit.
///
/// ROCm exposes the 6.0-stable `hipDeviceProp_tR0600`; DTK exposes the larger
/// 1480-byte `hipDeviceProp_t_v2`.
#[cfg(hiprc_family = "rocm")]
pub type DeviceProperties = sys::hipDeviceProp_tR0600;
#[cfg(hiprc_family = "dtk")]
pub type DeviceProperties = sys::hipDeviceProp_t_v2;

/// A HIP runtime error code.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct HipError(pub sys::hipError_t);

impl HipError {
    /// Converts a raw status code into a result, treating success as `Ok(())`.
    pub fn result(self) -> HipResult<()> {
        if self.0 == sys::hipError_t::hipSuccess {
            Ok(())
        } else {
            Err(self)
        }
    }

    /// The raw status code.
    pub fn code(&self) -> sys::hipError_t {
        self.0
    }

    /// The HIP error name, e.g. `hipErrorInvalidValue`.
    pub fn name(&self) -> String {
        let raw = unsafe { sys::hipGetErrorName(self.0) };
        if raw.is_null() {
            return format!("{:?}", self.0);
        }
        let text = unsafe { CStr::from_ptr(raw) }
            .to_string_lossy()
            .into_owned();
        if text.is_empty() {
            format!("{:?}", self.0)
        } else {
            text
        }
    }

    /// The HIP error description, e.g. `invalid argument`.
    pub fn description(&self) -> String {
        let raw = unsafe { sys::hipGetErrorString(self.0) };
        if raw.is_null() {
            return String::new();
        }
        unsafe { CStr::from_ptr(raw) }
            .to_string_lossy()
            .into_owned()
    }
}

impl std::fmt::Debug for HipError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "HipError({:?}: {})", self.code(), self.name())
    }
}

impl std::fmt::Display for HipError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({})", self.name(), self.description())
    }
}

impl std::error::Error for HipError {}

impl sys::hipError_t {
    /// Converts this status code into a result, treating `hipSuccess` as `Ok(())`.
    pub fn result(self) -> HipResult<()> {
        HipError(self).result()
    }
}

/// Converts a raw status code into a [`HipResult`].
#[deprecated(note = "use the inherent `.result()` method on `hipError_t` or `HipError`")]
pub trait HipErrorCheck {
    fn result(self) -> HipResult<()>;
}

#[allow(deprecated)]
impl HipErrorCheck for sys::hipError_t {
    fn result(self) -> HipResult<()> {
        HipError(self).result()
    }
}

#[allow(deprecated)]
impl HipErrorCheck for HipError {
    fn result(self) -> HipResult<()> {
        HipError::result(self)
    }
}

/// Initializes the HIP runtime.
pub fn init() -> HipResult<()> {
    unsafe { sys::hipInit(0).result() }
}

/// The HIP runtime version, encoded as `major*10000000 + minor*100000 + patch`.
pub fn runtime_version() -> HipResult<i32> {
    let mut version = 0;
    unsafe { sys::hipRuntimeGetVersion(&mut version) }.result()?;
    Ok(version)
}

/// The HIP driver version, encoded like [`runtime_version`].
pub fn driver_version() -> HipResult<i32> {
    let mut version = 0;
    unsafe { sys::hipDriverGetVersion(&mut version) }.result()?;
    Ok(version)
}

/// Returns and clears the last error, even when it belongs to a previous call.
pub fn get_last_error() -> HipResult<()> {
    unsafe { sys::hipGetLastError().result() }
}

/// Returns the last error without clearing it.
pub fn peek_at_last_error() -> HipResult<()> {
    unsafe { sys::hipPeekAtLastError().result() }
}

/// Device management.
pub mod device {
    use super::*;

    pub fn get_count() -> HipResult<i32> {
        let mut count = 0;
        unsafe { sys::hipGetDeviceCount(&mut count) }.result()?;
        Ok(count)
    }

    pub fn get() -> HipResult<i32> {
        let mut device = 0;
        unsafe { sys::hipGetDevice(&mut device) }.result()?;
        Ok(device)
    }

    pub fn set(device: i32) -> HipResult<()> {
        unsafe { sys::hipSetDevice(device).result() }
    }

    /// Returns whether contexts on `device` can directly access allocations on `peer_device`.
    pub fn can_access_peer(device: i32, peer_device: i32) -> HipResult<bool> {
        let mut can_access = 0;
        unsafe { sys::hipDeviceCanAccessPeer(&mut can_access, device, peer_device) }.result()?;
        Ok(can_access != 0)
    }

    /// Enables direct access from the current device to `peer_device`.
    ///
    /// Select the destination device with [`set`] first. An already-enabled
    /// access is reported as `hipErrorPeerAccessAlreadyEnabled`.
    pub fn enable_peer_access(peer_device: i32, flags: u32) -> HipResult<()> {
        unsafe { sys::hipDeviceEnablePeerAccess(peer_device, flags).result() }
    }

    /// Disables direct access from the current device to `peer_device`.
    pub fn disable_peer_access(peer_device: i32) -> HipResult<()> {
        unsafe { sys::hipDeviceDisablePeerAccess(peer_device).result() }
    }

    pub fn synchronize() -> HipResult<()> {
        unsafe { sys::hipDeviceSynchronize().result() }
    }

    pub fn reset() -> HipResult<()> {
        unsafe { sys::hipDeviceReset().result() }
    }

    pub fn get_name(device: i32) -> HipResult<String> {
        let mut buf = [0 as c_char; 256];
        unsafe { sys::hipDeviceGetName(buf.as_mut_ptr(), buf.len() as i32, device) }.result()?;
        let text = unsafe { CStr::from_ptr(buf.as_ptr()) };
        Ok(text.to_string_lossy().into_owned())
    }

    pub fn get_attribute(device: i32, attr: sys::hipDeviceAttribute_t) -> HipResult<i32> {
        let mut value = 0;
        unsafe { sys::hipDeviceGetAttribute(&mut value, attr, device) }.result()?;
        Ok(value)
    }

    pub fn get_uuid(device: i32) -> HipResult<sys::hipUUID_t> {
        let mut uuid = unsafe { std::mem::zeroed() };
        unsafe { sys::hipDeviceGetUuid(&mut uuid, device) }.result()?;
        Ok(uuid)
    }

    pub fn get_total_mem(device: i32) -> HipResult<usize> {
        let mut bytes = 0;
        unsafe { sys::hipDeviceTotalMem(&mut bytes, device) }.result()?;
        Ok(bytes)
    }

    pub fn get_limit(limit: sys::hipLimit_t) -> HipResult<usize> {
        let mut value = 0;
        unsafe { sys::hipDeviceGetLimit(&mut value, limit) }.result()?;
        Ok(value)
    }

    pub fn set_limit(limit: sys::hipLimit_t, value: usize) -> HipResult<()> {
        unsafe { sys::hipDeviceSetLimit(limit, value).result() }
    }

    pub fn get_cache_config() -> HipResult<sys::hipFuncCache_t> {
        let mut config = sys::hipFuncCache_t::hipFuncCachePreferNone;
        unsafe { sys::hipDeviceGetCacheConfig(&mut config) }.result()?;
        Ok(config)
    }

    pub fn set_cache_config(config: sys::hipFuncCache_t) -> HipResult<()> {
        unsafe { sys::hipDeviceSetCacheConfig(config).result() }
    }

    pub fn set_flags(flags: u32) -> HipResult<()> {
        unsafe { sys::hipSetDeviceFlags(flags).result() }
    }

    pub fn get_properties(device: i32) -> HipResult<DeviceProperties> {
        let mut props = unsafe { std::mem::zeroed() };
        #[cfg(hiprc_family = "rocm")]
        unsafe { sys::hipGetDevicePropertiesR0600(&mut props, device) }.result()?;
        #[cfg(hiprc_family = "dtk")]
        unsafe { sys::hipGetDeviceProperties_v2(&mut props, device) }.result()?;
        Ok(props)
    }
}

/// Memory information.
pub fn mem_get_info() -> HipResult<(usize, usize)> {
    let mut free = 0;
    let mut total = 0;
    unsafe { sys::hipMemGetInfo(&mut free, &mut total) }.result()?;
    Ok((free, total))
}

/// Stream management.
pub mod stream {
    use super::*;

    /// Returns the default (null) HIP stream handle.
    pub fn null() -> sys::hipStream_t {
        std::ptr::null_mut()
    }

    pub fn create() -> HipResult<sys::hipStream_t> {
        create_with_flags(0)
    }

    pub fn create_with_flags(flags: u32) -> HipResult<sys::hipStream_t> {
        let mut stream = std::ptr::null_mut();
        unsafe { sys::hipStreamCreateWithFlags(&mut stream, flags) }.result()?;
        Ok(stream)
    }

    pub fn create_with_priority(flags: u32, priority: i32) -> HipResult<sys::hipStream_t> {
        let mut stream = std::ptr::null_mut();
        unsafe { sys::hipStreamCreateWithPriority(&mut stream, flags, priority) }.result()?;
        Ok(stream)
    }

    pub unsafe fn destroy(stream: sys::hipStream_t) -> HipResult<()> {
        unsafe { sys::hipStreamDestroy(stream).result() }
    }

    pub unsafe fn synchronize(stream: sys::hipStream_t) -> HipResult<()> {
        unsafe { sys::hipStreamSynchronize(stream).result() }
    }

    pub unsafe fn query(stream: sys::hipStream_t) -> HipResult<()> {
        unsafe { sys::hipStreamQuery(stream).result() }
    }

    pub unsafe fn wait_event(
        stream: sys::hipStream_t,
        event: sys::hipEvent_t,
        flags: u32,
    ) -> HipResult<()> {
        unsafe { sys::hipStreamWaitEvent(stream, event, flags).result() }
    }

    pub unsafe fn get_priority(stream: sys::hipStream_t) -> HipResult<i32> {
        let mut priority = 0;
        unsafe { sys::hipStreamGetPriority(stream, &mut priority) }.result()?;
        Ok(priority)
    }

    pub unsafe fn get_flags(stream: sys::hipStream_t) -> HipResult<u32> {
        let mut flags = 0;
        unsafe { sys::hipStreamGetFlags(stream, &mut flags) }.result()?;
        Ok(flags)
    }

    pub fn priority_range() -> HipResult<(i32, i32)> {
        let (mut least, mut greatest) = (0, 0);
        unsafe { sys::hipDeviceGetStreamPriorityRange(&mut least, &mut greatest) }.result()?;
        Ok((least, greatest))
    }
}

/// Event management.
pub mod event {
    use super::*;

    pub fn create() -> HipResult<sys::hipEvent_t> {
        create_with_flags(0)
    }

    pub fn create_with_flags(flags: u32) -> HipResult<sys::hipEvent_t> {
        let mut event = std::ptr::null_mut();
        unsafe { sys::hipEventCreateWithFlags(&mut event, flags) }.result()?;
        Ok(event)
    }

    pub unsafe fn destroy(event: sys::hipEvent_t) -> HipResult<()> {
        unsafe { sys::hipEventDestroy(event).result() }
    }

    pub unsafe fn record(event: sys::hipEvent_t, stream: sys::hipStream_t) -> HipResult<()> {
        unsafe { sys::hipEventRecord(event, stream).result() }
    }

    pub unsafe fn synchronize(event: sys::hipEvent_t) -> HipResult<()> {
        unsafe { sys::hipEventSynchronize(event).result() }
    }

    pub unsafe fn query(event: sys::hipEvent_t) -> HipResult<()> {
        unsafe { sys::hipEventQuery(event).result() }
    }

    pub unsafe fn elapsed_time(start: sys::hipEvent_t, stop: sys::hipEvent_t) -> HipResult<f32> {
        let mut millis = 0.0;
        unsafe { sys::hipEventElapsedTime(&mut millis, start, stop) }.result()?;
        Ok(millis)
    }
}

/// Allocates device memory.
pub unsafe fn malloc(size: usize) -> HipResult<*mut std::ffi::c_void> {
    let mut ptr = std::ptr::null_mut();
    unsafe { sys::hipMalloc(&mut ptr, size) }.result()?;
    Ok(ptr)
}

/// Asynchronously allocates device memory from the stream's memory pool.
pub unsafe fn malloc_async(
    stream: sys::hipStream_t,
    size: usize,
) -> HipResult<*mut std::ffi::c_void> {
    let mut ptr = std::ptr::null_mut();
    unsafe { sys::hipMallocAsync(&mut ptr, size, stream) }.result()?;
    Ok(ptr)
}

/// Frees device memory.
pub unsafe fn free(ptr: *mut std::ffi::c_void) -> HipResult<()> {
    unsafe { sys::hipFree(ptr).result() }
}

/// Asynchronously frees device memory on `stream`.
pub unsafe fn free_async(ptr: *mut std::ffi::c_void, stream: sys::hipStream_t) -> HipResult<()> {
    unsafe { sys::hipFreeAsync(ptr, stream).result() }
}

/// Allocates page-locked host memory.
pub unsafe fn malloc_host(size: usize, flags: u32) -> HipResult<*mut std::ffi::c_void> {
    let mut ptr = std::ptr::null_mut();
    unsafe { sys::hipHostMalloc(&mut ptr, size, flags) }.result()?;
    Ok(ptr)
}

/// Frees page-locked host memory.
pub unsafe fn free_host(ptr: *mut std::ffi::c_void) -> HipResult<()> {
    unsafe { sys::hipHostFree(ptr).result() }
}

/// Returns the device pointer corresponding to pinned host memory.
pub unsafe fn host_get_device_pointer(
    host_ptr: *mut std::ffi::c_void,
    flags: u32,
) -> HipResult<*mut std::ffi::c_void> {
    let mut device_ptr = std::ptr::null_mut();
    unsafe { sys::hipHostGetDevicePointer(&mut device_ptr, host_ptr, flags) }.result()?;
    Ok(device_ptr)
}

/// Registers existing host memory as page-locked.
pub unsafe fn host_register(ptr: *mut std::ffi::c_void, size: usize, flags: u32) -> HipResult<()> {
    unsafe { sys::hipHostRegister(ptr, size, flags).result() }
}

/// Unregisters host memory registered with [`host_register`].
pub unsafe fn host_unregister(ptr: *mut std::ffi::c_void) -> HipResult<()> {
    unsafe { sys::hipHostUnregister(ptr).result() }
}

/// Asynchronous host-to-device copy.
pub unsafe fn memcpy_htod_async(
    dst: *mut std::ffi::c_void,
    src: *const std::ffi::c_void,
    size: usize,
    stream: sys::hipStream_t,
) -> HipResult<()> {
    unsafe {
        sys::hipMemcpyAsync(
            dst,
            src,
            size,
            sys::hipMemcpyKind::hipMemcpyHostToDevice,
            stream,
        )
    }
    .result()
}

/// Asynchronous device-to-host copy.
pub unsafe fn memcpy_dtoh_async(
    dst: *mut std::ffi::c_void,
    src: *const std::ffi::c_void,
    size: usize,
    stream: sys::hipStream_t,
) -> HipResult<()> {
    unsafe {
        sys::hipMemcpyAsync(
            dst,
            src,
            size,
            sys::hipMemcpyKind::hipMemcpyDeviceToHost,
            stream,
        )
    }
    .result()
}

/// Asynchronous device-to-device copy.
pub unsafe fn memcpy_dtod_async(
    dst: *mut std::ffi::c_void,
    src: *const std::ffi::c_void,
    size: usize,
    stream: sys::hipStream_t,
) -> HipResult<()> {
    unsafe {
        sys::hipMemcpyAsync(
            dst,
            src,
            size,
            sys::hipMemcpyKind::hipMemcpyDeviceToDevice,
            stream,
        )
    }
    .result()
}

/// Asynchronous peer copy between devices.
///
/// The stream belongs to `dst_device`'s context.
pub unsafe fn memcpy_peer_async(
    dst: *mut std::ffi::c_void,
    dst_device: i32,
    src: *const std::ffi::c_void,
    src_device: i32,
    size: usize,
    stream: sys::hipStream_t,
) -> HipResult<()> {
    unsafe { sys::hipMemcpyPeerAsync(dst, dst_device, src, src_device, size, stream).result() }
}

/// Synchronous memset.
pub unsafe fn memset(dst: *mut std::ffi::c_void, value: i32, size: usize) -> HipResult<()> {
    unsafe { sys::hipMemset(dst, value, size).result() }
}

/// Asynchronous memset.
pub unsafe fn memset_async(
    dst: *mut std::ffi::c_void,
    value: i32,
    size: usize,
    stream: sys::hipStream_t,
) -> HipResult<()> {
    unsafe { sys::hipMemsetAsync(dst, value, size, stream).result() }
}

/// Allocates unified (managed) memory.
pub unsafe fn malloc_managed(size: usize, flags: u32) -> HipResult<*mut std::ffi::c_void> {
    let mut ptr = std::ptr::null_mut();
    unsafe { sys::hipMallocManaged(&mut ptr, size, flags) }.result()?;
    Ok(ptr)
}

/// Attaches a unified-memory range to a stream.
pub unsafe fn stream_attach_mem_async(
    stream: sys::hipStream_t,
    ptr: *mut std::ffi::c_void,
    size: usize,
    flags: u32,
) -> HipResult<()> {
    unsafe { sys::hipStreamAttachMemAsync(stream, ptr, size, flags) }.result()
}

/// Unified-memory helpers.
pub unsafe fn mem_prefetch_async(
    ptr: *const std::ffi::c_void,
    count: usize,
    device: i32,
    stream: sys::hipStream_t,
) -> HipResult<()> {
    unsafe { sys::hipMemPrefetchAsync(ptr, count, device, stream).result() }
}

/// Applies an access advice to a unified-memory range.
pub unsafe fn mem_advise(
    ptr: *const std::ffi::c_void,
    count: usize,
    advice: sys::hipMemoryAdvise,
    device: i32,
) -> HipResult<()> {
    unsafe { sys::hipMemAdvise(ptr, count, advice, device).result() }
}

/// Queries an attribute of a unified-memory range.
pub unsafe fn mem_range_get_attribute<T: Copy>(
    ptr: *const std::ffi::c_void,
    count: usize,
    attribute: sys::hipMemRangeAttribute,
) -> HipResult<T> {
    let mut value = std::mem::MaybeUninit::<T>::uninit();
    unsafe {
        sys::hipMemRangeGetAttribute(
            value.as_mut_ptr().cast(),
            std::mem::size_of::<T>(),
            attribute,
            ptr,
            count,
        )
    }
    .result()?;
    Ok(unsafe { value.assume_init() })
}

/// Inter-process memory handles.
pub mod ipc {
    use super::*;

    pub unsafe fn get_mem_handle(ptr: *mut std::ffi::c_void) -> HipResult<sys::hipIpcMemHandle_t> {
        let mut handle = unsafe { std::mem::zeroed() };
        unsafe { sys::hipIpcGetMemHandle(&mut handle, ptr) }.result()?;
        Ok(handle)
    }

    pub unsafe fn open_mem_handle(
        handle: sys::hipIpcMemHandle_t,
        flags: u32,
    ) -> HipResult<*mut std::ffi::c_void> {
        let mut ptr = std::ptr::null_mut();
        unsafe { sys::hipIpcOpenMemHandle(&mut ptr, handle, flags) }.result()?;
        Ok(ptr)
    }

    pub unsafe fn close_mem_handle(ptr: *mut std::ffi::c_void) -> HipResult<()> {
        unsafe { sys::hipIpcCloseMemHandle(ptr).result() }
    }
}

/// Code-object module management (`hipModule*`).
pub mod module {
    use super::*;

    pub fn load(path: &str) -> HipResult<sys::hipModule_t> {
        let path =
            CString::new(path).map_err(|_| HipError(sys::hipError_t::hipErrorInvalidValue))?;
        let mut module = std::ptr::null_mut();
        unsafe { sys::hipModuleLoad(&mut module, path.as_ptr()) }.result()?;
        Ok(module)
    }

    pub unsafe fn load_data(code: *const std::ffi::c_void) -> HipResult<sys::hipModule_t> {
        let mut module = std::ptr::null_mut();
        unsafe { sys::hipModuleLoadData(&mut module, code) }.result()?;
        Ok(module)
    }

    #[cfg(any(
        feature = "rocm-07020",
        feature = "rocm-07140",
        feature = "rocm-10000",
        feature = "rocm-10010",
        feature = "rocm-10020",
        feature = "dtk-26100"
    ))]
    pub unsafe fn load_fatbin(code: *const std::ffi::c_void) -> HipResult<sys::hipModule_t> {
        let mut module = std::ptr::null_mut();
        unsafe { sys::hipModuleLoadFatBinary(&mut module, code) }.result()?;
        Ok(module)
    }

    pub unsafe fn unload(module: sys::hipModule_t) -> HipResult<()> {
        unsafe { sys::hipModuleUnload(module).result() }
    }

    pub unsafe fn get_function(
        module: sys::hipModule_t,
        name: &str,
    ) -> HipResult<sys::hipFunction_t> {
        let name =
            CString::new(name).map_err(|_| HipError(sys::hipError_t::hipErrorInvalidValue))?;
        let mut function = std::ptr::null_mut();
        unsafe { sys::hipModuleGetFunction(&mut function, module, name.as_ptr()) }.result()?;
        Ok(function)
    }

    pub unsafe fn get_global(
        module: sys::hipModule_t,
        name: &str,
    ) -> HipResult<(sys::hipDeviceptr_t, usize)> {
        let name =
            CString::new(name).map_err(|_| HipError(sys::hipError_t::hipErrorInvalidValue))?;
        let mut ptr = std::ptr::null_mut();
        let mut bytes = 0;
        unsafe { sys::hipModuleGetGlobal(&mut ptr, &mut bytes, module, name.as_ptr()) }.result()?;
        Ok((ptr, bytes))
    }
}

/// Function attributes and cache configuration.
pub mod function {
    use super::*;

    pub unsafe fn get_attribute(
        function: sys::hipFunction_t,
        attribute: sys::hipFunction_attribute,
    ) -> HipResult<i32> {
        let mut value = 0;
        unsafe { sys::hipFuncGetAttribute(&mut value, attribute, function) }.result()?;
        Ok(value)
    }

    pub unsafe fn set_attribute(
        function: sys::hipFunction_t,
        attribute: sys::hipFuncAttribute,
        value: i32,
    ) -> HipResult<()> {
        unsafe { sys::hipFuncSetAttribute(function.cast(), attribute, value).result() }
    }

    pub unsafe fn get_attributes(
        function: sys::hipFunction_t,
    ) -> HipResult<sys::hipFuncAttributes> {
        let mut attributes = unsafe { std::mem::zeroed() };
        unsafe { sys::hipFuncGetAttributes(&mut attributes, function as *const _) }.result()?;
        Ok(attributes)
    }

    pub unsafe fn set_cache_config(
        function: sys::hipFunction_t,
        config: sys::hipFuncCache_t,
    ) -> HipResult<()> {
        unsafe { sys::hipFuncSetCacheConfig(function as *const _, config).result() }
    }

    pub unsafe fn set_shared_mem_config(
        function: sys::hipFunction_t,
        config: sys::hipSharedMemConfig,
    ) -> HipResult<()> {
        unsafe { sys::hipFuncSetSharedMemConfig(function as *const _, config).result() }
    }

    pub unsafe fn occupancy_max_active_blocks_per_multiprocessor(
        function: sys::hipFunction_t,
        block_size: u32,
        dynamic_smem_size: usize,
        flags: Option<u32>,
    ) -> HipResult<u32> {
        let mut blocks = 0;
        match flags {
            Some(flags) => unsafe {
                sys::hipModuleOccupancyMaxActiveBlocksPerMultiprocessorWithFlags(
                    &mut blocks,
                    function,
                    block_size as std::ffi::c_int,
                    dynamic_smem_size,
                    flags,
                )
            },
            None => unsafe {
                sys::hipModuleOccupancyMaxActiveBlocksPerMultiprocessor(
                    &mut blocks,
                    function,
                    block_size as std::ffi::c_int,
                    dynamic_smem_size,
                )
            },
        }
        .result()?;
        Ok(blocks as u32)
    }

    pub unsafe fn occupancy_max_potential_block_size(
        function: sys::hipFunction_t,
        dynamic_smem_size: usize,
        block_size_limit: u32,
    ) -> HipResult<(u32, u32)> {
        let mut min_grid_size = 0;
        let mut block_size = 0;
        unsafe {
            sys::hipModuleOccupancyMaxPotentialBlockSize(
                &mut min_grid_size,
                &mut block_size,
                function,
                dynamic_smem_size,
                block_size_limit as std::ffi::c_int,
            )
        }
        .result()?;
        Ok((min_grid_size as u32, block_size as u32))
    }
}

/// Launches a kernel from a `hipModule*` function handle.
pub unsafe fn launch_kernel(
    function: sys::hipFunction_t,
    grid: (u32, u32, u32),
    block: (u32, u32, u32),
    shared_mem: u32,
    stream: sys::hipStream_t,
    args: &mut [*mut std::ffi::c_void],
) -> HipResult<()> {
    unsafe {
        sys::hipModuleLaunchKernel(
            function,
            grid.0,
            grid.1,
            grid.2,
            block.0,
            block.1,
            block.2,
            shared_mem,
            stream,
            args.as_mut_ptr(),
            std::ptr::null_mut(),
        )
    }
    .result()
}

/// Launches a cooperative kernel from a `hipModule*` function handle.
pub unsafe fn launch_cooperative_kernel(
    function: sys::hipFunction_t,
    grid: (u32, u32, u32),
    block: (u32, u32, u32),
    shared_mem: u32,
    stream: sys::hipStream_t,
    args: &mut [*mut std::ffi::c_void],
) -> HipResult<()> {
    unsafe {
        sys::hipModuleLaunchCooperativeKernel(
            function,
            grid.0,
            grid.1,
            grid.2,
            block.0,
            block.1,
            block.2,
            shared_mem,
            stream,
            args.as_mut_ptr(),
        )
    }
    .result()
}

/// Launches a kernel by address with a launch configuration.
#[cfg(any(
    feature = "rocm-07000",
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn launch_kernel_ex(
    config: &sys::hipLaunchConfig_t,
    function: *const std::ffi::c_void,
    args: &mut [*mut std::ffi::c_void],
) -> HipResult<()> {
    unsafe { sys::hipLaunchKernelExC(config, function, args.as_mut_ptr()) }.result()
}

/// Launches a kernel from a driver function handle with a launch configuration.
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26100"
))]
pub unsafe fn drv_launch_kernel_ex(
    config: &sys::HIP_LAUNCH_CONFIG,
    function: sys::hipFunction_t,
    args: &mut [*mut std::ffi::c_void],
) -> HipResult<()> {
    unsafe { sys::hipDrvLaunchKernelEx(config, function, args.as_mut_ptr(), std::ptr::null_mut()) }
        .result()
}

/// Code-object library management (`hipLibrary*`).
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020",
    feature = "dtk-26100"
))]
pub mod library {
    use super::*;

    pub unsafe fn load_data(code: *const std::ffi::c_void) -> HipResult<sys::hipLibrary_t> {
        let mut library = std::ptr::null_mut();
        unsafe {
            sys::hipLibraryLoadData(
                &mut library,
                code,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0,
            )
        }
        .result()?;
        Ok(library)
    }

    pub fn load_from_file(path: &str) -> HipResult<sys::hipLibrary_t> {
        let path =
            CString::new(path).map_err(|_| HipError(sys::hipError_t::hipErrorInvalidValue))?;
        let mut library = std::ptr::null_mut();
        unsafe {
            sys::hipLibraryLoadFromFile(
                &mut library,
                path.as_ptr(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0,
            )
        }
        .result()?;
        Ok(library)
    }

    pub unsafe fn get_kernel(
        library: sys::hipLibrary_t,
        name: &str,
    ) -> HipResult<sys::hipKernel_t> {
        let name =
            CString::new(name).map_err(|_| HipError(sys::hipError_t::hipErrorInvalidValue))?;
        let mut kernel = std::ptr::null_mut();
        unsafe { sys::hipLibraryGetKernel(&mut kernel, library, name.as_ptr()) }.result()?;
        Ok(kernel)
    }

    #[cfg(any(
        feature = "rocm-07140",
        feature = "rocm-10000",
        feature = "rocm-10010",
        feature = "rocm-10020"
    ))]
    pub unsafe fn get_global(
        library: sys::hipLibrary_t,
        name: &str,
    ) -> HipResult<(*mut std::ffi::c_void, usize)> {
        let name =
            CString::new(name).map_err(|_| HipError(sys::hipError_t::hipErrorInvalidValue))?;
        let mut ptr = std::ptr::null_mut();
        let mut bytes = 0;
        unsafe { sys::hipLibraryGetGlobal(&mut ptr, &mut bytes, library, name.as_ptr()) }
            .result()?;
        Ok((ptr, bytes))
    }

    pub unsafe fn get_kernel_count(library: sys::hipLibrary_t) -> HipResult<u32> {
        let mut count = 0;
        unsafe { sys::hipLibraryGetKernelCount(&mut count, library) }.result()?;
        Ok(count)
    }

    pub unsafe fn enumerate_kernels(
        library: sys::hipLibrary_t,
        kernels: &mut [sys::hipKernel_t],
    ) -> HipResult<()> {
        unsafe {
            sys::hipLibraryEnumerateKernels(kernels.as_mut_ptr(), kernels.len() as u32, library)
        }
        .result()
    }

    pub unsafe fn unload(library: sys::hipLibrary_t) -> HipResult<()> {
        unsafe { sys::hipLibraryUnload(library).result() }
    }
}

/// `hipKernel*` operations.
#[cfg(any(
    feature = "rocm-07020",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub mod kernel {
    use super::*;

    #[cfg(any(
        feature = "rocm-07140",
        feature = "rocm-10000",
        feature = "rocm-10010",
        feature = "rocm-10020"
    ))]
    pub unsafe fn get_function(kernel: sys::hipKernel_t) -> HipResult<sys::hipFunction_t> {
        let mut function = std::ptr::null_mut();
        unsafe { sys::hipKernelGetFunction(&mut function, kernel) }.result()?;
        Ok(function)
    }

    pub unsafe fn get_name(kernel: sys::hipKernel_t) -> HipResult<String> {
        let mut name = std::ptr::null();
        unsafe { sys::hipKernelGetName(&mut name, kernel) }.result()?;
        if name.is_null() {
            return Ok(String::new());
        }
        Ok(unsafe { CStr::from_ptr(name) }
            .to_string_lossy()
            .into_owned())
    }

    #[cfg(any(
        feature = "rocm-07140",
        feature = "rocm-10000",
        feature = "rocm-10010",
        feature = "rocm-10020"
    ))]
    pub unsafe fn get_attribute(
        kernel: sys::hipKernel_t,
        attribute: sys::hipFunction_attribute,
        device: i32,
    ) -> HipResult<i32> {
        let mut value = 0;
        unsafe { sys::hipKernelGetAttribute(&mut value, attribute, kernel, device) }.result()?;
        Ok(value)
    }

    #[cfg(any(
        feature = "rocm-07140",
        feature = "rocm-10000",
        feature = "rocm-10010",
        feature = "rocm-10020"
    ))]
    pub unsafe fn set_attribute(
        kernel: sys::hipKernel_t,
        attribute: sys::hipFunction_attribute,
        value: i32,
        device: i32,
    ) -> HipResult<()> {
        unsafe { sys::hipKernelSetAttribute(attribute, value, kernel, device).result() }
    }
}

/// Stream capture and graph execution.
pub mod graph {
    use super::*;

    pub unsafe fn begin_capture(
        stream: sys::hipStream_t,
        mode: sys::hipStreamCaptureMode,
    ) -> HipResult<()> {
        unsafe { sys::hipStreamBeginCapture(stream, mode).result() }
    }

    pub unsafe fn end_capture(stream: sys::hipStream_t) -> HipResult<sys::hipGraph_t> {
        let mut graph = std::ptr::null_mut();
        unsafe { sys::hipStreamEndCapture(stream, &mut graph) }.result()?;
        Ok(graph)
    }

    pub unsafe fn is_capturing(stream: sys::hipStream_t) -> HipResult<sys::hipStreamCaptureStatus> {
        let mut status = sys::hipStreamCaptureStatus::hipStreamCaptureStatusNone;
        unsafe { sys::hipStreamIsCapturing(stream, &mut status) }.result()?;
        Ok(status)
    }

    pub unsafe fn instantiate(graph: sys::hipGraph_t) -> HipResult<sys::hipGraphExec_t> {
        let mut graph_exec = std::ptr::null_mut();
        unsafe {
            sys::hipGraphInstantiate(
                &mut graph_exec,
                graph,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0,
            )
        }
        .result()?;
        Ok(graph_exec)
    }

    pub unsafe fn instantiate_with_flags(
        graph: sys::hipGraph_t,
        flags: u64,
    ) -> HipResult<sys::hipGraphExec_t> {
        let mut graph_exec = std::ptr::null_mut();
        unsafe { sys::hipGraphInstantiateWithFlags(&mut graph_exec, graph, flags) }.result()?;
        Ok(graph_exec)
    }

    pub unsafe fn launch(
        graph_exec: sys::hipGraphExec_t,
        stream: sys::hipStream_t,
    ) -> HipResult<()> {
        unsafe { sys::hipGraphLaunch(graph_exec, stream).result() }
    }

    pub unsafe fn upload(
        graph_exec: sys::hipGraphExec_t,
        stream: sys::hipStream_t,
    ) -> HipResult<()> {
        unsafe { sys::hipGraphUpload(graph_exec, stream).result() }
    }

    pub unsafe fn destroy(graph: sys::hipGraph_t) -> HipResult<()> {
        unsafe { sys::hipGraphDestroy(graph).result() }
    }

    pub unsafe fn exec_destroy(graph_exec: sys::hipGraphExec_t) -> HipResult<()> {
        unsafe { sys::hipGraphExecDestroy(graph_exec).result() }
    }
}

/// External memory import (POSIX file descriptors).
pub mod external_memory {
    use super::*;

    pub unsafe fn import(
        handle: sys::hipExternalMemoryHandleDesc,
    ) -> HipResult<sys::hipExternalMemory_t> {
        let mut memory = std::ptr::null_mut();
        unsafe { sys::hipImportExternalMemory(&mut memory, &handle) }.result()?;
        Ok(memory)
    }

    pub unsafe fn get_mapped_buffer(
        memory: sys::hipExternalMemory_t,
        desc: sys::hipExternalMemoryBufferDesc,
    ) -> HipResult<*mut std::ffi::c_void> {
        let mut ptr = std::ptr::null_mut();
        unsafe { sys::hipExternalMemoryGetMappedBuffer(&mut ptr, memory, &desc) }.result()?;
        Ok(ptr)
    }

    pub unsafe fn destroy(memory: sys::hipExternalMemory_t) -> HipResult<()> {
        unsafe { sys::hipDestroyExternalMemory(memory).result() }
    }
}
