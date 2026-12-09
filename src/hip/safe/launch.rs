//! Kernel launch configuration and argument building.

use crate::hip::result::{self, HipError};
#[cfg(any(
    feature = "rocm-07200",
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10100",
    feature = "rocm-10200"
))]
use crate::hip::sys;
use crate::types::DeviceRepr;

use super::{HipEvent, HipFunction, HipSlice, HipStream, HipView, HipViewMut};

/// Kernel launch dimensions.
#[derive(Clone, Copy, Debug)]
pub struct LaunchConfig {
    /// (x, y, z) grid dimensions in blocks.
    pub grid_dim: (u32, u32, u32),
    /// (x, y, z) block dimensions in threads.
    pub block_dim: (u32, u32, u32),
    /// Dynamic shared-memory bytes per block.
    pub shared_mem_bytes: u32,
}

impl LaunchConfig {
    /// A configuration with 1024 threads per block and one block per 1024 elements.
    pub fn for_num_elems(n: u32) -> Self {
        const NUM_THREADS: u32 = 1024;
        Self {
            grid_dim: (n.div_ceil(NUM_THREADS), 1, 1),
            block_dim: (NUM_THREADS, 1, 1),
            shared_mem_bytes: 0,
        }
    }
}

/// Kernel argument builder.
#[derive(Debug)]
pub struct LaunchArgs<'a> {
    pub(super) stream: &'a HipStream,
    pub(super) func: &'a HipFunction,
    pub(super) waits: Vec<&'a HipEvent>,
    pub(super) records: Vec<&'a HipEvent>,
    pub(super) args: Vec<*mut std::ffi::c_void>,
    pub(super) flags: Option<u32>,
}

impl HipStream {
    /// Starts building a launch of `func` on this stream.
    pub fn launch_builder<'a>(&'a self, func: &'a HipFunction) -> LaunchArgs<'a> {
        LaunchArgs {
            stream: self,
            func,
            waits: Vec::new(),
            records: Vec::new(),
            args: Vec::new(),
            flags: None,
        }
    }
}

/// A type that can be passed to a kernel launch.
///
/// # Safety
///
/// Implementors must match the kernel parameter representation.
pub unsafe trait PushKernelArg<T> {
    fn arg(&mut self, arg: T) -> &mut Self;
}

unsafe impl<'a, 'b: 'a, T: DeviceRepr> PushKernelArg<&'b T> for LaunchArgs<'a> {
    #[inline(always)]
    fn arg(&mut self, arg: &'b T) -> &mut Self {
        self.args.push(arg as *const T as *mut _);
        self
    }
}

unsafe impl<'a, 'b: 'a, T> PushKernelArg<&'b HipSlice<T>> for LaunchArgs<'a> {
    #[inline(always)]
    fn arg(&mut self, arg: &'b HipSlice<T>) -> &mut Self {
        if self.stream.context().is_managing_stream_synchronization() {
            if let Some(write) = arg.write.as_ref() {
                self.waits.push(write);
            }
            if let Some(read) = arg.read.as_ref() {
                self.records.push(read);
            }
        }
        self.args.push((&arg.ptr) as *const _ as *mut _);
        self
    }
}

unsafe impl<'a, 'b: 'a, T> PushKernelArg<&'b mut HipSlice<T>> for LaunchArgs<'a> {
    #[inline(always)]
    fn arg(&mut self, arg: &'b mut HipSlice<T>) -> &mut Self {
        if self.stream.context().is_managing_stream_synchronization() {
            if let Some(read) = arg.read.as_ref() {
                self.waits.push(read);
            }
            if let Some(write) = arg.write.as_ref() {
                self.waits.push(write);
                self.records.push(write);
            }
        }
        self.args.push((&arg.ptr) as *const _ as *mut _);
        self
    }
}

unsafe impl<'a, 'b: 'a, 'c: 'b, T> PushKernelArg<&'b HipView<'c, T>> for LaunchArgs<'a> {
    #[inline(always)]
    fn arg(&mut self, arg: &'b HipView<'c, T>) -> &mut Self {
        if self.stream.context().is_managing_stream_synchronization() {
            if let Some(write) = arg.write.as_ref() {
                self.waits.push(write);
            }
            if let Some(read) = arg.read.as_ref() {
                self.records.push(read);
            }
        }
        self.args.push((&arg.ptr) as *const _ as *mut _);
        self
    }
}

unsafe impl<'a, 'b: 'a, 'c: 'b, T> PushKernelArg<&'b mut HipViewMut<'c, T>> for LaunchArgs<'a> {
    #[inline(always)]
    fn arg(&mut self, arg: &'b mut HipViewMut<'c, T>) -> &mut Self {
        if self.stream.context().is_managing_stream_synchronization() {
            if let Some(read) = arg.read.as_ref() {
                self.waits.push(read);
            }
            if let Some(write) = arg.write.as_ref() {
                self.waits.push(write);
                self.records.push(write);
            }
        }
        self.args.push((&arg.ptr) as *const _ as *mut _);
        self
    }
}

impl LaunchArgs<'_> {
    /// Records events before and after the launch.
    pub fn record_kernel_launch(&mut self, flags: u32) -> &mut Self {
        self.flags = Some(flags);
        self
    }

    /// Submits the kernel asynchronously.
    ///
    /// # Safety
    ///
    /// The arguments must match the kernel signature in number, order, and
    /// type; the kernel may access memory outside the passed buffers.
    #[inline(always)]
    pub unsafe fn launch(
        &mut self,
        cfg: LaunchConfig,
    ) -> Result<Option<(HipEvent, HipEvent)>, HipError> {
        unsafe { self.launch_inner(cfg, false) }
    }

    /// Launches a cooperative kernel.
    ///
    /// # Safety
    ///
    /// See [`LaunchArgs::launch`]. Additionally, the grid size must satisfy the
    /// kernel's cooperative-launch requirements.
    #[inline(always)]
    pub unsafe fn launch_cooperative(
        &mut self,
        cfg: LaunchConfig,
    ) -> Result<Option<(HipEvent, HipEvent)>, HipError> {
        unsafe { self.launch_inner(cfg, true) }
    }

    unsafe fn launch_inner(
        &mut self,
        cfg: LaunchConfig,
        cooperative: bool,
    ) -> Result<Option<(HipEvent, HipEvent)>, HipError> {
        self.stream.ctx.bind_to_thread()?;
        for &event in self.waits.iter() {
            self.stream.wait(event)?;
        }
        let start_event = self
            .flags
            .map(|flags| self.stream.record_event(Some(flags)))
            .transpose()?;

        if cooperative {
            dispatch_launch_cooperative(self.func, self.stream, cfg, self.args.as_mut_ptr())?;
        } else {
            dispatch_launch(self.func, self.stream, cfg, self.args.as_mut_ptr())?;
        }

        let end_event = self
            .flags
            .map(|flags| self.stream.record_event(Some(flags)))
            .transpose()?;
        for &event in self.records.iter() {
            event.record(self.stream)?;
        }
        Ok(start_event.zip(end_event))
    }
}

fn dispatch_launch_cooperative(
    func: &HipFunction,
    stream: &HipStream,
    cfg: LaunchConfig,
    args: *mut *mut std::ffi::c_void,
) -> Result<(), HipError> {
    unsafe {
        result::launch_cooperative_kernel(
            func.function,
            cfg.grid_dim,
            cfg.block_dim,
            cfg.shared_mem_bytes,
            stream.stream,
            args,
        )
    }
}

fn dispatch_launch(
    func: &HipFunction,
    stream: &HipStream,
    cfg: LaunchConfig,
    args: *mut *mut std::ffi::c_void,
) -> Result<(), HipError> {
    #[cfg(any(
        feature = "rocm-07200",
        feature = "rocm-07140",
        feature = "rocm-10000",
        feature = "rocm-10100",
        feature = "rocm-10200"
    ))]
    {
        let config = sys::hipLaunchConfig_t {
            gridDim: sys::dim3 {
                x: cfg.grid_dim.0,
                y: cfg.grid_dim.1,
                z: cfg.grid_dim.2,
            },
            blockDim: sys::dim3 {
                x: cfg.block_dim.0,
                y: cfg.block_dim.1,
                z: cfg.block_dim.2,
            },
            dynamicSmemBytes: cfg.shared_mem_bytes as usize,
            stream: stream.stream,
            attrs: std::ptr::null_mut(),
            numAttrs: 0,
        };
        unsafe { result::launch_kernel_ex(&config, func.kernel.cast(), args) }
    }
    #[cfg(not(any(
        feature = "rocm-07200",
        feature = "rocm-07140",
        feature = "rocm-10000",
        feature = "rocm-10100",
        feature = "rocm-10200"
    )))]
    {
        unsafe {
            result::launch_kernel(
                func.function,
                cfg.grid_dim,
                cfg.block_dim,
                cfg.shared_mem_bytes,
                stream.stream,
                args,
            )
        }
    }
}
