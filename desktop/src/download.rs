//! Integrated download workspace. Direct-file behavior follows AMP Downloader's DirectAudio.
use crate::egui;
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc,
    },
};
#[derive(Default)]
pub struct Downloader {
    url: String,
    status: String,
    job: Option<mpsc::Receiver<Result<PathBuf, String>>>,
    cancel: Option<Arc<AtomicBool>>,
    progress: Arc<AtomicU64>,
    completed: Option<PathBuf>,
}
impl Downloader {
    pub fn cancel(&mut self) {
        if let Some(c) = self.cancel.take() {
            c.store(true, Ordering::Relaxed);
        }
    }
    pub fn show(&mut self, ui: &mut egui::Ui) -> Option<PathBuf> {
        ui.heading("Downloader");
        ui.label("Download audio you have permission to use. Completed downloads can open directly in the editor.");
        ui.label("Direct audio links and supported web pages. One item per job; protected/DRM media is unsupported.");
        if let Some(rx) = &self.job {
            match rx.try_recv() {
                Ok(r) => {
                    self.job = None;
                    self.cancel = None;
                    match r {
                        Ok(p) => {
                            self.status = format!("Downloaded and verified {}", p.display());
                            self.completed = Some(p);
                        }
                        Err(e) => self.status = e,
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.job = None;
                    self.status = "Download interrupted".into();
                }
                Err(_) => ui
                    .ctx()
                    .request_repaint_after(std::time::Duration::from_millis(100)),
            }
        }
        ui.add(
            egui::TextEdit::singleline(&mut self.url)
                .hint_text("https://…")
                .desired_width(f32::INFINITY),
        );
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(self.job.is_none(), egui::Button::new("Download MP3…"))
                .clicked()
            {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name("MP3 Lab Download.mp3")
                    .save_file()
                {
                    let url = self.url.trim().to_string();
                    let token = Arc::new(AtomicBool::new(false));
                    self.cancel = Some(token.clone());
                    let progress = self.progress.clone();
                    progress.store(0, Ordering::Relaxed);
                    let (tx, rx) = mpsc::channel();
                    self.job = Some(rx);
                    self.status = "Downloading…".into();
                    std::thread::spawn(move || {
                        let r = fetch(&url, &path, token, progress).map(|_| path);
                        let _ = tx.send(r);
                    });
                }
            }
            if ui.button("Cancel").clicked() {
                self.cancel();
            }
        });
        ui.label(format!(
            "{} KiB received",
            self.progress.load(Ordering::Relaxed) / 1024
        ));
        ui.label(&self.status);
        let mut result = None;
        if let Some(p) = &self.completed {
            if ui
                .button("Open completed audio in single-track editor")
                .clicked()
            {
                result = Some(p.clone());
            }
        }
        result
    }
}
pub fn valid_url(value: &str) -> Result<reqwest::Url, String> {
    let url = reqwest::Url::parse(value).map_err(|_| "Enter an HTTPS audio/page URL")?;
    if !matches!(url.scheme(), "https" | "http")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err("Use an HTTP(S) link without embedded credentials".into());
    }
    Ok(url)
}
pub fn fetch(
    url: &str,
    output: &Path,
    cancel: Arc<AtomicBool>,
    progress: Arc<AtomicU64>,
) -> Result<(), String> {
    if cancel.load(Ordering::Relaxed) {
        return Err("Download cancelled".into());
    }
    let parsed = valid_url(url)?;
    if output.exists() {
        return Err("Choose a new output filename".into());
    }
    let dir = tempfile::tempdir_in(output.parent().ok_or("Choose an output folder")?)
        .map_err(|e| e.to_string())?;
    let input = dir.path().join("download.audio");
    let encoded = dir.path().join("download.mp3");
    let direct = parsed.path().rsplit('.').next().is_some_and(|x| {
        [
            "mp3", "m4a", "wav", "flac", "ogg", "opus", "aac", "webm", "aif", "aiff",
        ]
        .contains(&x.to_ascii_lowercase().as_str())
    });
    if direct {
        let client = reqwest::blocking::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(10))
            .timeout(std::time::Duration::from_secs(300))
            .redirect(reqwest::redirect::Policy::custom(|attempt| {
                if attempt.previous().len() >= 5 {
                    attempt.error("Too many redirects")
                } else if attempt
                    .previous()
                    .first()
                    .is_some_and(|p| p.scheme() == "https")
                    && attempt.url().scheme() != "https"
                {
                    attempt.error("Insecure redirect")
                } else {
                    attempt.follow()
                }
            }))
            .build()
            .map_err(|e| e.to_string())?;
        let mut response = client
            .get(parsed)
            .header("Accept-Encoding", "identity")
            .send()
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map_err(|e| e.to_string())?;
        if response.content_length().is_some_and(|n| n > 536870912) {
            return Err("Audio exceeds the 512 MB download limit".into());
        }
        let kind = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if !kind.starts_with("audio/")
            && !kind.starts_with("application/ogg")
            && !kind.starts_with("application/octet-stream")
        {
            return Err("Link returned a page instead of audio".into());
        }
        let mut file = std::fs::File::create(&input).map_err(|e| e.to_string())?;
        let mut buffer = [0; 65536];
        let mut count = 0;
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err("Download cancelled".into());
            }
            let n = response.read(&mut buffer).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            count += n as u64;
            if count > 536870912 {
                return Err("Audio exceeds 512 MB".into());
            }
            file.write_all(&buffer[..n]).map_err(|e| e.to_string())?;
            progress.store(count, Ordering::Relaxed);
        }
        file.sync_all().map_err(|e| e.to_string())?;
        if count == 0 {
            return Err("Empty download".into());
        }
        let mut cmd = crate::command("ffmpeg");
        cmd.args(["-nostdin", "-v", "error", "-n", "-i"])
            .arg(&input)
            .args([
                "-map",
                "0:a:0",
                "-vn",
                "-ar",
                "44100",
                "-ac",
                "2",
                "-c:a",
                "libmp3lame",
                "-b:a",
                "256k",
                "-f",
                "mp3",
            ])
            .arg(&encoded);
        crate::jobs::run(cmd, cancel.clone())?;
    } else {
        let mut cmd = crate::command("yt-dlp");
        cmd.args([
            "--ignore-config",
            "--no-playlist",
            "--no-overwrites",
            "--no-progress",
            "--socket-timeout",
            "15",
            "--max-filesize",
            "512M",
            "-x",
            "--audio-format",
            "mp3",
            "--audio-quality",
            "256K",
        ]);
        let ffmpeg = crate::tool("ffmpeg");
        if ffmpeg.is_absolute() {
            if let Some(dir) = ffmpeg.parent() {
                cmd.arg("--ffmpeg-location").arg(dir);
            }
        }
        cmd.args(["-o"])
            .arg(dir.path().join("download.%(ext)s"))
            .arg("--")
            .arg(url)
            .stdout(std::process::Stdio::null());
        crate::jobs::run(cmd, cancel.clone())?;
    }
    crate::jobs::validate_audio(&encoded)?;
    if cancel.load(Ordering::Relaxed) {
        return Err("Download cancelled".into());
    }
    crate::jobs::publish(&encoded, output)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_executable_and_credential_urls() {
        for u in [
            "file:///etc/passwd",
            "javascript:run()",
            "https://user:secret@example.com/a.mp3",
        ] {
            assert!(valid_url(u).is_err());
        }
        assert!(valid_url("https://example.com/song.mp3").is_ok());
    }
    #[test]
    #[ignore = "requires FFmpeg"]
    fn real_direct_download_and_cancel() {
        use std::net::TcpListener;
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("source.wav");
        assert!(
            crate::command("ffmpeg")
                .args([
                    "-v",
                    "error",
                    "-f",
                    "lavfi",
                    "-i",
                    "sine=frequency=330:duration=1"
                ])
                .arg(&source)
                .status()
                .unwrap()
                .success()
        );
        let bytes = std::fs::read(source).unwrap();
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = server.local_addr().unwrap();
        let thread = std::thread::spawn(move || {
            let (mut stream, _) = server.accept().unwrap();
            let mut request = [0; 4096];
            let _ = stream.read(&mut request);
            write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: audio/wav\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",bytes.len()).unwrap();
            stream.write_all(&bytes).unwrap();
        });
        let output = dir.path().join("saved.mp3");
        fetch(
            &format!("http://{address}/fixture.wav"),
            &output,
            Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicU64::new(0)),
        )
        .unwrap();
        thread.join().unwrap();
        crate::jobs::validate_audio(&output).unwrap();
        let cancelled = dir.path().join("cancel.mp3");
        let token = Arc::new(AtomicBool::new(true));
        assert!(
            fetch(
                "https://example.com/audio.mp3",
                &cancelled,
                token,
                Arc::new(AtomicU64::new(0))
            )
            .is_err()
        );
        assert!(!cancelled.exists());
    }
}
