#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(improper_ctypes)]
#[doc = r" Newest ROCm version these bindings were generated from."]
pub const BINDINGS_ROCM_VERSION: &str = "10.2.0";
#[doc = r" ROCm header snapshots these bindings were generated from."]
pub const BINDINGS_ROCM_VERSIONS: &str = "6.4.4, 7.0.2, 7.2.4, 7.14.0, 10.0.0, 10.1.0, 10.2.0";
#[doc = r" Header these bindings were generated from."]
pub const BINDINGS_HEADER: &str = "roctracer/roctx.h";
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
pub type roctx_range_id_t = u64;
pub unsafe fn roctxMarkA(message: *const ::std::os::raw::c_char) {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*const ::std::os::raw::c_char);
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("roctxMarkA") });
        unsafe { _f(message) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn roctxMarkA(message: *const ::std::os::raw::c_char);
        }
        unsafe { roctxMarkA(message) }
    }
}
pub unsafe fn roctxRangePop() -> ::std::os::raw::c_int {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn() -> ::std::os::raw::c_int;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("roctxRangePop") });
        unsafe { _f() }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn roctxRangePop() -> ::std::os::raw::c_int;
        }
        unsafe { roctxRangePop() }
    }
}
pub unsafe fn roctxRangePushA(message: *const ::std::os::raw::c_char) -> ::std::os::raw::c_int {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*const ::std::os::raw::c_char) -> ::std::os::raw::c_int;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("roctxRangePushA") });
        unsafe { _f(message) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn roctxRangePushA(message: *const ::std::os::raw::c_char) -> ::std::os::raw::c_int;
        }
        unsafe { roctxRangePushA(message) }
    }
}
pub unsafe fn roctxRangeStartA(message: *const ::std::os::raw::c_char) -> roctx_range_id_t {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(*const ::std::os::raw::c_char) -> roctx_range_id_t;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("roctxRangeStartA") });
        unsafe { _f(message) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn roctxRangeStartA(message: *const ::std::os::raw::c_char) -> roctx_range_id_t;
        }
        unsafe { roctxRangeStartA(message) }
    }
}
pub unsafe fn roctxRangeStop(id: roctx_range_id_t) {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn(roctx_range_id_t);
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("roctxRangeStop") });
        unsafe { _f(id) }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn roctxRangeStop(id: roctx_range_id_t);
        }
        unsafe { roctxRangeStop(id) }
    }
}
pub unsafe fn roctx_version_major() -> u32 {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn() -> u32;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("roctx_version_major") });
        unsafe { _f() }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn roctx_version_major() -> u32;
        }
        unsafe { roctx_version_major() }
    }
}
pub unsafe fn roctx_version_minor() -> u32 {
    #[cfg(feature = "dynamic-loading")]
    {
        type _F = unsafe extern "C" fn() -> u32;
        static _S: OnceLock<_F> = OnceLock::new();
        let _f = _S.get_or_init(|| unsafe { load::<_F>("roctx_version_minor") });
        unsafe { _f() }
    }
    #[cfg(not(feature = "dynamic-loading"))]
    {
        unsafe extern "C" {
            fn roctx_version_minor() -> u32;
        }
        unsafe { roctx_version_minor() }
    }
}
#[cfg(feature = "dynamic-loading")]
pub unsafe fn is_lib_present() -> bool {
    let choices = crate::get_lib_name_candidates("roctx64", &["libroctx64.so.4", "libroctx64.so"]);
    choices
        .iter()
        .any(|choice| ::libloading::Library::new(choice).is_ok())
}
#[cfg(feature = "dynamic-loading")]
pub unsafe fn lib() -> &'static ::libloading::Library {
    static LIB: OnceLock<::libloading::Library> = OnceLock::new();
    LIB.get_or_init(|| {
        let choices =
            crate::get_lib_name_candidates("roctx64", &["libroctx64.so.4", "libroctx64.so"]);
        for choice in choices.iter() {
            if let Ok(lib) = ::libloading::Library::new(choice) {
                return lib;
            }
        }
        crate::panic_no_lib_found("roctx64", &choices);
    })
}
