//! Adapted from AMP Verse lab_audio.rs (MIT); see third-party/amp-verse.
use crate::processing::Processing;
use std::{
    io::{Read, Write},
    path::Path,
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    time::Duration,
};
struct Process {
    child: Arc<Mutex<Child>>,
    done: Arc<AtomicBool>,
    watcher: Option<std::thread::JoinHandle<()>>,
}
impl Process {
    fn spawn(c: &mut Command, cancel: Arc<AtomicBool>) -> Result<Self, String> {
        let child = Arc::new(Mutex::new(c.stderr(Stdio::null()).spawn().map_err(
            |e| {
                format!(
                    "Could not launch {}: {e}",
                    c.get_program().to_string_lossy()
                )
            },
        )?));
        let done = Arc::new(AtomicBool::new(false));
        let w = child.clone();
        let d = done.clone();
        let watcher = std::thread::spawn(move || {
            while !d.load(Relaxed) {
                if cancel.load(Relaxed) {
                    if let Ok(mut c) = w.lock() {
                        let _ = c.kill();
                    }
                    break;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
        });
        Ok(Self {
            child,
            done,
            watcher: Some(watcher),
        })
    }
    fn wait(&self) -> Result<(), String> {
        loop {
            if let Some(s) = self
                .child
                .lock()
                .map_err(|_| "Lab process unavailable")?
                .try_wait()
                .map_err(|e| e.to_string())?
            {
                return if s.success() {
                    Ok(())
                } else {
                    Err("Lab audio processing failed or was canceled".into())
                };
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }
}
impl Drop for Process {
    fn drop(&mut self) {
        self.done.store(true, Relaxed);
        if let Ok(mut c) = self.child.lock() {
            let _ = c.kill();
            let _ = c.wait();
        }
        if let Some(w) = self.watcher.take() {
            let _ = w.join();
        }
    }
}
fn pcm(
    source: &Path,
    start: f64,
    length: f64,
    cancel: Arc<AtomicBool>,
) -> Result<Vec<f32>, String> {
    let mut c = crate::command("ffmpeg");
    c.args(["-nostdin", "-v", "error", "-ss"])
        .arg(start.to_string())
        .arg("-i")
        .arg(source)
        .arg("-t")
        .arg(length.to_string())
        .args(["-vn", "-ar", "44100", "-ac", "2", "-f", "f32le", "pipe:1"])
        .stdout(Stdio::piped())
        .stdin(Stdio::null());
    let p = Process::spawn(&mut c, cancel)?;
    let out = p
        .child
        .lock()
        .map_err(|_| "Decoder unavailable")?
        .stdout
        .take()
        .ok_or("Decoder pipe unavailable")?;
    let max = crate::stems::MAX_FRAMES * 8;
    let mut bytes = Vec::new();
    out.take((max + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > max || !bytes.len().is_multiple_of(8) {
        return Err("Lab decoder exceeded its bounded stereo window".into());
    }
    p.wait()?;
    let values: Vec<_> = bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|v| f32::from_le_bytes(*v))
        .collect();
    if values.iter().any(|v| !v.is_finite()) {
        return Err("Invalid Lab PCM".into());
    }
    Ok(values)
}
fn mix(parts: &[Vec<f32>; 4], levels: [f32; 4]) -> Result<Vec<f32>, String> {
    let n = parts[0].len();
    if parts
        .iter()
        .any(|p| p.len() != n || p.iter().any(|v| !v.is_finite()))
    {
        return Err("Invalid separated Lab audio".into());
    }
    Ok((0..n)
        .map(|i| (0..4).map(|s| parts[s][i] * (1. + levels[s])).sum())
        .collect())
}
pub(super) fn render(
    source: &Path,
    start: f64,
    length: f64,
    p: Processing,
    filter: &str,
    output: &Path,
    cancel: Arc<AtomicBool>,
) -> Result<(), String> {
    render_output(
        source,
        start,
        length,
        p,
        filter,
        RenderOutput {
            path: output,
            categories: None,
        },
        cancel,
    )
}
struct RenderOutput<'a> {
    path: &'a Path,
    categories: Option<&'a str>,
}
fn render_output(
    source: &Path,
    start: f64,
    length: f64,
    p: Processing,
    filter: &str,
    destination: RenderOutput<'_>,
    cancel: Arc<AtomicBool>,
) -> Result<(), String> {
    let output = destination.path;
    p.validate()?;
    if !start.is_finite() || start < 0. || !length.is_finite() || length <= 0. {
        return Err("Invalid Lab selection".into());
    }
    if output.exists() {
        return Err("Output exists; choose a new filename".into());
    }
    if p.stems_changed() && !crate::stems::configured() {
        return Err(
            "Reinstall MP3 Lab with its bundled stem runtime before rendering stem edits".into(),
        );
    }
    let pending = tempfile::Builder::new()
        .prefix("amp-lab-")
        .suffix(&format!(
            ".{}",
            output.extension().unwrap_or_default().to_string_lossy()
        ))
        .tempfile_in(output.parent().ok_or("Output folder unavailable")?)
        .map_err(|e| e.to_string())?;
    let mut c = crate::command("ffmpeg");
    c.args(["-nostdin", "-v", "error", "-y"]);
    if p.stems_changed() {
        c.args(["-f", "f32le", "-ar", "44100", "-ac", "2", "-i", "pipe:0"])
            .stdin(Stdio::piped());
    } else {
        c.arg("-ss")
            .arg(start.to_string())
            .arg("-i")
            .arg(source)
            .stdin(Stdio::null());
    }
    c.arg("-t")
        .arg(length.to_string())
        .args(["-vn", "-af"])
        .arg(filter)
        .args(["-ar", "48000", "-ac", "2"]);
    if output
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("mp3"))
    {
        c.args(["-c:a", "libmp3lame", "-b:a", "256k", "-id3v2_version", "3"]);
    } else {
        c.args(["-c:a", "pcm_s16le"]);
    }
    if output
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("mp3"))
        && let Some(categories) = destination.categories
    {
        c.arg("-metadata")
            .arg(format!("AMPVerseCategories={categories}"));
    }
    c.arg(pending.path()).stdout(Stdio::null());
    let encoder = Process::spawn(&mut c, cancel.clone())?;
    if p.stems_changed() {
        let mut pipe = encoder
            .child
            .lock()
            .map_err(|_| "Encoder unavailable")?
            .stdin
            .take()
            .ok_or("Encoder pipe unavailable")?;
        let total = (length * 44100.).round() as usize;
        let mut at = 0usize;
        let mut tail: Vec<f32> = Vec::new();
        let overlap = 22050;
        let hop = crate::stems::MAX_FRAMES - overlap;
        while at < total {
            if cancel.load(Relaxed) {
                return Err("Lab render canceled".into());
            }
            let frames = (total - at).min(crate::stems::MAX_FRAMES);
            let original = pcm(
                source,
                start + at as f64 / 44100.,
                frames as f64 / 44100.,
                cancel.clone(),
            )?;
            if original.is_empty() {
                break;
            }
            let decoded = original.len() / 2;
            let parts = crate::stems::separate(original, cancel.clone(), Duration::from_secs(60))?;
            let mut mixed = mix(&parts, p.stems)?;
            if mixed.len() != decoded * 2 {
                return Err("Stem output duration mismatch".into());
            }
            let blend = tail.len().min(mixed.len()) / 2;
            for f in 0..blend {
                let a = f as f32 / (blend.saturating_sub(1).max(1)) as f32;
                for ch in 0..2 {
                    let i = f * 2 + ch;
                    mixed[i] = tail[i] * (1. - a) + mixed[i] * a;
                }
            }
            let emit = if frames < crate::stems::MAX_FRAMES || decoded < frames {
                decoded
            } else {
                hop
            };
            tail = mixed[emit * 2..].to_vec();
            let bytes: Vec<u8> = mixed[..emit * 2]
                .iter()
                .flat_map(|v| v.to_le_bytes())
                .collect();
            pipe.write_all(&bytes).map_err(|e| e.to_string())?;
            at += emit;
            if decoded < frames {
                break;
            }
        }
        drop(pipe);
    }
    encoder.wait()?;
    if cancel.load(Relaxed) {
        return Err("Lab render canceled".into());
    }
    pending
        .persist_noclobber(output)
        .map_err(|e| e.error.to_string())?;
    Ok(())
}
