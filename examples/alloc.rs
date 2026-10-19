//! Allocate device memory, copy to and from the host, and slice it.

use hiprc::hip::HipContext;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ctx = HipContext::new(0)?;
    println!("device {}: {}", ctx.ordinal(), ctx.device_name()?);

    let stream = ctx.default_stream();
    let host = vec![1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0];
    let device = stream.clone_htod(&host)?;

    let head = device.try_slice(..3).expect("head view");
    let head_host = stream.clone_dtoh(&head)?;
    println!("head: {head_host:?}");

    let zeros = stream.alloc_zeros::<u32>(8)?;
    println!("zeros: {:?}", stream.clone_dtoh(&zeros)?);

    let (free, total) = ctx.mem_get_info()?;
    println!("memory: {free} bytes free of {total}");
    ctx.check_err()?;
    Ok(())
}
