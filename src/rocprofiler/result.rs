//! Generated result wrappers over [`sys`].
//!
//! One wrapper per `sys` entry point: same name, same signature, the
//! status return mapped to [`Result`]. Regenerate with
//! `cargo run --manifest-path bindings_generator/Cargo.toml`; do not hand-edit.
#![allow(clippy::missing_safety_doc)]
#![allow(clippy::too_many_arguments)]
#![allow(non_snake_case)]
#![allow(unexpected_cfgs)]
#![allow(clippy::non_minimal_cfg)]
#![allow(unreachable_patterns)]
use super::sys;
use super::sys::*;
pub type RocprofilerResult<T> = core::result::Result<T, RocprofilerError>;
/// A status code from the library.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct RocprofilerError(pub sys::rocprofiler_status_t);
impl RocprofilerError {
    /// Treats the success variant as `Ok(())`.
    pub fn result(self) -> RocprofilerResult<()> {
        if self.0 == sys::rocprofiler_status_t::ROCPROFILER_STATUS_SUCCESS {
            core::result::Result::Ok(())
        } else {
            core::result::Result::Err(self)
        }
    }
    /// The raw status code.
    #[must_use]
    pub fn code(&self) -> sys::rocprofiler_status_t {
        self.0
    }
    /// The status variant name, in words.
    #[must_use]
    pub fn description(&self) -> &'static str {
        match self.0 {
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_SUCCESS => "rocprofiler success",
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR => "rocprofiler error",
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_CONTEXT_NOT_FOUND => {
                "rocprofiler error context not found"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_BUFFER_NOT_FOUND => {
                "rocprofiler error buffer not found"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_KIND_NOT_FOUND => {
                "rocprofiler error kind not found"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_OPERATION_NOT_FOUND => {
                "rocprofiler error operation not found"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_THREAD_NOT_FOUND => {
                "rocprofiler error thread not found"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_AGENT_NOT_FOUND => {
                "rocprofiler error agent not found"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_COUNTER_NOT_FOUND => {
                "rocprofiler error counter not found"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_CONTEXT_ERROR => {
                "rocprofiler error context error"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_CONTEXT_INVALID => {
                "rocprofiler error context invalid"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_CONTEXT_NOT_STARTED => {
                "rocprofiler error context not started"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_CONTEXT_CONFLICT => {
                "rocprofiler error context conflict"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_CONTEXT_ID_NOT_ZERO => {
                "rocprofiler error context id not zero"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_BUFFER_BUSY => {
                "rocprofiler error buffer busy"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_SERVICE_ALREADY_CONFIGURED => {
                "rocprofiler error service already configured"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_CONFIGURATION_LOCKED => {
                "rocprofiler error configuration locked"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_NOT_IMPLEMENTED => {
                "rocprofiler error not implemented"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_INCOMPATIBLE_ABI => {
                "rocprofiler error incompatible abi"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_INVALID_ARGUMENT => {
                "rocprofiler error invalid argument"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_METRIC_NOT_VALID_FOR_AGENT => {
                "rocprofiler error metric not valid for agent"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_FINALIZED => {
                "rocprofiler error finalized"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_HSA_NOT_LOADED => {
                "rocprofiler error hsa not loaded"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_DIM_NOT_FOUND => {
                "rocprofiler error dim not found"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_PROFILE_COUNTER_NOT_FOUND => {
                "rocprofiler error profile counter not found"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_AST_GENERATION_FAILED => {
                "rocprofiler error ast generation failed"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_AST_NOT_FOUND => {
                "rocprofiler error ast not found"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_AQL_NO_EVENT_COORD => {
                "rocprofiler error aql no event coord"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_INCOMPATIBLE_KERNEL => {
                "rocprofiler error incompatible kernel"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_OUT_OF_RESOURCES => {
                "rocprofiler error out of resources"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_CONFIG_NOT_FOUND => {
                "rocprofiler error config not found"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_AGENT_DISPATCH_CONFLICT => {
                "rocprofiler error agent dispatch conflict"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_INTERNAL_NO_AGENT_CONTEXT => {
                "rocprofiler internal no agent context"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_SAMPLE_RATE_EXCEEDED => {
                "rocprofiler error sample rate exceeded"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_NO_PROFILE_QUEUE => {
                "rocprofiler error no profile queue"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_NO_HARDWARE_COUNTERS => {
                "rocprofiler error no hardware counters"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_AGENT_MISMATCH => {
                "rocprofiler error agent mismatch"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_NOT_AVAILABLE => {
                "rocprofiler error not available"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_EXCEEDS_HW_LIMIT => {
                "rocprofiler error exceeds hw limit"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_AGENT_ARCH_NOT_SUPPORTED => {
                "rocprofiler error agent arch not supported"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_PERMISSION_DENIED => {
                "rocprofiler error permission denied"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_ERROR_INCOMPATIBLE_REGISTER_VERSION => {
                "rocprofiler error incompatible register version"
            }
            sys::rocprofiler_status_t::ROCPROFILER_STATUS_LAST => "rocprofiler last",
            _ => "unknown status",
        }
    }
}
impl std::fmt::Debug for RocprofilerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}({:?}: {})",
            stringify!(RocprofilerError),
            self.0,
            self.description()
        )
    }
}
impl std::fmt::Display for RocprofilerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.description())
    }
}
impl std::error::Error for RocprofilerError {}
pub(crate) trait StatusExt {
    fn result(self) -> RocprofilerResult<()>;
}
impl StatusExt for sys::rocprofiler_status_t {
    fn result(self) -> RocprofilerResult<()> {
        RocprofilerError(self).result()
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_assign_callback_thread`].
pub unsafe fn rocprofiler_assign_callback_thread(
    buffer_id: rocprofiler_buffer_id_t,
    cb_thread_id: rocprofiler_callback_thread_t,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_assign_callback_thread(buffer_id, cb_thread_id) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_at_intercept_table_registration`].
pub unsafe fn rocprofiler_at_intercept_table_registration(
    callback: rocprofiler_intercept_library_cb_t,
    libs: ::std::os::raw::c_int,
    data: *mut ::std::os::raw::c_void,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_at_intercept_table_registration(callback, libs, data) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_at_internal_thread_create`].
pub unsafe fn rocprofiler_at_internal_thread_create(
    precreate: rocprofiler_internal_thread_library_cb_t,
    postcreate: rocprofiler_internal_thread_library_cb_t,
    libs: ::std::os::raw::c_int,
    data: *mut ::std::os::raw::c_void,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_at_internal_thread_create(precreate, postcreate, libs, data) }
        .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_configure_buffer_dispatch_counting_service`].
pub unsafe fn rocprofiler_configure_buffer_dispatch_counting_service(
    context_id: rocprofiler_context_id_t,
    buffer_id: rocprofiler_buffer_id_t,
    callback: rocprofiler_dispatch_counting_service_cb_t,
    callback_data_args: *mut ::std::os::raw::c_void,
) -> RocprofilerResult<()> {
    unsafe {
        sys::rocprofiler_configure_buffer_dispatch_counting_service(
            context_id,
            buffer_id,
            callback,
            callback_data_args,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_configure_buffer_tracing_service`].
pub unsafe fn rocprofiler_configure_buffer_tracing_service(
    context_id: rocprofiler_context_id_t,
    kind: rocprofiler_buffer_tracing_kind_t,
    operations: *const rocprofiler_tracing_operation_t,
    operations_count: usize,
    buffer_id: rocprofiler_buffer_id_t,
) -> RocprofilerResult<()> {
    unsafe {
        sys::rocprofiler_configure_buffer_tracing_service(
            context_id,
            kind,
            operations,
            operations_count,
            buffer_id,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_configure_callback_dispatch_counting_service`].
pub unsafe fn rocprofiler_configure_callback_dispatch_counting_service(
    context_id: rocprofiler_context_id_t,
    dispatch_callback: rocprofiler_dispatch_counting_service_cb_t,
    dispatch_callback_args: *mut ::std::os::raw::c_void,
    record_callback: rocprofiler_dispatch_counting_record_cb_t,
    record_callback_args: *mut ::std::os::raw::c_void,
) -> RocprofilerResult<()> {
    unsafe {
        sys::rocprofiler_configure_callback_dispatch_counting_service(
            context_id,
            dispatch_callback,
            dispatch_callback_args,
            record_callback,
            record_callback_args,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_configure_callback_tracing_service`].
pub unsafe fn rocprofiler_configure_callback_tracing_service(
    context_id: rocprofiler_context_id_t,
    kind: rocprofiler_callback_tracing_kind_t,
    operations: *const rocprofiler_tracing_operation_t,
    operations_count: usize,
    callback: rocprofiler_callback_tracing_cb_t,
    callback_args: *mut ::std::os::raw::c_void,
) -> RocprofilerResult<()> {
    unsafe {
        sys::rocprofiler_configure_callback_tracing_service(
            context_id,
            kind,
            operations,
            operations_count,
            callback,
            callback_args,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_configure_device_counting_service`].
pub unsafe fn rocprofiler_configure_device_counting_service(
    context_id: rocprofiler_context_id_t,
    buffer_id: rocprofiler_buffer_id_t,
    agent_id: rocprofiler_agent_id_t,
    cb: rocprofiler_device_counting_service_cb_t,
    user_data: *mut ::std::os::raw::c_void,
) -> RocprofilerResult<()> {
    unsafe {
        sys::rocprofiler_configure_device_counting_service(
            context_id, buffer_id, agent_id, cb, user_data,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_configure_external_correlation_id_request_service`].
pub unsafe fn rocprofiler_configure_external_correlation_id_request_service(
    context_id: rocprofiler_context_id_t,
    kinds: *const rocprofiler_external_correlation_id_request_kind_t,
    kinds_count: usize,
    callback: rocprofiler_external_correlation_id_request_cb_t,
    callback_args: *mut ::std::os::raw::c_void,
) -> RocprofilerResult<()> {
    unsafe {
        sys::rocprofiler_configure_external_correlation_id_request_service(
            context_id,
            kinds,
            kinds_count,
            callback,
            callback_args,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_configure_pc_sampling_service`].
pub unsafe fn rocprofiler_configure_pc_sampling_service(
    context_id: rocprofiler_context_id_t,
    agent_id: rocprofiler_agent_id_t,
    method: rocprofiler_pc_sampling_method_t,
    unit: rocprofiler_pc_sampling_unit_t,
    interval: u64,
    buffer_id: rocprofiler_buffer_id_t,
    flags: ::std::os::raw::c_int,
) -> RocprofilerResult<()> {
    unsafe {
        sys::rocprofiler_configure_pc_sampling_service(
            context_id, agent_id, method, unit, interval, buffer_id, flags,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_context_is_active`].
pub unsafe fn rocprofiler_context_is_active(
    context_id: rocprofiler_context_id_t,
    status: *mut ::std::os::raw::c_int,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_context_is_active(context_id, status) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_context_is_valid`].
pub unsafe fn rocprofiler_context_is_valid(
    context_id: rocprofiler_context_id_t,
    status: *mut ::std::os::raw::c_int,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_context_is_valid(context_id, status) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_create_buffer`].
pub unsafe fn rocprofiler_create_buffer(
    context: rocprofiler_context_id_t,
    size: usize,
    watermark: usize,
    policy: rocprofiler_buffer_policy_t,
    callback: rocprofiler_buffer_tracing_cb_t,
    callback_data: *mut ::std::os::raw::c_void,
    buffer_id: *mut rocprofiler_buffer_id_t,
) -> RocprofilerResult<()> {
    unsafe {
        sys::rocprofiler_create_buffer(
            context,
            size,
            watermark,
            policy,
            callback,
            callback_data,
            buffer_id,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_create_callback_thread`].
pub unsafe fn rocprofiler_create_callback_thread(
    cb_thread_id: *mut rocprofiler_callback_thread_t,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_create_callback_thread(cb_thread_id) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_create_context`].
pub unsafe fn rocprofiler_create_context(
    context_id: *mut rocprofiler_context_id_t,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_create_context(context_id) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_create_counter`].
pub unsafe fn rocprofiler_create_counter(
    name: *const ::std::os::raw::c_char,
    name_len: usize,
    expr: *const ::std::os::raw::c_char,
    expr_len: usize,
    description: *const ::std::os::raw::c_char,
    description_len: usize,
    agent: rocprofiler_agent_id_t,
    counter_id: *mut rocprofiler_counter_id_t,
) -> RocprofilerResult<()> {
    unsafe {
        sys::rocprofiler_create_counter(
            name,
            name_len,
            expr,
            expr_len,
            description,
            description_len,
            agent,
            counter_id,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_create_counter_config`].
pub unsafe fn rocprofiler_create_counter_config(
    agent_id: rocprofiler_agent_id_t,
    counters_list: *mut rocprofiler_counter_id_t,
    counters_count: usize,
    config_id: *mut rocprofiler_counter_config_id_t,
) -> RocprofilerResult<()> {
    unsafe {
        sys::rocprofiler_create_counter_config(agent_id, counters_list, counters_count, config_id)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_destroy_buffer`].
pub unsafe fn rocprofiler_destroy_buffer(
    buffer_id: rocprofiler_buffer_id_t,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_destroy_buffer(buffer_id) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_destroy_counter_config`].
pub unsafe fn rocprofiler_destroy_counter_config(
    config_id: rocprofiler_counter_config_id_t,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_destroy_counter_config(config_id) }.result()
}
#[cfg(feature = "rocm-10020")]
/// Thin wrapper over [`sys::rocprofiler_dispatch_counting_service_set_agents`].
pub unsafe fn rocprofiler_dispatch_counting_service_set_agents(
    context_id: rocprofiler_context_id_t,
    agents: *const rocprofiler_agent_id_t,
    num_agents: usize,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_dispatch_counting_service_set_agents(context_id, agents, num_agents) }
        .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_flush_buffer`].
pub unsafe fn rocprofiler_flush_buffer(
    buffer_id: rocprofiler_buffer_id_t,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_flush_buffer(buffer_id) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_get_pc_sampling_instruction_not_issued_reason_name`].
pub unsafe fn rocprofiler_get_pc_sampling_instruction_not_issued_reason_name(
    not_issued_reason: rocprofiler_pc_sampling_instruction_not_issued_reason_t,
) -> *const ::std::os::raw::c_char {
    unsafe {
        sys::rocprofiler_get_pc_sampling_instruction_not_issued_reason_name(not_issued_reason)
    }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_get_pc_sampling_instruction_type_name`].
pub unsafe fn rocprofiler_get_pc_sampling_instruction_type_name(
    instruction_type: rocprofiler_pc_sampling_instruction_type_t,
) -> *const ::std::os::raw::c_char {
    unsafe { sys::rocprofiler_get_pc_sampling_instruction_type_name(instruction_type) }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_get_status_name`].
pub unsafe fn rocprofiler_get_status_name(
    status: rocprofiler_status_t,
) -> *const ::std::os::raw::c_char {
    unsafe { sys::rocprofiler_get_status_name(status) }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_get_status_string`].
pub unsafe fn rocprofiler_get_status_string(
    status: rocprofiler_status_t,
) -> *const ::std::os::raw::c_char {
    unsafe { sys::rocprofiler_get_status_string(status) }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_get_thread_id`].
pub unsafe fn rocprofiler_get_thread_id(
    tid: *mut rocprofiler_thread_id_t,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_get_thread_id(tid) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_get_timestamp`].
pub unsafe fn rocprofiler_get_timestamp(ts: *mut rocprofiler_timestamp_t) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_get_timestamp(ts) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_get_version`].
pub unsafe fn rocprofiler_get_version(
    major: *mut u32,
    minor: *mut u32,
    patch: *mut u32,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_get_version(major, minor, patch) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_get_version_triplet`].
pub unsafe fn rocprofiler_get_version_triplet(
    info: *mut rocprofiler_version_triplet_t,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_get_version_triplet(info) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_iterate_agent_supported_counters`].
pub unsafe fn rocprofiler_iterate_agent_supported_counters(
    agent_id: rocprofiler_agent_id_t,
    cb: rocprofiler_available_counters_cb_t,
    user_data: *mut ::std::os::raw::c_void,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_iterate_agent_supported_counters(agent_id, cb, user_data) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_iterate_buffer_tracing_kind_operations`].
pub unsafe fn rocprofiler_iterate_buffer_tracing_kind_operations(
    kind: rocprofiler_buffer_tracing_kind_t,
    callback: rocprofiler_buffer_tracing_kind_operation_cb_t,
    data: *mut ::std::os::raw::c_void,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_iterate_buffer_tracing_kind_operations(kind, callback, data) }
        .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_iterate_buffer_tracing_kinds`].
pub unsafe fn rocprofiler_iterate_buffer_tracing_kinds(
    callback: rocprofiler_buffer_tracing_kind_cb_t,
    data: *mut ::std::os::raw::c_void,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_iterate_buffer_tracing_kinds(callback, data) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_iterate_buffer_tracing_record_args`].
pub unsafe fn rocprofiler_iterate_buffer_tracing_record_args(
    record: rocprofiler_record_header_t,
    callback: rocprofiler_buffer_tracing_operation_args_cb_t,
    user_data: *mut ::std::os::raw::c_void,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_iterate_buffer_tracing_record_args(record, callback, user_data) }
        .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_iterate_callback_tracing_kind_operation_args`].
pub unsafe fn rocprofiler_iterate_callback_tracing_kind_operation_args(
    record: rocprofiler_callback_tracing_record_t,
    callback: rocprofiler_callback_tracing_operation_args_cb_t,
    max_dereference_count: i32,
    user_data: *mut ::std::os::raw::c_void,
) -> RocprofilerResult<()> {
    unsafe {
        sys::rocprofiler_iterate_callback_tracing_kind_operation_args(
            record,
            callback,
            max_dereference_count,
            user_data,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_iterate_callback_tracing_kind_operations`].
pub unsafe fn rocprofiler_iterate_callback_tracing_kind_operations(
    kind: rocprofiler_callback_tracing_kind_t,
    callback: rocprofiler_callback_tracing_kind_operation_cb_t,
    data: *mut ::std::os::raw::c_void,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_iterate_callback_tracing_kind_operations(kind, callback, data) }
        .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_iterate_callback_tracing_kinds`].
pub unsafe fn rocprofiler_iterate_callback_tracing_kinds(
    callback: rocprofiler_callback_tracing_kind_cb_t,
    data: *mut ::std::os::raw::c_void,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_iterate_callback_tracing_kinds(callback, data) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_iterate_counter_dimensions`].
pub unsafe fn rocprofiler_iterate_counter_dimensions(
    id: rocprofiler_counter_id_t,
    info_cb: rocprofiler_available_dimensions_cb_t,
    user_data: *mut ::std::os::raw::c_void,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_iterate_counter_dimensions(id, info_cb, user_data) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_ompt_is_finalized`].
pub unsafe fn rocprofiler_ompt_is_finalized(
    status: *mut ::std::os::raw::c_int,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_ompt_is_finalized(status) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_ompt_is_initialized`].
pub unsafe fn rocprofiler_ompt_is_initialized(
    status: *mut ::std::os::raw::c_int,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_ompt_is_initialized(status) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_ompt_start_tool`].
pub unsafe fn rocprofiler_ompt_start_tool(
    omp_version: ::std::os::raw::c_uint,
    runtime_version: *const ::std::os::raw::c_char,
) -> *mut ompt_start_tool_result_t {
    unsafe { sys::rocprofiler_ompt_start_tool(omp_version, runtime_version) }
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_pop_external_correlation_id`].
pub unsafe fn rocprofiler_pop_external_correlation_id(
    context: rocprofiler_context_id_t,
    tid: rocprofiler_thread_id_t,
    external_correlation_id: *mut rocprofiler_user_data_t,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_pop_external_correlation_id(context, tid, external_correlation_id) }
        .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_push_external_correlation_id`].
pub unsafe fn rocprofiler_push_external_correlation_id(
    context: rocprofiler_context_id_t,
    tid: rocprofiler_thread_id_t,
    external_correlation_id: rocprofiler_user_data_t,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_push_external_correlation_id(context, tid, external_correlation_id) }
        .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_query_available_agents`].
pub unsafe fn rocprofiler_query_available_agents(
    version: rocprofiler_agent_version_t,
    callback: rocprofiler_query_available_agents_cb_t,
    agent_size: usize,
    user_data: *mut ::std::os::raw::c_void,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_query_available_agents(version, callback, agent_size, user_data) }
        .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_query_buffer_tracing_kind_name`].
pub unsafe fn rocprofiler_query_buffer_tracing_kind_name(
    kind: rocprofiler_buffer_tracing_kind_t,
    name: *mut *const ::std::os::raw::c_char,
    name_len: *mut u64,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_query_buffer_tracing_kind_name(kind, name, name_len) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_query_buffer_tracing_kind_operation_name`].
pub unsafe fn rocprofiler_query_buffer_tracing_kind_operation_name(
    kind: rocprofiler_buffer_tracing_kind_t,
    operation: rocprofiler_tracing_operation_t,
    name: *mut *const ::std::os::raw::c_char,
    name_len: *mut u64,
) -> RocprofilerResult<()> {
    unsafe {
        sys::rocprofiler_query_buffer_tracing_kind_operation_name(kind, operation, name, name_len)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_query_callback_tracing_kind_name`].
pub unsafe fn rocprofiler_query_callback_tracing_kind_name(
    kind: rocprofiler_callback_tracing_kind_t,
    name: *mut *const ::std::os::raw::c_char,
    name_len: *mut u64,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_query_callback_tracing_kind_name(kind, name, name_len) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_query_callback_tracing_kind_operation_name`].
pub unsafe fn rocprofiler_query_callback_tracing_kind_operation_name(
    kind: rocprofiler_callback_tracing_kind_t,
    operation: rocprofiler_tracing_operation_t,
    name: *mut *const ::std::os::raw::c_char,
    name_len: *mut u64,
) -> RocprofilerResult<()> {
    unsafe {
        sys::rocprofiler_query_callback_tracing_kind_operation_name(kind, operation, name, name_len)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_query_counter_info`].
pub unsafe fn rocprofiler_query_counter_info(
    counter_id: rocprofiler_counter_id_t,
    version: rocprofiler_counter_info_version_id_t,
    info: *mut ::std::os::raw::c_void,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_query_counter_info(counter_id, version, info) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_query_counter_instance_count`].
pub unsafe fn rocprofiler_query_counter_instance_count(
    agent_id: rocprofiler_agent_id_t,
    counter_id: rocprofiler_counter_id_t,
    instance_count: *mut usize,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_query_counter_instance_count(agent_id, counter_id, instance_count) }
        .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_query_external_correlation_id_request_kind_name`].
pub unsafe fn rocprofiler_query_external_correlation_id_request_kind_name(
    kind: rocprofiler_external_correlation_id_request_kind_t,
    name: *mut *const ::std::os::raw::c_char,
    name_len: *mut u64,
) -> RocprofilerResult<()> {
    unsafe {
        sys::rocprofiler_query_external_correlation_id_request_kind_name(kind, name, name_len)
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_query_intercept_table_name`].
pub unsafe fn rocprofiler_query_intercept_table_name(
    kind: rocprofiler_intercept_table_t,
    name: *mut *const ::std::os::raw::c_char,
    name_len: *mut u64,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_query_intercept_table_name(kind, name, name_len) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_query_pc_sampling_agent_configurations`].
pub unsafe fn rocprofiler_query_pc_sampling_agent_configurations(
    agent_id: rocprofiler_agent_id_t,
    cb: rocprofiler_available_pc_sampling_configurations_cb_t,
    user_data: *mut ::std::os::raw::c_void,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_query_pc_sampling_agent_configurations(agent_id, cb, user_data) }
        .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_query_record_counter_id`].
pub unsafe fn rocprofiler_query_record_counter_id(
    id: rocprofiler_counter_instance_id_t,
    counter_id: *mut rocprofiler_counter_id_t,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_query_record_counter_id(id, counter_id) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_query_record_dimension_position`].
pub unsafe fn rocprofiler_query_record_dimension_position(
    id: rocprofiler_counter_instance_id_t,
    dim: rocprofiler_counter_dimension_id_t,
    pos: *mut usize,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_query_record_dimension_position(id, dim, pos) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_sample_device_counting_service`].
pub unsafe fn rocprofiler_sample_device_counting_service(
    context_id: rocprofiler_context_id_t,
    user_data: rocprofiler_user_data_t,
    flags: rocprofiler_counter_flag_t,
    output_records: *mut rocprofiler_counter_record_t,
    rec_count: *mut usize,
) -> RocprofilerResult<()> {
    unsafe {
        sys::rocprofiler_sample_device_counting_service(
            context_id,
            user_data,
            flags,
            output_records,
            rec_count,
        )
    }
    .result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_start_context`].
pub unsafe fn rocprofiler_start_context(
    context_id: rocprofiler_context_id_t,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_start_context(context_id) }.result()
}
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
/// Thin wrapper over [`sys::rocprofiler_stop_context`].
pub unsafe fn rocprofiler_stop_context(
    context_id: rocprofiler_context_id_t,
) -> RocprofilerResult<()> {
    unsafe { sys::rocprofiler_stop_context(context_id) }.result()
}
