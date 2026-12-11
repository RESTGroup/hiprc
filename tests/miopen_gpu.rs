#![cfg(feature = "miopen")]

//! GPU test for the `miopen` module: version query and a tensor descriptor.

#![allow(clippy::undocumented_unsafe_blocks)]

mod common;
use hiprc::miopen::result as rt;
use hiprc::miopen::sys;

#[test]
fn version_and_tensor_descriptor() {
    if common::require_devices(1) || common::require_lib("miopen") {
        return;
    }
    let mut handle = core::mem::MaybeUninit::uninit();
    unsafe {
        rt::miopenCreate(handle.as_mut_ptr()).expect("create");
    }
    let handle = unsafe { handle.assume_init() };

    let mut major = 0usize;
    let mut minor = 0usize;
    let mut patch = 0usize;
    unsafe {
        rt::miopenGetVersion(&mut major, &mut minor, &mut patch).expect("version");
    }
    // The version is informational only: the calls below are the real contract.
    // DTK ships MIOpen 2.18, where this same sequence works; a hard version
    // floor would reject a usable toolkit without testing anything.
    eprintln!("miopen version {major}.{minor}.{patch}");

    let mut desc = core::mem::MaybeUninit::uninit();
    unsafe {
        rt::miopenCreateTensorDescriptor(desc.as_mut_ptr()).expect("create tensor desc");
    }
    let desc = unsafe { desc.assume_init() };
    unsafe {
        rt::miopenSet4dTensorDescriptor(desc, sys::miopenDataType_t::miopenFloat, 1, 4, 8, 8)
            .expect("set 4d");
    }
    let mut dims = [0i32; 4];
    let mut strides = [0i32; 4];
    let mut dtype = sys::miopenDataType_t::miopenFloat;
    unsafe {
        rt::miopenGet4dTensorDescriptor(
            desc,
            &mut dtype,
            &mut dims[0],
            &mut dims[1],
            &mut dims[2],
            &mut dims[3],
            &mut strides[0],
            &mut strides[1],
            &mut strides[2],
            &mut strides[3],
        )
        .expect("get 4d");
    }
    assert_eq!(dims, [1, 4, 8, 8]);
    assert_eq!(dtype, sys::miopenDataType_t::miopenFloat);

    unsafe {
        rt::miopenDestroyTensorDescriptor(desc).expect("destroy desc");
        rt::miopenDestroy(handle).expect("destroy handle");
    }
}
