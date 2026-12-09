//! Forward complex FFT of a small signal.

use hiprc::hip::HipContext;
use hiprc::hipfft::{Complex32, FftDirection, HipFft, hipfftType};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ctx = HipContext::new(0)?;
    let stream = ctx.default_stream();
    let n = 16;

    let host: Vec<Complex32> = (0..n)
        .map(|i| Complex32::new((i as f32 * 0.5).sin(), 0.0))
        .collect();
    let fft = HipFft::plan_1d(n as i32, hipfftType::HIPFFT_C2C, 1, stream.clone())?;

    let mut input = stream.clone_htod(&host)?;
    let mut output = stream.alloc_zeros::<Complex32>(n)?;
    fft.exec_c2c(&mut input, &mut output, FftDirection::Forward)?;
    stream.synchronize()?;

    let spectrum = stream.clone_dtoh(&output)?;
    for (index, value) in spectrum.iter().take(5).enumerate() {
        println!("{index}: ({:.4}, {:.4})", value.x, value.y);
    }

    ctx.check_err()?;
    Ok(())
}
