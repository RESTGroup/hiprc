#![cfg(feature = "hipfft")]

//! GPU tests for the hipFFT module. They skip when no device is present;
//! run with `cargo test -- --test-threads=1` on a machine with HIP devices.

mod common;
use core::ffi::c_void;
use hiprc::hip::HipContext;
use hiprc::hipfft::result;
use hiprc::hipfft::{Complex32, Complex64, FftDirection, HipFft, hipfftType, sys};

fn dft(input: &[Complex64]) -> Vec<Complex64> {
    let n = input.len();
    let mut output = vec![Complex64::default(); n];
    for (k, slot) in output.iter_mut().enumerate() {
        let mut sum = Complex64::default();
        for (i, value) in input.iter().enumerate() {
            let angle = -2.0 * std::f64::consts::PI * (i * k) as f64 / n as f64;
            let twiddle = Complex64::new(angle.cos(), angle.sin());
            sum.x += value.x * twiddle.x - value.y * twiddle.y;
            sum.y += value.x * twiddle.y + value.y * twiddle.x;
        }
        *slot = sum;
    }
    output
}

fn assert_complex_close(found: Complex32, expected: Complex64, tolerance: f32, context: &str) {
    assert!(
        (found.x - expected.x as f32).abs() <= tolerance,
        "{context}: real {} vs {}",
        found.x,
        expected.x
    );
    assert!(
        (found.y - expected.y as f32).abs() <= tolerance,
        "{context}: imag {} vs {}",
        found.y,
        expected.y
    );
}

#[test]
fn c2c_forward_matches_naive_dft() {
    if common::require_devices(1) || common::require_lib("hipfft") {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let n = 16;

    let host: Vec<Complex32> = (0..n)
        .map(|i| Complex32::new(i as f32 - 7.0, 0.25 * i as f32))
        .collect();
    let fft = HipFft::plan_1d(n as i32, hipfftType::HIPFFT_C2C, 1, stream.clone()).expect("plan");

    let mut input = stream.clone_htod(&host).expect("input");
    let mut output = stream.alloc_zeros::<Complex32>(n).expect("output");
    fft.exec_c2c(&mut input, &mut output, FftDirection::Forward)
        .expect("exec");
    stream.synchronize().expect("synchronize");

    let found = stream.clone_dtoh(&output).expect("dtoh");
    let expected = dft(&host
        .iter()
        .copied()
        .map(Complex64::from)
        .collect::<Vec<_>>());
    for (index, (found, expected)) in found.iter().zip(expected.iter()).enumerate() {
        assert_complex_close(*found, *expected, 1e-3, &format!("index {index}"));
    }

    drop(fft);
    ctx.check_err().expect("deferred errors");
}

#[test]
fn c2c_roundtrip() {
    if common::require_devices(1) || common::require_lib("hipfft") {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let n = 16;

    let host: Vec<Complex32> = (0..n)
        .map(|i| Complex32::new(i as f32 * 0.5 - 3.0, 1.0 - i as f32 * 0.25))
        .collect();
    let fft = HipFft::plan_1d(n as i32, hipfftType::HIPFFT_C2C, 1, stream.clone()).expect("plan");

    let mut input = stream.clone_htod(&host).expect("input");
    let mut frequency = stream.alloc_zeros::<Complex32>(n).expect("frequency");
    let mut output = stream.alloc_zeros::<Complex32>(n).expect("output");
    fft.exec_c2c(&mut input, &mut frequency, FftDirection::Forward)
        .expect("forward");
    fft.exec_c2c(&mut frequency, &mut output, FftDirection::Inverse)
        .expect("inverse");
    stream.synchronize().expect("synchronize");

    let found = stream.clone_dtoh(&output).expect("dtoh");
    let scale = n as f32;
    for (index, (found, input)) in found.iter().zip(host.iter()).enumerate() {
        assert_complex_close(
            *found,
            Complex64::new(input.x as f64 * scale as f64, input.y as f64 * scale as f64),
            1e-2,
            &format!("index {index}"),
        );
    }

    drop(fft);
    ctx.check_err().expect("deferred errors");
}

#[test]
fn r2c_c2r_roundtrip() {
    if common::require_devices(1) || common::require_lib("hipfft") {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let n = 16;
    let n_complex = n / 2 + 1;

    let host: Vec<f32> = (0..n).map(|i| i as f32 + 1.0).collect();
    let r2c = HipFft::plan_1d(n as i32, hipfftType::HIPFFT_R2C, 1, stream.clone()).expect("r2c");
    let c2r = HipFft::plan_1d(n as i32, hipfftType::HIPFFT_C2R, 1, stream.clone()).expect("c2r");

    let input = stream.clone_htod(&host).expect("input");
    let mut frequency = stream
        .alloc_zeros::<Complex32>(n_complex)
        .expect("frequency");
    let mut output = stream.alloc_zeros::<f32>(n).expect("output");
    r2c.exec_r2c(&input, &mut frequency).expect("r2c");
    c2r.exec_c2r(&mut frequency, &mut output).expect("c2r");
    stream.synchronize().expect("synchronize");

    let found = stream.clone_dtoh(&output).expect("dtoh");
    let scale = n as f32;
    for (index, (found, input)) in found.iter().zip(host.iter()).enumerate() {
        assert!(
            (found - input * scale).abs() <= 1e-2,
            "index {index}: {found} vs {}",
            input * scale
        );
    }

    drop(r2c);
    drop(c2r);
    ctx.check_err().expect("deferred errors");
}

#[test]
fn plan_many_batched() {
    if common::require_devices(1) || common::require_lib("hipfft") {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let n = 8;
    let batch = 2;

    let host: Vec<Complex32> = (0..n * batch)
        .map(|i| Complex32::new((i % n) as f32 - 3.0, (i / n) as f32 + 0.5))
        .collect();
    let dims = [n as i32];
    let embed = [n as i32];
    let fft = HipFft::plan_many(
        &dims,
        Some(&embed),
        1,
        n as i32,
        Some(&embed),
        1,
        n as i32,
        hipfftType::HIPFFT_C2C,
        batch as i32,
        stream.clone(),
    )
    .expect("plan");

    let mut input = stream.clone_htod(&host).expect("input");
    let mut output = stream.alloc_zeros::<Complex32>(n * batch).expect("output");
    fft.exec_c2c(&mut input, &mut output, FftDirection::Forward)
        .expect("exec");
    stream.synchronize().expect("synchronize");

    let found = stream.clone_dtoh(&output).expect("dtoh");
    for transform in 0..batch {
        let start = transform * n;
        let expected = dft(&host[start..start + n]
            .iter()
            .copied()
            .map(Complex64::from)
            .collect::<Vec<_>>());
        for (index, expected) in expected.iter().enumerate() {
            assert_complex_close(
                found[start + index],
                *expected,
                1e-3,
                &format!("batch {transform} index {index}"),
            );
        }
    }

    drop(fft);
    ctx.check_err().expect("deferred errors");
}

#[test]
fn z2z_f64_matches_naive_dft() {
    if common::require_devices(1) || common::require_lib("hipfft") {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let n = 8;

    let host: Vec<Complex64> = (0..n)
        .map(|i| Complex64::new(i as f64 - 3.5, 0.125 * i as f64))
        .collect();
    let fft = HipFft::plan_1d(n as i32, hipfftType::HIPFFT_Z2Z, 1, stream.clone()).expect("plan");

    let mut input = stream.clone_htod(&host).expect("input");
    let mut output = stream.alloc_zeros::<Complex64>(n).expect("output");
    fft.exec_z2z(&mut input, &mut output, FftDirection::Forward)
        .expect("exec");
    stream.synchronize().expect("synchronize");

    let found = stream.clone_dtoh(&output).expect("dtoh");
    let expected = dft(&host);
    for (index, (found, expected)) in found.iter().zip(expected.iter()).enumerate() {
        assert!(
            (found.x - expected.x).abs() <= 1e-10,
            "index {index}: real {} vs {}",
            found.x,
            expected.x
        );
        assert!(
            (found.y - expected.y).abs() <= 1e-10,
            "index {index}: imag {} vs {}",
            found.y,
            expected.y
        );
    }

    drop(fft);
    ctx.check_err().expect("deferred errors");
}

#[test]
fn xt_descriptor_malloc_exec_free() {
    if common::require_devices(1) || common::require_lib("hipfft") {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    let devices = HipContext::device_count().expect("device count");
    if devices < 2 {
        eprintln!("skipping Xt descriptor test: {devices} device(s)");
        return;
    }

    let n = 8i64;
    let batch = 2i64;
    let plan = result::create().expect("plan");
    let mut gpus = [0i32, 1i32];
    unsafe { result::xt_set_gpus(plan, gpus.len() as i32, gpus.as_mut_ptr()) }.expect("set gpus");

    let mut dims = [n];
    let mut embed = [n];
    let _ = unsafe {
        result::xt_make_plan_many(
            plan,
            1,
            dims.as_mut_ptr(),
            embed.as_mut_ptr(),
            1,
            n,
            sys::hipDataType::HIP_C_32F,
            embed.as_mut_ptr(),
            1,
            n,
            sys::hipDataType::HIP_C_32F,
            batch,
            sys::hipDataType::HIP_C_32F,
        )
    }
    .expect("xt make plan");

    let input_desc =
        unsafe { result::xt_malloc(plan, sys::hipfftXtSubFormat::HIPFFT_XT_FORMAT_INPUT) }
            .expect("input descriptor");
    let output_desc =
        unsafe { result::xt_malloc(plan, sys::hipfftXtSubFormat::HIPFFT_XT_FORMAT_OUTPUT) }
            .expect("output descriptor");

    let host: Vec<Complex32> = (0..(n * batch) as usize)
        .map(|i| Complex32::new(i as f32 + 1.0, 0.0))
        .collect();
    unsafe {
        result::xt_memcpy(
            plan,
            input_desc as *mut c_void,
            host.as_ptr() as *mut c_void,
            sys::hipfftXtCopyType::HIPFFT_COPY_HOST_TO_DEVICE,
        )
    }
    .expect("host to device");
    unsafe { result::xt_exec_descriptor_c2c(plan, input_desc, output_desc, sys::HIPFFT_FORWARD) }
        .expect("xt exec");

    let mut found = vec![Complex32::default(); (n * batch) as usize];
    unsafe {
        result::xt_memcpy(
            plan,
            found.as_mut_ptr() as *mut c_void,
            output_desc as *mut c_void,
            sys::hipfftXtCopyType::HIPFFT_COPY_DEVICE_TO_HOST,
        )
    }
    .expect("device to host");

    for transform in 0..batch as usize {
        let start = transform * n as usize;
        let expected = dft(&host[start..start + n as usize]
            .iter()
            .copied()
            .map(Complex64::from)
            .collect::<Vec<_>>());
        for (index, expected) in expected.iter().enumerate() {
            assert_complex_close(
                found[start + index],
                *expected,
                1e-3,
                &format!("batch {transform} index {index}"),
            );
        }
    }

    unsafe { result::xt_free(input_desc) }.expect("free input descriptor");
    unsafe { result::xt_free(output_desc) }.expect("free output descriptor");
    unsafe { result::destroy(plan) }.expect("destroy plan");
    ctx.check_err().expect("deferred errors");
}

#[test]
fn version_and_error_codes() {
    if common::require_devices(1) || common::require_lib("hipfft") {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    let version = result::get_version().expect("version");
    assert!(version > 0, "version must be positive, got {version}");

    let major = result::get_property(sys::hipfftLibraryPropertyType::HIPFFT_MAJOR_VERSION)
        .expect("major version");
    assert!(major >= 1, "major version must be positive, got {major}");

    // DTK 26.04-rc4 hangs in hipfftMakePlan1d when nx == 0: instead of
    // returning HIPFFT_INVALID_SIZE it blocks in the driver (kfd_wait_on_events)
    // waiting on an event that never fires, wedging the calling process. Plan a
    // real transform instead; a valid plan still exercises plan creation and the
    // workspace-size out-parameter. Application code should likewise guard
    // nx > 0 (and ny/nz) before calling hipfftMakePlanNd on DTK.
    let plan = result::create().expect("plan");
    let _work_size = unsafe { result::make_plan_1d(plan, 64, hipfftType::HIPFFT_C2C, 1) }
        .expect("64-point plan must be accepted");
    unsafe { result::destroy(plan) }.expect("destroy plan");

    // Error formatting is checked without driving the library into the broken
    // zero-size path: build the error value from the status code directly.
    let error = result::HipfftError::from(sys::hipfftResult::HIPFFT_INVALID_SIZE);
    assert_eq!(error.code(), sys::hipfftResult::HIPFFT_INVALID_SIZE);
    assert!(!error.description().is_empty());
    assert!(format!("{error:?}").contains("HIPFFT_INVALID_SIZE"));

    ctx.check_err().expect("deferred errors");
}
