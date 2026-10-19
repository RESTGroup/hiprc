//! Maps Rust scalar types to their HIP/C++ kernel names.

/// Maps a Rust type to its corresponding name in HIP C++ source.
pub trait HipTypeName {
    const NAME: &'static str;
}

macro_rules! hip_type {
    ($rust_ty:ty, $hip_ty:expr) => {
        impl HipTypeName for $rust_ty {
            const NAME: &'static str = $hip_ty;
        }
    };
}

hip_type!(bool, "bool");
hip_type!(i8, "char");
hip_type!(i16, "short");
hip_type!(i32, "int");
hip_type!(i64, "long long");
hip_type!(isize, "intptr_t");
hip_type!(u8, "unsigned char");
hip_type!(u16, "unsigned short");
hip_type!(u32, "unsigned int");
hip_type!(u64, "unsigned long long");
hip_type!(usize, "size_t");
hip_type!(f32, "float");
hip_type!(f64, "double");
#[cfg(feature = "f16")]
hip_type!(half::f16, "__half");
#[cfg(feature = "f16")]
hip_type!(half::bf16, "__hip_bfloat16");

/// Marker for types with a stable device-side representation.
///
/// # Safety
///
/// Implementors must be plain-old-data: any bit pattern is valid and the
/// layout matches the corresponding kernel type.
pub unsafe trait DeviceRepr {}

macro_rules! device_repr {
    ($($ty:ty),* $(,)?) => {
        $(unsafe impl DeviceRepr for $ty {})*
    };
}

device_repr!(
    bool, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64,
);
#[cfg(feature = "f16")]
device_repr!(half::f16, half::bf16);
unsafe impl<T: DeviceRepr, const N: usize> DeviceRepr for [T; N] {}
