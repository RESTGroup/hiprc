//! Compile a kernel with hipRTC for the detected device architecture, then
//! load and launch it.

use hiprc::hip::{HipContext, LaunchConfig, PushKernelArg};

const SAXPY: &str = r#"
extern "C" __global__ void saxpy(float a, const float* x, float* y) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < 1024) {
        y[i] = a * x[i] + y[i];
    }
}
"#;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ctx = HipContext::new(0)?;
    let arch = hiprc::hiprtc::device_arch(&ctx)?;
    println!("compiling for {arch}");

    let object = hiprc::hiprtc::compile_for_device(&ctx, SAXPY, &["-std=c++17"])?;
    let module = ctx.load_module(object)?;
    let function = module.load_function("saxpy")?;

    let stream = ctx.default_stream();
    let x = stream.clone_htod(&vec![1.0f32; 1024])?;
    let mut y = stream.clone_htod(&vec![2.0f32; 1024])?;
    let a = 3.0f32;

    unsafe {
        stream
            .launch_builder(&function)
            .arg(&a)
            .arg(&x)
            .arg(&mut y)
            .launch(LaunchConfig::for_num_elems(1024))?
    };

    let result = stream.clone_dtoh(&y)?;
    println!("first values: {:?}", &result[..8]);
    ctx.check_err()?;
    Ok(())
}
