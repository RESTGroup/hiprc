//! [HipBlasLt] wraps [hipBLASLt](https://rocm.docs.amd.com/projects/hipBLASLt/en/latest/) via:
//!
//! 1. Instantiate a [`HipBlasLt`] handle with [`HipBlasLt::new`].
//! 2. Execute a matmul with [`Matmul::matmul`].
//!
//! All APIs work with [`crate::hip::DevicePtr`] and
//! [`crate::hip::DevicePtrMut`], so they accept [`crate::hip::HipSlice`],
//! [`crate::hip::HipView`], and [`crate::hip::HipViewMut`].
//!
//! Each handle owns a workspace buffer; there is no plan or algorithm cache.
//! hipBLASLt takes the stream per matmul call and has no set-stream entry
//! point, so the stream is fixed when the handle is created.

pub mod result;
pub mod safe;
#[allow(warnings)]
#[rustfmt::skip]
pub mod sys;

pub use safe::*;
