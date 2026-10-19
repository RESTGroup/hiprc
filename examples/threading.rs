//! Share a context across threads; each thread binds the device itself.

use hiprc::hip::HipContext;
use std::sync::Arc;
use std::thread;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ctx = Arc::new(HipContext::new(0)?);
    let mut handles = Vec::new();

    for id in 0..4 {
        let ctx = ctx.clone();
        handles.push(thread::spawn(move || -> Result<usize, String> {
            ctx.bind_to_thread().map_err(|e| e.to_string())?;
            let stream = ctx.default_stream();
            let data = stream
                .clone_htod(&vec![id as f32; 1024])
                .map_err(|e| e.to_string())?;
            let host = stream.clone_dtoh(&data).map_err(|e| e.to_string())?;
            assert!(host.iter().all(|v| *v == id as f32));
            Ok(host.len())
        }));
    }

    for handle in handles {
        println!("thread copied {} elements", handle.join().unwrap()?);
    }
    ctx.check_err()?;
    Ok(())
}
