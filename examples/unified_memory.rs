//! Managed memory with prefetch and access advice.

use hiprc::hip::HipContext;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ctx = HipContext::new(0)?;
    let mut data = unsafe { ctx.alloc_unified::<f32>(1024, true)? };

    for (index, value) in data.as_mut_slice()?.iter_mut().enumerate() {
        *value = index as f32;
    }
    data.prefetch()?;
    data.advise(hiprc::hip::sys::hipMemoryAdvise::hipMemAdviseSetReadMostly)?;

    let stream = ctx.default_stream();
    stream.synchronize()?;
    println!("first values: {:?}", &data.as_slice()?[..4]);
    ctx.check_err()?;
    Ok(())
}
