//! Standalone arrangement UI using AMP Verse's nondestructive clip/render contract.
use crate::{egui, processing::Processing};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    process::Child,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Clip {
    pub path: PathBuf,
    pub lane: usize,
    pub position: f64,
    pub source_in: f64,
    pub source_out: f64,
    pub gain: f64,
    pub fade_in: f64,
    pub fade_out: f64,
    pub normalize: bool,
    #[serde(default)]
    pub processing: Processing,
}
impl Clip {
    pub fn validate(&self) -> Result<(), String> {
        if !self.path.is_file() {
            return Err(format!("Relink missing audio: {}", self.path.display()));
        }
        if [
            self.position,
            self.source_in,
            self.source_out,
            self.gain,
            self.fade_in,
            self.fade_out,
        ]
        .iter()
        .any(|v| !v.is_finite())
            || self.position < 0.
            || self.position > 14400.
            || self.source_in < 0.
            || self.source_out <= self.source_in
            || self.fade_in < 0.
            || self.fade_out < 0.
            || self.fade_in + self.fade_out > self.source_out - self.source_in
            || !(-60. ..=12.).contains(&self.gain)
            || self.lane > 15
        {
            return Err("Invalid clip position, trim, gain, fades or lane".into());
        }
        self.processing.validate()
    }
    pub fn filter(&self) -> Result<String, String> {
        self.validate()?;
        let mut f = vec!["asetpts=PTS-STARTPTS".to_owned()];
        if self.normalize {
            f.push("loudnorm=I=-16:TP=-3:LRA=11".into());
        }
        f.extend(self.processing.filters()?);
        f.push(format!("volume={}dB,afade=t=in:d={},afade=t=out:st={}:d={},alimiter=limit=0.95:level=0:latency=1",self.gain,self.fade_in,self.source_out-self.source_in-self.fade_out,self.fade_out));
        Ok(f.join(","))
    }
}
#[derive(Serialize, Deserialize)]
struct Project {
    version: u32,
    clips: Vec<Clip>,
}
pub fn render(clips: &[Clip], output: &Path, cancel: Arc<AtomicBool>) -> Result<(), String> {
    if clips.is_empty() || clips.len() > 32 {
        return Err("Add between 1 and 32 clips".into());
    }
    if output.exists() {
        return Err("Choose a new output filename".into());
    }
    let temp = tempfile::tempdir_in(output.parent().ok_or("Output folder missing")?)
        .map_err(|e| e.to_string())?;
    let mut sources = Vec::new();
    let mut graph = String::new();
    let mut labels = String::new();
    // Process one clip at a time; shared stem worker is bounded to one window/job.
    for (i, clip) in clips.iter().enumerate() {
        clip.validate()?;
        if cancel.load(Ordering::Relaxed) {
            return Err("Mix cancelled".into());
        }
        let file = temp.path().join(format!("clip-{i}.wav"));
        crate::audio::render(
            &clip.path,
            clip.source_in,
            clip.source_out - clip.source_in,
            clip.processing,
            &clip.filter()?,
            &file,
            cancel.clone(),
        )?;
        // Silence + concat avoids the large delay-ring buffers of long adelay offsets.
        graph.push_str(&format!(
            "[{i}:a]aresample=44100,aformat=channel_layouts=stereo[a{i}];"
        ));
        if clip.position > 0. {
            graph.push_str(&format!("anullsrc=r=44100:cl=stereo,atrim=duration={}[s{i}];[s{i}][a{i}]concat=n=2:v=0:a=1[c{i}];",clip.position));
        } else {
            graph.push_str(&format!("[a{i}]anull[c{i}];"));
        }
        labels.push_str(&format!("[c{i}]"));
        sources.push(file);
    }
    graph.push_str(&format!("{labels}amix=inputs={}:normalize=0:duration=longest,alimiter=limit=0.95:level=0:latency=1[out]",clips.len()));
    let pending = temp.path().join("mix.mp3");
    let mut cmd = crate::command("ffmpeg");
    cmd.args([
        "-nostdin",
        "-v",
        "error",
        "-n",
        "-filter_complex_threads",
        "1",
    ]);
    for s in &sources {
        cmd.arg("-i").arg(s);
    }
    cmd.args([
        "-filter_complex",
        &graph,
        "-map",
        "[out]",
        "-ar",
        "44100",
        "-ac",
        "2",
        "-c:a",
        "libmp3lame",
        "-b:a",
        "256k",
    ])
    .arg(&pending)
    .stdin(std::process::Stdio::null())
    .stdout(std::process::Stdio::null())
    .stderr(std::process::Stdio::piped());
    crate::jobs::run(cmd, cancel.clone())?;
    crate::jobs::validate_audio(&pending)?;
    if cancel.load(Ordering::Relaxed) {
        return Err("Mix cancelled".into());
    }
    // Hard link is atomic and refuses to clobber an existing destination.
    crate::jobs::publish(&pending, output)?;
    Ok(())
}
#[derive(Default)]
pub struct Studio {
    pub clips: Vec<Clip>,
    undo: Vec<Vec<Clip>>,
    pub status: String,
    pub tab: usize,
    selected: usize,
    zoom: f32,
    job: Option<mpsc::Receiver<Result<PathBuf, String>>>,
    cancel: Option<Arc<AtomicBool>>,
    player: Option<Child>,
    preview_file: Option<PathBuf>,
    previewing: bool,
    cancel_requested: bool,
    pub download: crate::download::Downloader,
}
impl Drop for Studio {
    fn drop(&mut self) {
        self.stop();
        self.download.cancel();
    }
}
impl Studio {
    pub fn stop(&mut self) {
        if self.job.is_some() {
            self.cancel_requested = true;
        }
        if let Some(c) = self.cancel.take() {
            c.store(true, Ordering::Relaxed);
        }
        if let Some(mut p) = self.player.take() {
            let _ = p.kill();
            let _ = p.wait();
        }
        if let Some(f) = self.preview_file.take() {
            let _ = std::fs::remove_file(f);
        }
    }
    fn remember(&mut self) {
        self.undo.push(self.clips.clone());
        if self.undo.len() > 40 {
            self.undo.remove(0);
        }
    }
    pub fn add(&mut self, clip: Clip) {
        self.remember();
        self.clips.push(clip);
        self.selected = self.clips.len() - 1;
        self.tab = 1;
    }
    fn start_render(&mut self, preview: bool) {
        if self.job.is_some() {
            return;
        }
        let out = if preview {
            std::env::temp_dir().join(format!(
                "mp3-lab-mix-{}-{}.mp3",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ))
        } else {
            let Some(p) = rfd::FileDialog::new()
                .set_file_name("MP3 Lab Mix.mp3")
                .save_file()
            else {
                return;
            };
            p
        };
        self.stop();
        let clips = self.clips.clone();
        let (tx, rx) = mpsc::channel();
        let token = Arc::new(AtomicBool::new(false));
        self.cancel = Some(token.clone());
        self.job = Some(rx);
        self.previewing = preview;
        self.cancel_requested = false;
        self.status = "Rendering mix…".into();
        std::thread::spawn(move || {
            let result = render(&clips, &out, token).map(|_| out.clone());
            if tx.send(result).is_err() && preview {
                let _ = std::fs::remove_file(out);
            }
        });
    }
    pub fn show(&mut self, ui: &mut egui::Ui) -> Option<PathBuf> {
        if let Some(rx) = &self.job {
            match rx.try_recv() {
                Ok(result) => {
                    self.job = None;
                    self.cancel = None;
                    match result {
                        Ok(p) => {
                            if self.previewing {
                                self.preview_file = Some(p.clone());
                                match crate::command("ffplay")
                                    .args(["-v", "error", "-nodisp", "-autoexit", "-i"])
                                    .arg(p)
                                    .spawn()
                                {
                                    Ok(child) => {
                                        self.player = Some(child);
                                        self.status = "Playing combined mix".into();
                                    }
                                    Err(e) => self.status = e.to_string(),
                                }
                            } else {
                                self.status = format!("Saved {}", p.display());
                            }
                        }
                        Err(e) => {
                            self.status = if self.cancel_requested {
                                "Cancelled".into()
                            } else {
                                e
                            }
                        }
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.job = None;
                    self.status = "Render interrupted".into();
                }
                Err(_) => ui
                    .ctx()
                    .request_repaint_after(std::time::Duration::from_millis(100)),
            }
        }
        if self.tab == 2 {
            return self.download.show(ui);
        }
        ui.heading("Multitrack editor");
        ui.label("Arrange sources on independent lanes. Edits leave original audio unchanged.");
        ui.add_enabled_ui(self.job.is_none(), |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Add audio").clicked() {
                    if let Some(paths) = rfd::FileDialog::new()
                        .add_filter("Audio", &["mp3", "wav", "flac", "m4a", "ogg", "opus"])
                        .pick_files()
                    {
                        for path in paths {
                            match crate::duration(&path) {
                                Ok(d) if d > 0. => self.add(Clip {
                                    path,
                                    lane: self.clips.len() % 4,
                                    position: 0.,
                                    source_in: 0.,
                                    source_out: d,
                                    gain: 0.,
                                    fade_in: 0.,
                                    fade_out: 0.,
                                    normalize: false,
                                    processing: Processing::default(),
                                }),
                                _ => self.status = "Cannot open source audio".into(),
                            }
                        }
                    }
                }
                if ui.button("Undo").clicked() {
                    if let Some(c) = self.undo.pop() {
                        self.clips = c;
                    }
                }
                if ui.button("Save project").clicked() {
                    if let Some(p) = rfd::FileDialog::new()
                        .set_file_name("MP3 Lab.mp3lab")
                        .save_file()
                    {
                        let project = Project {
                            version: 1,
                            clips: self.clips.clone(),
                        };
                        self.status = serde_json::to_vec_pretty(&project)
                            .map_err(|e| e.to_string())
                            .and_then(|bytes| crate::jobs::write_new(&p, &bytes))
                            .map(|_| "Project saved. Keep source audio with the project.".into())
                            .unwrap_or_else(|e| e);
                    }
                }
                if ui.button("Open project").clicked() {
                    if let Some(p) = rfd::FileDialog::new().pick_file() {
                        match std::fs::read(&p).map_err(|e| e.to_string()).and_then(|b| {
                            if b.len() > 5 * 1024 * 1024 {
                                return Err("Project too large".into());
                            }
                            serde_json::from_slice::<Project>(&b).map_err(|e| e.to_string())
                        }) {
                            Ok(p) if p.version == 1 && p.clips.len() <= 32 => {
                                self.remember();
                                self.clips = p.clips;
                                self.selected = 0;
                                self.status = "Project opened. Relink any missing audio.".into();
                            }
                            Ok(_) => self.status = "Unsupported project format".into(),
                            Err(e) => self.status = e,
                        }
                    }
                }
            });
        });
        let length = self
            .clips
            .iter()
            .map(|c| c.position + c.source_out - c.source_in)
            .fold(30_f64, f64::max);
        ui.add(egui::Slider::new(&mut self.zoom, 1. ..=8.).text("Timeline zoom"));
        let scale = ui.available_width() / length as f32 * self.zoom.max(1.);
        egui::ScrollArea::horizontal()
            .id_salt("mix-timeline")
            .show(ui, |ui| {
                let lanes = self
                    .clips
                    .iter()
                    .map(|c| c.lane + 1)
                    .max()
                    .unwrap_or(2)
                    .min(16);
                let (rect, response) = ui.allocate_exact_size(
                    egui::vec2(
                        (length as f32 * scale).max(ui.available_width()),
                        lanes as f32 * 65. + 26.,
                    ),
                    egui::Sense::click(),
                );
                ui.painter()
                    .rect_filled(rect, 4., egui::Color32::from_rgb(3, 15, 7));
                for lane in 0..lanes {
                    let y = rect.top() + 26. + lane as f32 * 65.;
                    ui.painter().line_segment(
                        [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
                        egui::Stroke::new(1., egui::Color32::DARK_GRAY),
                    );
                }
                for (i, c) in self.clips.iter().enumerate() {
                    let r = egui::Rect::from_min_size(
                        rect.min + egui::vec2(c.position as f32 * scale, 30. + c.lane as f32 * 65.),
                        egui::vec2(((c.source_out - c.source_in) as f32 * scale).max(8.), 52.),
                    );
                    ui.painter().rect_filled(
                        r,
                        4.,
                        if self.selected == i {
                            egui::Color32::from_rgb(55, 125, 30)
                        } else {
                            egui::Color32::from_rgb(40, 70, 90)
                        },
                    );
                    ui.painter().text(
                        r.left_top() + egui::vec2(4., 4.),
                        egui::Align2::LEFT_TOP,
                        c.path.file_name().unwrap_or_default().to_string_lossy(),
                        egui::FontId::proportional(13.),
                        egui::Color32::WHITE,
                    );
                    if response.clicked()
                        && response
                            .interact_pointer_pos()
                            .is_some_and(|p| r.contains(p))
                    {
                        self.selected = i;
                    }
                }
            });
        if self.selected < self.clips.len() {
            let i = self.selected;
            ui.horizontal(|ui| {
                ui.label(format!("Clip {}", i + 1));
                if ui.button("Remove").clicked() {
                    self.remember();
                    self.clips.remove(i);
                }
            });
        }
        let before_edit = self.clips.clone();
        if let Some(c) = self.clips.get_mut(self.selected) {
            ui.label(c.path.display().to_string());
            if !c.path.is_file() && ui.button("Relink missing source").clicked() {
                if let Some(p) = rfd::FileDialog::new().pick_file() {
                    c.path = p;
                }
            }
            ui.columns(2, |cols| {
                egui::Grid::new("clip-editor")
                    .num_columns(4)
                    .show(&mut cols[0], |ui| {
                        for (label, value) in [
                            ("Timeline start", &mut c.position),
                            ("Source IN", &mut c.source_in),
                            ("Source OUT", &mut c.source_out),
                            ("Gain dB", &mut c.gain),
                            ("Fade in", &mut c.fade_in),
                            ("Fade out", &mut c.fade_out),
                        ] {
                            ui.label(label);
                            ui.add(egui::DragValue::new(value).speed(0.01));
                            ui.end_row();
                        }
                        ui.label("Lane");
                        ui.add(egui::DragValue::new(&mut c.lane).range(0..=15));
                        ui.end_row();
                    });
                cols[0].checkbox(&mut c.normalize, "Normalize to -16 LUFS");
                processing_controls(&mut cols[1], &mut c.processing);
            });
        }
        if self.clips != before_edit {
            self.undo.push(before_edit);
            if self.undo.len() > 40 {
                self.undo.remove(0);
            }
        }
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(self.job.is_none(), egui::Button::new("Preview mix"))
                .clicked()
            {
                self.start_render(true);
            }
            if ui
                .add_enabled(self.job.is_none(), egui::Button::new("Export 256 kbps MP3"))
                .clicked()
            {
                self.start_render(false);
            }
            if ui.button("Stop / cancel").clicked() {
                self.stop();
                self.status = if self.job.is_some() {
                    "Cancelling render...".into()
                } else {
                    "Stopped".into()
                };
            }
        });
        ui.label(&self.status);
        None
    }
}
pub fn processing_controls(ui: &mut egui::Ui, p: &mut Processing) {
    ui.group(|ui| {
        ui.strong("Stem removal / balance");
        ui.label("Real SCNet source separation · applied to processed previews and exports");
        ui.horizontal_wrapped(|ui| {
            if ui.button("Remove vocals").clicked() {
                p.stems = [-1., 0., 0., 0.];
            }
            if ui.button("Vocals only").clicked() {
                p.stems = [0., -1., -1., -1.];
            }
            if ui.button("Reset stems").clicked() {
                p.stems = [0.; 4];
            }
        });
        for (i, label) in ["Vocals", "Drums", "Bass", "Other instruments"]
            .iter()
            .enumerate()
        {
            ui.add(egui::Slider::new(&mut p.stems[i], -1. ..=1.).text(*label));
        }
        if !crate::stems::configured() {
            ui.colored_label(
                egui::Color32::YELLOW,
                "Bundled stem runtime is missing. Reinstall the complete MP3 Lab package.",
            );
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_roundtrip_keeps_stems_and_offsets() {
        let project = Project {
            version: 1,
            clips: vec![Clip {
                path: "audio.wav".into(),
                lane: 2,
                position: 4.5,
                source_in: 1.,
                source_out: 3.,
                gain: -3.,
                fade_in: 0.1,
                fade_out: 0.2,
                normalize: true,
                processing: Processing {
                    stems: [-1., 0., 0., 0.],
                    ..Default::default()
                },
            }],
        };
        let p: Project = serde_json::from_slice(&serde_json::to_vec(&project).unwrap()).unwrap();
        assert_eq!(p.clips[0].position, 4.5);
        assert_eq!(p.clips[0].processing.stems[0], -1.);
    }
    #[test]
    #[ignore = "requires FFmpeg"]
    fn actual_overlapping_mix() {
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
                    "sine=frequency=440:duration=2"
                ])
                .arg(&source)
                .status()
                .unwrap()
                .success()
        );
        let c = Clip {
            path: source.clone(),
            lane: 0,
            position: 0.5,
            source_in: 0.25,
            source_out: 1.25,
            gain: -6.,
            fade_in: 0.1,
            fade_out: 0.1,
            normalize: false,
            processing: Default::default(),
        };
        let out = dir.path().join("mix.mp3");
        render(&[c.clone(), c], &out, Arc::new(AtomicBool::new(false))).unwrap();
        assert!((crate::duration(&out).unwrap() - 1.5).abs() < 0.1);
        crate::jobs::validate_audio(&out).unwrap();
        assert!(source.is_file());
        assert!(render(&[], &out, Arc::new(AtomicBool::new(false))).is_err());
    }
}
