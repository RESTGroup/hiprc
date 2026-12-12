//! cudarc's `driver::safe` names over `hip::safe`.
//!
//! Aliases are generated in `safe_gen.rs`. [`DevicePtr`] and [`DevicePtrMut`]
//! bridge the translated `CUdeviceptr` integer type, and the raw handle
//! accessors expose cudarc's `cu_*` names.
//!
//! Note: [`DevicePtr`] and [`DevicePtrMut`] are compat bridge traits with
//! blanket impls over `hip::safe::{DevicePtr, DevicePtrMut}`. Concrete types
//! (`CudaSlice`, `CudaView`, `CudaViewMut`, `UnifiedSlice`, …) satisfy both
//! trait pairs, but generic `T: DevicePtr<E>` bounds cannot be passed to
//! aliased safe methods bounded on `hip::safe::DevicePtr<E>` (in `CudaStream`,
//! `CudaBlas`, `CudaBlasLT`, `CudaFft`, `CudaRng`, `Comm`), and downstream
//! crates cannot write custom `impl DevicePtr` blocks.

include!("safe_gen.rs");

/// cudarc-shaped read-only device pointer trait returning integer `CUdeviceptr`.
///
/// Implemented via a blanket impl for every `crate::hip::safe::DevicePtr<T>`.
/// See module docs for the generic-bound and custom-impl caveats.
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
        (ptr.expose_provenance() as super::sys::CUdeviceptr, guard)
    }
}

/// cudarc-shaped mutable device pointer trait returning integer `CUdeviceptr`.
///
/// Implemented via a blanket impl for every `crate::hip::safe::DevicePtrMut<T>`.
/// See module docs for the generic-bound and custom-impl caveats.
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
        (ptr.expose_provenance() as super::sys::CUdeviceptr, guard)
    }
}

#[cfg_attr(docsrs, doc(cfg(feature = "import-as-cuda")))]
impl CudaStream {
    /// Returns the underlying raw stream handle (cudarc-named alias of [`Self::hip_stream`]).
    #[must_use]
    pub fn cu_stream(&self) -> super::sys::CUstream {
        self.hip_stream()
    }
}

#[cfg_attr(docsrs, doc(cfg(feature = "import-as-cuda")))]
impl CudaEvent {
    /// Returns the underlying raw event handle (cudarc-named alias of [`Self::hip_event`]).
    #[must_use]
    pub fn cu_event(&self) -> super::sys::CUevent {
        self.hip_event()
    }
}

#[cfg_attr(docsrs, doc(cfg(feature = "import-as-cuda")))]
impl CudaFunction {
    /// Returns the underlying raw function handle (cudarc-named alias of [`Self::hip_function`]).
    #[must_use]
    pub fn cu_function(&self) -> super::sys::CUfunction {
        self.hip_function()
    }
}
