#![cfg(feature = "rocprofiler")]

//! CPU tests for the `rocprofiler` module: version, context lifecycle, and
//! agent enumeration (no HIP device required).

#![allow(clippy::undocumented_unsafe_blocks)]

use core::sync::atomic::{AtomicUsize, Ordering};
use hiprc::rocprofiler::result as rt;
use hiprc::rocprofiler::sys;

#[test]
fn version_and_context_lifecycle() {
    let mut major = 0u32;
    let mut minor = 0u32;
    let mut patch = 0u32;
    unsafe {
        rt::rocprofiler_get_version(&mut major, &mut minor, &mut patch).expect("version");
    }
    assert!(
        (major, minor) >= (1, 0),
        "rocprofiler-sdk {major}.{minor}.{patch}"
    );

    // Context creation needs the SDK to run in tool mode (its launcher
    // environment); in a plain process the configuration is locked. The
    // passive queries below still exercise the bound surface.
    let mut context = core::mem::MaybeUninit::uninit();
    let created = unsafe { rt::rocprofiler_create_context(context.as_mut_ptr()) };
    if let Err(error) = created {
        println!("skip: context creation unavailable: {error}");
        return;
    }
    let context = unsafe { context.assume_init() };

    let mut valid = 0i32;
    unsafe {
        rt::rocprofiler_context_is_valid(context, &mut valid).expect("valid query");
    }
    // A context with no services configured is valid but idle.
    assert_eq!(valid, 1, "fresh context should be valid");
}

#[test]
fn agent_enumeration_counts_gpu_agents() {
    static GPU_AGENTS: AtomicUsize = AtomicUsize::new(0);
    unsafe extern "C" fn callback(
        _version: sys::rocprofiler_agent_version_t,
        agents: *mut *const core::ffi::c_void,
        num_agents: usize,
        _user_data: *mut core::ffi::c_void,
    ) -> sys::rocprofiler_status_t {
        for index in 0..num_agents {
            let agent = unsafe { *agents.add(index) } as *const sys::rocprofiler_agent_t;
            let agent = unsafe { &*agent };
            if agent.type_ == sys::rocprofiler_agent_type_t::ROCPROFILER_AGENT_TYPE_GPU {
                GPU_AGENTS.fetch_add(1, Ordering::SeqCst);
            }
        }
        sys::rocprofiler_status_t::ROCPROFILER_STATUS_SUCCESS
    }

    unsafe {
        rt::rocprofiler_query_available_agents(
            sys::rocprofiler_agent_version_t::ROCPROFILER_AGENT_INFO_VERSION_0,
            Some(callback),
            size_of::<sys::rocprofiler_agent_t>(),
            core::ptr::null_mut(),
        )
        .expect("query agents");
    }
    let found = GPU_AGENTS.load(Ordering::SeqCst);
    // The machine has two gfx1201 devices.
    assert!(found >= 1, "expected at least one GPU agent, found {found}");
}
