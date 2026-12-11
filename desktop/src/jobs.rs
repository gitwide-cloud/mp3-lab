use std::{
    io::Read,
    path::Path,
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
fn terminate(child: &mut std::process::Child) {
    #[cfg(windows)]
    {
        let mut command = crate::command("taskkill");
        let _ = command
            .args(["/PID", &child.id().to_string(), "/T", "/F"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(unix)]
    unsafe {
        libc::kill(-(child.id() as i32), libc::SIGKILL);
    }
    let _ = child.kill();
    let _ = child.wait();
}
pub fn run(mut cmd: Command, cancel: Arc<AtomicBool>) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    cmd.stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| e.to_string())?;
    let mut stderr = child.stderr.take().ok_or("Missing process diagnostics")?;
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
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
        let _ = tx.send(String::from_utf8_lossy(&bytes).into_owned());
    });
    loop {
        if cancel.load(Ordering::Relaxed) {
            terminate(&mut child);
            let _ = rx.recv_timeout(std::time::Duration::from_secs(2));
            return Err("Cancelled; no completed output published".into());
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                let text = rx
                    .recv_timeout(std::time::Duration::from_secs(2))
                    .unwrap_or_default();
                return if status.success() {
                    Ok(())
                } else {
                    Err(format!("Audio operation failed: {text}"))
                };
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(40)),
            Err(e) => {
                terminate(&mut child);
                return Err(e.to_string());
            }
        }
    }
}
pub fn publish(source: &Path, destination: &Path) -> Result<(), String> {
    // Prefer atomic, exclusive publication. FAT/exFAT also support the exclusive-copy fallback.
    if std::fs::hard_link(source, destination).is_ok() {
        return Ok(());
    }
    let mut out = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)
        .map_err(|e| e.to_string())?;
    let result = std::fs::File::open(source)
        .and_then(|mut input| std::io::copy(&mut input, &mut out))
        .and_then(|_| out.sync_all());
    drop(out);
    if let Err(e) = result {
        let _ = std::fs::remove_file(destination);
        return Err(e.to_string());
    }
    Ok(())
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
