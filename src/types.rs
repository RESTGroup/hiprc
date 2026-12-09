//! Defines complex types and maps Rust scalar types to their HIP/C++ kernel
//! names.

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

/// A 32-bit complex number, laid out like HIP's `float2`.
///
/// `x` is the real part and `y` is the imaginary part. The type is
/// `#[repr(C, align(8))]`, matching `hipfftComplex` and `hipComplex`.
#[repr(C, align(8))]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex32 {
    /// Real part.
    pub x: f32,
    /// Imaginary part.
    pub y: f32,
}

impl Complex32 {
    /// Creates a complex number from its real and imaginary parts.
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    /// The real part.
    pub const fn re(self) -> f32 {
        self.x
    }

    /// The imaginary part.
    pub const fn im(self) -> f32 {
        self.y
    }
}

impl From<[f32; 2]> for Complex32 {
    fn from([x, y]: [f32; 2]) -> Self {
        Self { x, y }
    }
}

impl From<(f32, f32)> for Complex32 {
    fn from((x, y): (f32, f32)) -> Self {
        Self { x, y }
    }
}

impl From<Complex32> for [f32; 2] {
    fn from(value: Complex32) -> Self {
        [value.x, value.y]
    }
}

/// A 64-bit complex number, laid out like HIP's `double2`.
///
/// `x` is the real part and `y` is the imaginary part. The type is
/// `#[repr(C, align(16))]`, matching `hipfftDoubleComplex` and
/// `hipDoubleComplex`.
#[repr(C, align(16))]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex64 {
    /// Real part.
    pub x: f64,
    /// Imaginary part.
    pub y: f64,
}

impl Complex64 {
    /// Creates a complex number from its real and imaginary parts.
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// The real part.
    pub const fn re(self) -> f64 {
        self.x
    }

    /// The imaginary part.
    pub const fn im(self) -> f64 {
        self.y
    }
}

impl From<[f64; 2]> for Complex64 {
    fn from([x, y]: [f64; 2]) -> Self {
        Self { x, y }
    }
}

impl From<(f64, f64)> for Complex64 {
    fn from((x, y): (f64, f64)) -> Self {
        Self { x, y }
    }
}

impl From<Complex64> for [f64; 2] {
    fn from(value: Complex64) -> Self {
        [value.x, value.y]
    }
}

impl From<Complex32> for Complex64 {
    fn from(value: Complex32) -> Self {
        Self {
            x: value.x as f64,
            y: value.y as f64,
        }
    }
}

unsafe impl DeviceRepr for Complex32 {}
unsafe impl DeviceRepr for Complex64 {}

#[cfg(feature = "hip")]
unsafe impl crate::hip::safe::ValidAsZeroBits for Complex32 {}
#[cfg(feature = "hip")]
unsafe impl crate::hip::safe::ValidAsZeroBits for Complex64 {}

const _: () = assert!(core::mem::size_of::<Complex32>() == 8);
const _: () = assert!(core::mem::align_of::<Complex32>() == 8);
const _: () = assert!(core::mem::size_of::<Complex64>() == 16);
const _: () = assert!(core::mem::align_of::<Complex64>() == 16);
