use std::{
    io::Read,
    path::Path,
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
pub fn run(mut cmd: Command, cancel: Arc<AtomicBool>) -> Result<(), String> {
    cmd.stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| e.to_string())?;
    let mut stderr = child.stderr.take().ok_or("Missing process diagnostics")?;
    let log = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let mut chunk = [0; 4096];
        while let Ok(n) = stderr.read(&mut chunk) {
            if n == 0 {
                break;
            }
            bytes.extend_from_slice(&chunk[..n]);
            if bytes.len() > 32768 {
                bytes.drain(..bytes.len() - 32768);
            }
        }
        String::from_utf8_lossy(&bytes).into_owned()
    });
    loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = log.join();
            return Err("Cancelled; no completed output published".into());
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                let text = log.join().unwrap_or_default();
                return if status.success() {
                    Ok(())
                } else {
                    Err(format!("Audio operation failed: {text}"))
                };
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(40)),
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = log.join();
                return Err(e.to_string());
            }
        }
    }
}
pub fn validate_audio(path: &Path) -> Result<(), String> {
    let d = crate::duration(path)?;
    if !d.is_finite() || d <= 0. {
        return Err("Output has no playable audio".into());
    }
    let out = crate::command("ffmpeg")
        .args(["-nostdin", "-v", "error", "-i"])
        .arg(path)
        .args(["-f", "null", "-"])
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err("Output audio decode failed".into());
    }
    Ok(())
}
pub fn write_new(path: &Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    f.write_all(bytes)
        .and_then(|_| f.sync_all())
        .map_err(|e| e.to_string())
}
