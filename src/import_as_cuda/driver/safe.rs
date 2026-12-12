//! cudarc's `driver::safe` names over `hip::safe`.
//!
//! Aliases are generated in `safe_gen.rs`. `DevicePtr` and `DevicePtrMut`
//! bridge the translated `CUdeviceptr` integer type (Rule T5), and the
//! feature-gated raw handle accessors expose cudarc's `cu_*` names.

include!("safe_gen.rs");

/// cudarc-shaped read-only device pointer trait returning integer `CUdeviceptr`.
pub trait DevicePtr<T>: DeviceSlice<T> {
    /// Returns the device address as `CUdeviceptr` and a synchronization guard.
    fn device_ptr<'a>(
        &'a self,
        stream: &'a CudaStream,
    ) -> (super::sys::CUdeviceptr, SyncOnDrop<'a>);
}

impl<Inner: crate::hip::safe::DevicePtr<T>, T> DevicePtr<T> for Inner {
    fn device_ptr<'a>(
        &'a self,
        stream: &'a CudaStream,
    ) -> (super::sys::CUdeviceptr, SyncOnDrop<'a>) {
        let (ptr, guard) = crate::hip::safe::DevicePtr::device_ptr(self, stream);
        (ptr as usize as super::sys::CUdeviceptr, guard)
    }
}

/// cudarc-shaped mutable device pointer trait returning integer `CUdeviceptr`.
pub trait DevicePtrMut<T>: DeviceSlice<T> {
    /// Returns the device address as `CUdeviceptr` and a synchronization guard.
    fn device_ptr_mut<'a>(
        &'a mut self,
        stream: &'a CudaStream,
    ) -> (super::sys::CUdeviceptr, SyncOnDrop<'a>);
}

impl<Inner: crate::hip::safe::DevicePtrMut<T>, T> DevicePtrMut<T> for Inner {
    fn device_ptr_mut<'a>(
        &'a mut self,
        stream: &'a CudaStream,
    ) -> (super::sys::CUdeviceptr, SyncOnDrop<'a>) {
        let (ptr, guard) = crate::hip::safe::DevicePtrMut::device_ptr_mut(self, stream);
        (ptr as usize as super::sys::CUdeviceptr, guard)
    }
}

impl CudaStream {
    /// Returns the underlying raw stream handle (cudarc-named alias of [`Self::hip_stream`]).
    #[must_use]
    pub fn cu_stream(&self) -> super::sys::CUstream {
        self.hip_stream()
    }
}

impl CudaEvent {
    /// Returns the underlying raw event handle (cudarc-named alias of [`Self::hip_event`]).
    #[must_use]
    pub fn cu_event(&self) -> super::sys::CUevent {
        self.hip_event()
    }
}

impl CudaFunction {
    /// Returns the underlying raw function handle (cudarc-named alias of [`Self::hip_function`]).
    #[must_use]
    pub fn cu_function(&self) -> super::sys::CUfunction {
        self.hip_function()
    }
}
