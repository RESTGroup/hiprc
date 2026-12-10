//! Stream-capture graphs.
//!
//! Capture records work enqueued on the stream; blocking or synchronous APIs
//! must not be called between `begin_capture` and `end_capture`.

use crate::hip::{
    result::{self, HipError},
    sys,
};
use std::sync::Arc;

use super::{HipContext, HipStream};

/// A captured, replayable HIP graph.
///
/// Graphs are not synchronized internally; do not access one from multiple
/// threads concurrently.
#[derive(Debug)]
pub struct HipGraph {
    pub(crate) ctx: Arc<HipContext>,
    pub(crate) graph: sys::hipGraph_t,
    pub(crate) exec: sys::hipGraphExec_t,
    pub(crate) stream: Arc<HipStream>,
}

impl Drop for HipGraph {
    fn drop(&mut self) {
        self.ctx.record_err(self.ctx.bind_to_thread());
        if !self.exec.is_null() {
            self.ctx
                .record_err(unsafe { result::graph::exec_destroy(self.exec) });
        }
        if !self.graph.is_null() {
            self.ctx
                .record_err(unsafe { result::graph::destroy(self.graph) });
        }
    }
}

impl HipStream {
    /// Begins capturing work on this stream.
    pub fn begin_capture(&self, mode: sys::hipStreamCaptureMode) -> Result<(), HipError> {
        self.ctx.bind_to_thread()?;
        unsafe { result::graph::begin_capture(self.stream, mode) }
    }

    /// Ends capture and instantiates the graph with default flags.
    pub fn end_capture(self: &Arc<Self>) -> Result<Option<HipGraph>, HipError> {
        self.end_capture_with_flags(0)
    }

    /// Ends capture and instantiates the graph with
    /// `hipGraphInstantiateFlags` flags.
    pub fn end_capture_with_flags(
        self: &Arc<Self>,
        flags: u64,
    ) -> Result<Option<HipGraph>, HipError> {
        self.ctx.bind_to_thread()?;
        let graph = unsafe { result::graph::end_capture(self.stream) }?;
        if graph.is_null() {
            return Ok(None);
        }
        let instantiated = if flags == 0 {
            unsafe { result::graph::instantiate(graph) }
        } else {
            unsafe { result::graph::instantiate_with_flags(graph, flags) }
        };
        let exec = match instantiated {
            Ok(exec) => exec,
            Err(error) => {
                self.ctx
                    .record_err(unsafe { result::graph::destroy(graph) });
                return Err(error);
            }
        };
        Ok(Some(HipGraph {
            ctx: self.ctx.clone(),
            graph,
            exec,
            stream: self.clone(),
        }))
    }

    /// The current capture status.
    pub fn capture_status(&self) -> Result<sys::hipStreamCaptureStatus, HipError> {
        self.ctx.bind_to_thread()?;
        unsafe { result::graph::is_capturing(self.stream) }
    }
}

impl HipGraph {
    /// Replays the graph on its capture stream.
    pub fn launch(&self) -> Result<(), HipError> {
        self.ctx.bind_to_thread()?;
        unsafe { result::graph::launch(self.exec, self.stream.hip_stream()) }
    }

    /// Pre-uploads graph resources to the device.
    pub fn upload(&self) -> Result<(), HipError> {
        self.ctx.bind_to_thread()?;
        unsafe { result::graph::upload(self.exec, self.stream.hip_stream()) }
    }

    /// The raw graph handle.
    ///
    /// Do not destroy it; the [`HipGraph`] still owns it.
    pub fn graph(&self) -> sys::hipGraph_t {
        self.graph
    }

    /// The raw executable-graph handle.
    ///
    /// Do not destroy it; the [`HipGraph`] still owns it.
    pub fn exec(&self) -> sys::hipGraphExec_t {
        self.exec
    }
}
