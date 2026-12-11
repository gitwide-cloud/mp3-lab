//! Supervised client for the vendored AMP Verse worker (MIT). No installed AMP dependency.
use std::{
    io::{BufRead, BufReader, Read, Write},
    path::PathBuf,
    process::{Child, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
pub const MAX_FRAMES: usize = 485100;
static MODEL_JOB: Mutex<()> = Mutex::new(());
pub fn directory() -> PathBuf {
    std::env::var_os("MP3_LAB_STEM_RUNTIME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::current_exe()
                .unwrap_or_default()
                .parent()
                .unwrap_or(std::path::Path::new("."))
                .join("studio/stems")
        })
}
pub fn configured() -> bool {
    let d = directory();
    d.join("scnet.int8.onnx").is_file()
        && d.join(if cfg!(windows) {
            "amp-stem-worker.exe"
        } else {
            "amp-stem-worker"
        })
        .is_file()
}
struct Guard(
    Arc<Mutex<Child>>,
    Arc<AtomicBool>,
    Option<std::thread::JoinHandle<()>>,
);
impl Drop for Guard {
    fn drop(&mut self) {
        self.1.store(true, Ordering::Release);
        if let Ok(mut c) = self.0.lock() {
            let _ = c.kill();
            let _ = c.wait();
        }
        if let Some(t) = self.2.take() {
            let _ = t.join();
        }
    }
}
fn diagnostic(error: impl std::fmt::Display, cancel: &AtomicBool) -> String {
    if cancel.load(Ordering::Relaxed) {
        "Stem processing cancelled".into()
    } else {
        error.to_string()
    }
}
pub fn separate(
    audio: Vec<f32>,
    cancel: Arc<AtomicBool>,
    timeout: Duration,
) -> Result<[Vec<f32>; 4], String> {
    if cancel.load(Ordering::Relaxed) {
        return Err("Stem processing cancelled".into());
    }
    if audio.is_empty()
        || audio.len() % 2 != 0
        || audio.len() > MAX_FRAMES * 2
        || audio.iter().any(|v| !v.is_finite())
    {
        return Err("Invalid stem input".into());
    }
    let _serial = loop {
        match MODEL_JOB.try_lock() {
            Ok(guard) => break guard,
            Err(std::sync::TryLockError::WouldBlock) => {
                if cancel.load(Ordering::Relaxed) {
                    return Err("Cancelled while waiting for stem worker".into());
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(_) => return Err("Stem worker lock unavailable".into()),
        }
    };
    let d = directory();
    let mut command = std::process::Command::new(d.join(if cfg!(windows) {
        "amp-stem-worker.exe"
    } else {
        "amp-stem-worker"
    }));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    command
        .args(["--model"])
        .arg(d.join("scnet.int8.onnx"))
        .args([
            "--provider",
            "cpu",
            "--memory-mib",
            "3072",
            "--requests",
            "1",
        ])
        .env(
            "ORT_DYLIB_PATH",
            d.join(if cfg!(windows) {
                "onnxruntime.dll"
            } else {
                "libonnxruntime.so"
            }),
        )
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = command
        .spawn()
        .map_err(|e| format!("Stem worker unavailable: {e}"))?;
    let mut input = child.stdin.take().ok_or("Stem input missing")?;
    let output = child.stdout.take().ok_or("Stem output missing")?;
    let child = Arc::new(Mutex::new(child));
    let done = Arc::new(AtomicBool::new(false));
    let c = child.clone();
    let finished = done.clone();
    let token = cancel.clone();
    let begin = Instant::now();
    let watcher = std::thread::spawn(move || {
        while !finished.load(Ordering::Acquire) {
            if token.load(Ordering::Relaxed) || begin.elapsed() > timeout {
                if let Ok(mut p) = c.lock() {
                    let _ = p.kill();
                }
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    });
    let _guard = Guard(child, done, Some(watcher));
    let frames = audio.len() / 2;
    let header = serde_json::json!({"version":1,"request_id":"lab","frames":frames,"sample_rate":44100,"channels":2});
    writeln!(input, "{header}").map_err(|e| diagnostic(e, &cancel))?;
    for chunk in audio.chunks(8192) {
        let bytes: Vec<_> = chunk.iter().flat_map(|f| f.to_le_bytes()).collect();
        input
            .write_all(&bytes)
            .map_err(|e| diagnostic(e, &cancel))?;
    }
    drop(input);
    let mut reader = BufReader::new(output);
    let mut line = Vec::new();
    reader
        .by_ref()
        .take(4097)
        .read_until(b'\n', &mut line)
        .map_err(|e| diagnostic(e, &cancel))?;
    if line.len() > 4096 || !line.ends_with(b"\n") {
        if cancel.load(Ordering::Relaxed) {
            return Err("Stem processing cancelled".into());
        }
        return Err("Stem worker failed, timed out or exceeded its memory budget".into());
    }
    let h: serde_json::Value = serde_json::from_slice(&line).map_err(|e| diagnostic(e, &cancel))?;
    if h["request_id"] != "lab"
        || h["frames"].as_u64() != Some(frames as u64)
        || h["parts"] != serde_json::json!(["vocals", "drums", "bass", "other"])
    {
        return Err("Stem response mismatch".into());
    }
    let mut parts: [Vec<f32>; 4] = std::array::from_fn(|_| Vec::with_capacity(frames * 2));
    for part in &mut parts {
        let mut bytes = vec![0u8; frames * 8];
        reader
            .read_exact(&mut bytes)
            .map_err(|e| diagnostic(e, &cancel))?;
        for b in bytes.chunks_exact(4) {
            let v = f32::from_le_bytes(b.try_into().unwrap());
            if !v.is_finite() {
                return Err("Invalid separated audio".into());
            }
            part.push(v);
        }
    }
    if cancel.load(Ordering::Relaxed) {
        return Err("Stem render cancelled".into());
    }
    Ok(parts)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires bundled native stem runtime"]
    fn actual_model_reconstructs_source() {
        let pcm: Vec<f32> = (0..44100)
            .flat_map(|i| {
                let f = (i as f32 * 440. * std::f32::consts::TAU / 44100.).sin() * 0.1;
                [f, f]
            })
            .collect();
        let parts = separate(
            pcm.clone(),
            Arc::new(AtomicBool::new(false)),
            Duration::from_secs(120),
        )
        .unwrap();
        let energy: f64 = parts[..3]
            .iter()
            .flat_map(|p| p.iter())
            .map(|v| (*v as f64).powi(2))
            .sum();
        assert!(
            energy > 1e-10,
            "Model must produce actual estimated components"
        );
        for i in 0..pcm.len() {
            assert!((parts.iter().map(|p| p[i]).sum::<f32>() - pcm[i]).abs() < 1e-5);
        }
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("source.wav");
        let output = dir.path().join("no-vocals.mp3");
        assert!(
            crate::command("ffmpeg")
                .args([
                    "-v",
                    "error",
                    "-f",
                    "lavfi",
                    "-i",
                    "sine=frequency=440:duration=1"
                ])
                .arg(&source)
                .status()
                .unwrap()
                .success()
        );
        let original = std::fs::read(&source).unwrap();
        crate::audio::render(
            &source,
            0.,
            1.,
            crate::processing::Processing {
                stems: [-1., 0., 0., 0.],
                ..Default::default()
            },
            "alimiter=limit=0.95:level=0",
            &output,
            Arc::new(AtomicBool::new(false)),
        )
        .unwrap();
        crate::jobs::validate_audio(&output).unwrap();
        assert!((crate::duration(&output).unwrap() - 1.).abs() < 0.1);
        assert_eq!(original, std::fs::read(source).unwrap());
        let cancel = Arc::new(AtomicBool::new(false));
        let token = cancel.clone();
        let begin = Instant::now();
        let trigger = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(10));
            token.store(true, Ordering::Relaxed);
        });
        let error = separate(pcm, cancel, Duration::from_secs(120)).unwrap_err();
        trigger.join().unwrap();
        assert!(error.to_ascii_lowercase().contains("cancel"), "{error}");
        assert!(begin.elapsed() < Duration::from_secs(10));
    }
}
