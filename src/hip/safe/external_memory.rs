//! Imported external memory (POSIX file descriptors).

use crate::hip::{
    result::{self, HipError},
    sys,
};
use std::fs::File;
use std::mem::ManuallyDrop;
use std::ops::Range;
use std::sync::Arc;

use super::{DevicePtr, DeviceSlice, HipContext, HipEvent, HipStream, SyncOnDrop};

/// Imported external memory, destroyed on drop.
#[derive(Debug)]
pub struct ExternalMemory {
    external_memory: sys::hipExternalMemory_t,
    size: u64,
    ctx: Arc<HipContext>,
    _file: ManuallyDrop<File>,
}

impl Drop for ExternalMemory {
    fn drop(&mut self) {
        self.ctx.record_err(self.ctx.bind_to_thread());
        self.ctx
            .record_err(unsafe { result::external_memory::destroy(self.external_memory) });
        // On POSIX the descriptor's ownership passes to the driver.
    }
}

impl HipContext {
    /// Imports external memory from a file descriptor.
    ///
    /// # Safety
    ///
    /// `size` must describe the whole allocation.
    #[cfg(unix)]
    pub unsafe fn import_external_memory(
        self: &Arc<Self>,
        file: File,
        size: u64,
    ) -> Result<ExternalMemory, HipError> {
        use std::os::fd::AsRawFd;

        self.bind_to_thread()?;
        let mut handle: sys::hipExternalMemoryHandleDesc = unsafe { std::mem::zeroed() };
        handle.type_ = sys::hipExternalMemoryHandleType_enum::hipExternalMemoryHandleTypeOpaqueFd;
        handle.handle.fd = file.as_raw_fd();
        handle.size = size;
        let external_memory = unsafe { result::external_memory::import(handle) }?;
        Ok(ExternalMemory {
            external_memory,
            size,
            ctx: self.clone(),
            _file: ManuallyDrop::new(file),
        })
    }
}

impl ExternalMemory {
    /// Maps the whole allocation.
    pub fn map_all(self) -> Result<MappedBuffer, HipError> {
        let size = self.size as usize;
        self.map_range(0..size)
    }

    /// Maps a byte range of the allocation.
    ///
    /// # Panics
    ///
    /// Panics when `range` lies outside the allocation.
    pub fn map_range(self, range: Range<usize>) -> Result<MappedBuffer, HipError> {
        assert!(range.start as u64 <= self.size);
        assert!(range.end as u64 <= self.size);
        let desc = sys::hipExternalMemoryBufferDesc_st {
            offset: range.start as u64,
            size: range.len() as u64,
            flags: 0,
            reserved: [0; 16],
        };
        let device_ptr =
            unsafe { result::external_memory::get_mapped_buffer(self.external_memory, desc) }?;
        let event = self.ctx.new_event(None)?;
        let stream = self.ctx.default_stream();
        Ok(MappedBuffer {
            device_ptr,
            len: range.len(),
            external_memory: self,
            event,
            stream,
        })
    }
}

/// A mapped, read-only external buffer.
#[derive(Debug)]
pub struct MappedBuffer {
    device_ptr: *mut std::ffi::c_void,
    len: usize,
    external_memory: ExternalMemory,
    event: HipEvent,
    stream: Arc<HipStream>,
}

impl Drop for MappedBuffer {
    fn drop(&mut self) {
        let ctx = &self.external_memory.ctx;
        ctx.record_err(ctx.bind_to_thread());
        ctx.record_err(self.stream.wait(&self.event));
        ctx.record_err(unsafe { result::free(self.device_ptr) });
    }
}

impl DeviceSlice<u8> for MappedBuffer {
    fn len(&self) -> usize {
        self.len
    }

    fn stream(&self) -> &Arc<HipStream> {
        &self.stream
    }
}

impl DevicePtr<u8> for MappedBuffer {
    fn device_ptr<'a>(&'a self, stream: &'a HipStream) -> (*mut std::ffi::c_void, SyncOnDrop<'a>) {
        (
            self.device_ptr,
            SyncOnDrop::Record(Some((&self.event, stream))),
        )
    }
}
