//! Overlap work on two streams and synchronize with events.

use hiprc::hip::HipContext;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ctx = HipContext::new(0)?;
    let a = ctx.new_stream()?;
    let b = ctx.new_stream()?;

    let left = a.clone_htod(&vec![1.0f32; 1 << 20])?;
    let right = b.clone_htod(&vec![2.0f32; 1 << 20])?;

    a.synchronize()?;
    b.synchronize()?;

    let done_a = a.record_event(Some(0))?;
    b.wait(&done_a)?;
    b.synchronize()?;

    println!("left: {}", left.len());
    println!("right: {}", right.len());
    println!(
        "elapsed: {:.3} ms",
        done_a.elapsed_ms(&b.record_event(Some(0))?)?
    );
    ctx.check_err()?;
    Ok(())
}
