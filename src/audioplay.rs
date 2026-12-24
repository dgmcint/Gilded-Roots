//! Recordings play here: a small player that stays open, so what is said can be typed out as it
//! plays. A long interview is read a little at a time, never all at once.

use super::*;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64};
use symphonia::core::{audio::SampleBuffer, codecs::DecoderOptions, errors::Error as SError, formats::{FormatOptions, FormatReader, SeekMode, SeekTo}, io::MediaSourceStream, meta::MetadataOptions, probe::Hint, units::Time};

/// The kinds that can be played here; the others open in the computer's own player.
pub(crate) fn can_play(f: &str) -> bool {
    matches!(ext_of(f).as_str(), "wav" | "mp3" | "mp2" | "m4a" | "m4b" | "ogg" | "oga" | "flac" | "aac" | "aif" | "aiff" | "aifc" | "caf")
}

#[derive(Default)]
struct Shared {
    /// Ready to be heard, left and right in turn, at the speed of the loudspeaker.
    ready: Mutex<VecDeque<f32>>,
    playing: AtomicBool,
    stop: AtomicBool,
    /// All of it was read.
    read: AtomicBool,
    /// Where the part that is being heard began, in thousandths of a second, and how many moments
    /// of it were heard.
    base: AtomicU64,
    heard: AtomicU64,
    jump: Mutex<Option<f64>>,
    wrong: Mutex<Option<String>>,
}

/// A recording being read.
pub(crate) struct Reader {
    pub(crate) format: Box<dyn FormatReader>,
    codec: Box<dyn symphonia::core::codecs::Decoder>,
    track: u32,
    /// How long it is, when the file says.
    pub(crate) long: Option<f64>,
    /// What stands in front of the sound: title, picture.
    pub(crate) about: Vec<symphonia::core::meta::MetadataRevision>,
    /// Between two sounds when the speed of the file is not that of the loudspeaker.
    step: f64,
    last: [f32; 2],
}

impl Reader {
    pub(crate) fn open(p: &Path) -> Result<Reader, String> {
        let bad = |e: SError| crate::i18n::trf("This recording could not be played here ({}).", &["This recording could not be played here (", ")."], &[e.to_string()]);
        let f = std::fs::File::open(p).map_err(|e| io_msg(&e))?;
        let mut hint = Hint::new();
        hint.with_extension(&ext_of(&p.to_string_lossy()));
        let stream = MediaSourceStream::new(Box::new(f), Default::default());
        let mut found = symphonia::default::get_probe().format(&hint, stream, &FormatOptions { enable_gapless: true, ..Default::default() }, &MetadataOptions::default()).map_err(bad)?;
        let about = found.metadata.get().and_then(|m| m.current().cloned()).into_iter().collect();
        let format = found.format;
        let t = format.default_track().ok_or_else(|| bad(SError::Unsupported("no sound")))?;
        let (track, k) = (t.id, t.codec_params.clone());
        let codec = symphonia::default::get_codecs().make(&k, &DecoderOptions::default()).map_err(bad)?;
        let long = k.time_base.zip(k.n_frames).map(|(b, n)| b.calc_time(n)).map(|t| t.seconds as f64 + t.frac);
        Ok(Reader { format, codec, track, long, about, step: 0.0, last: [0.0; 2] })
    }

    /// The next bit of sound, left and right in turn, for a loudspeaker of this speed. None at the end.
    fn next(&mut self, rate: u32) -> Option<Vec<f32>> {
        loop {
            let p = self.format.next_packet().ok()?;
            if p.track_id() != self.track {
                continue;
            }
            let b = match self.codec.decode(&p) {
                Ok(b) => b,
                // one bad spot is passed over
                Err(SError::DecodeError(_)) => continue,
                Err(_) => return None,
            };
            if b.frames() == 0 {
                continue;
            }
            let spec = *b.spec();
            let mut s = SampleBuffer::<f32>::new(b.capacity() as u64, spec);
            s.copy_interleaved_ref(b);
            let ch = spec.channels.count().max(1);
            let by = spec.rate as f64 / rate.max(1) as f64;
            let mut out = Vec::with_capacity((s.samples().len() / ch) * 2);
            for f in s.samples().chunks_exact(ch) {
                let now = [f[0], if ch > 1 { f[1] } else { f[0] }];
                while self.step < 1.0 {
                    let k = self.step as f32;
                    out.push(self.last[0] + (now[0] - self.last[0]) * k);
                    out.push(self.last[1] + (now[1] - self.last[1]) * k);
                    self.step += by;
                }
                self.step -= 1.0;
                self.last = now;
            }
            return Some(out);
        }
    }

    /// How loud it is from beginning to end, in so many bars, the loudest 1. A long recording is
    /// only looked at here and there.
    pub(crate) fn shape(&mut self, bars: usize) -> Vec<f32> {
        const RATE: u32 = 8000;
        let top = |v: &[f32]| v.iter().fold(0f32, |a, b| a.max(b.abs()));
        let mut out: Vec<f32> = Vec::new();
        match self.long.filter(|l| *l > 240.0) {
            Some(l) => {
                for i in 0..bars {
                    let mut v = 0f32;
                    if self.jump(l * (i as f64 + 0.5) / bars as f64).is_some() {
                        for _ in 0..4 {
                            v = self.next(RATE).map_or(v, |s| v.max(top(&s)));
                        }
                    }
                    out.push(v);
                }
            }
            None => {
                let mut all: Vec<f32> = Vec::new();
                // (with no length given, an hour at most)
                while let Some(v) = self.next(RATE).filter(|_| all.len() < 3600 * 100) {
                    all.extend(v.chunks(160).map(top));
                }
                if !all.is_empty() {
                    out = (0..bars).map(|i| top(&all[i * all.len() / bars..((i + 1) * all.len() / bars).max(i * all.len() / bars + 1).min(all.len())])).collect();
                }
            }
        }
        let most = top(&out);
        if most > 0.0 {
            out.iter_mut().for_each(|x| *x /= most);
        }
        out
    }

    /// Go to a moment. Says where it ended up.
    fn jump(&mut self, to: f64) -> Option<f64> {
        let at = self.format.seek(SeekMode::Accurate, SeekTo::Time { time: Time::from(to.max(0.0)), track_id: Some(self.track) }).ok()?;
        self.codec.reset();
        (self.step, self.last) = (0.0, [0.0; 2]);
        let b = self.format.tracks().iter().find(|t| t.id == self.track)?.codec_params.time_base?;
        let t = b.calc_time(at.actual_ts);
        Some(t.seconds as f64 + t.frac)
    }
}

pub(crate) struct Player {
    path: PathBuf,
    title: String,
    shared: Arc<Shared>,
    long: Option<f64>,
    rate: u32,
    wrong: Option<String>,
    _out: Option<cpal::Stream>,
}

impl Drop for Player {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
    }
}

impl Player {
    pub(crate) fn new(path: PathBuf, title: &str) -> Player {
        let mut me = Player { path, title: title.to_string(), shared: Default::default(), long: None, rate: 48_000, wrong: None, _out: None };
        me.wrong = me.start().err();
        me
    }

    fn start(&mut self) -> Result<(), String> {
        let mut r = Reader::open(&self.path)?;
        self.long = r.long;
        let none = || crate::i18n::tr("No loudspeaker was found.").to_string();
        let dev = cpal::default_host().default_output_device().ok_or_else(none)?;
        let cfg = dev.default_output_config().map_err(|_| none())?;
        let (kind, cfg) = (cfg.sample_format(), cfg.config());
        self.rate = cfg.sample_rate.0;
        let ch = cfg.channels.max(1) as usize;
        fn stream<T: cpal::SizedSample + cpal::FromSample<f32>>(dev: &cpal::Device, cfg: &cpal::StreamConfig, ch: usize, s: Arc<Shared>) -> Result<cpal::Stream, cpal::BuildStreamError> {
            let w = s.clone();
            dev.build_output_stream(
                cfg,
                move |out: &mut [T], _: &cpal::OutputCallbackInfo| {
                    let mut q = if s.playing.load(Ordering::Relaxed) { s.ready.lock().ok() } else { None };
                    let mut n = 0;
                    for f in out.chunks_mut(ch) {
                        let two = q.as_mut().filter(|q| q.len() > 1).and_then(|q| Some([q.pop_front()?, q.pop_front()?]));
                        n += two.is_some() as u64;
                        let [l, r] = two.unwrap_or_default();
                        for (i, x) in f.iter_mut().enumerate() {
                            *x = T::from_sample(if ch == 1 { (l + r) / 2.0 } else { [l, r, 0.0][i.min(2)] });
                        }
                    }
                    s.heard.fetch_add(n, Ordering::Relaxed);
                },
                move |e| {
                    if let Ok(mut x) = w.wrong.lock() {
                        *x = Some(e.to_string());
                    }
                },
                None,
            )
        }
        let s = self.shared.clone();
        let out = match kind {
            cpal::SampleFormat::I16 => stream::<i16>(&dev, &cfg, ch, s),
            cpal::SampleFormat::U16 => stream::<u16>(&dev, &cfg, ch, s),
            cpal::SampleFormat::I32 => stream::<i32>(&dev, &cfg, ch, s),
            _ => stream::<f32>(&dev, &cfg, ch, s),
        }
        .map_err(|_| none())?;
        out.play().map_err(|_| none())?;
        self._out = Some(out);
        self.shared.playing.store(true, Ordering::Relaxed);
        let (s, rate) = (self.shared.clone(), self.rate);
        std::thread::Builder::new()
            .name("play".into())
            .spawn(move || {
                let hook = crate::filewords::quiet();
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| keep_reading(&mut r, &s, rate)));
                drop(hook);
                s.read.store(true, Ordering::Relaxed);
            })
            .map_err(|e| io_msg(&e))?;
        Ok(())
    }

    fn at(&self) -> f64 {
        self.shared.base.load(Ordering::Relaxed) as f64 / 1000.0 + self.shared.heard.load(Ordering::Relaxed) as f64 / self.rate as f64
    }

    fn jump(&self, to: f64) {
        let to = to.clamp(0.0, self.long.map_or(f64::MAX, |l| (l - 0.2).max(0.0)));
        if let Ok(mut j) = self.shared.jump.lock() {
            *j = Some(to);
        }
        self.shared.read.store(false, Ordering::Relaxed);
        // shown at once; the reader says exactly where it landed
        self.shared.base.store((to * 1000.0) as u64, Ordering::Relaxed);
        self.shared.heard.store(0, Ordering::Relaxed);
    }

    /// The player's window. Returns false when it was closed.
    pub(crate) fn show(&mut self, ctx: &egui::Context) -> bool {
        let tr = crate::i18n::tr;
        let mut open = true;
        let s = self.shared.clone();
        let over = s.read.load(Ordering::Relaxed) && s.ready.lock().is_ok_and(|q| q.len() < 2);
        let mut playing = s.playing.load(Ordering::Relaxed);
        if over && playing {
            s.playing.store(false, Ordering::Relaxed);
            playing = false;
        }
        if playing {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        let wrong = self.wrong.clone().or_else(|| s.wrong.lock().ok().and_then(|w| w.clone()));
        let low = ctx.screen_rect().center_bottom() - vec2(0.0, 110.0);
        crate::look::window(crate::look::wtitle(self.title.clone())).id(egui::Id::new("player")).open(&mut open).collapsible(false).resizable(false).pivot(Align2::CENTER_CENTER).default_pos(low).show(ctx, |ui| {
            ui.set_width(460.0);
            if let Some(e) = wrong {
                ui.label(e);
            } else {
                let at = self.at();
                let mut toggle = false;
                ui.horizontal(|ui| {
                    if ui.button(tr("-10 s")).clicked() {
                        self.jump(at - 10.0);
                    }
                    toggle = ui.add_sized([80.0, 28.0], egui::Button::new(RichText::new(if playing { tr("Pause") } else { tr("Play") }).strong())).clicked();
                    if ui.button(tr("+10 s")).clicked() {
                        self.jump(at + 10.0);
                    }
                    ui.label(match self.long {
                        Some(l) => format!("{} / {}", clock(at.min(l)), clock(l)),
                        None => clock(at),
                    });
                });
                if let Some(l) = self.long.filter(|l| *l > 0.0) {
                    let mut x = at.min(l);
                    ui.spacing_mut().slider_width = 452.0;
                    if ui.add(egui::Slider::new(&mut x, 0.0..=l).show_value(false)).changed() {
                        self.jump(x);
                    }
                }
                // the space bar too, when nothing is being typed
                toggle |= ui.ctx().memory(|m| m.focused().is_none()) && ui.input(|i| i.key_pressed(egui::Key::Space));
                if toggle {
                    if over {
                        self.jump(0.0);
                    }
                    s.playing.store(!playing, Ordering::Relaxed);
                }
            }
            if let Some(i) = crate::docview::sound(ctx, &self.path) {
                i.0.show(ui, 170.0);
            }
            ui.horizontal(|ui| {
                if ui.small_button(tr("Open in its own program")).clicked() {
                    s.playing.store(false, Ordering::Relaxed);
                    open_path(&self.path);
                }
            });
        });
        open
    }
}

/// Stay two seconds ahead of what is heard.
fn keep_reading(r: &mut Reader, s: &Shared, rate: u32) {
    while !s.stop.load(Ordering::Relaxed) {
        if let Some(to) = s.jump.lock().ok().and_then(|mut j| j.take()) {
            if let Ok(mut q) = s.ready.lock() {
                q.clear();
            }
            if let Some(at) = r.jump(to) {
                s.base.store((at * 1000.0) as u64, Ordering::Relaxed);
                s.heard.store(0, Ordering::Relaxed);
            }
            s.read.store(false, Ordering::Relaxed);
        }
        let full = s.ready.lock().map_or(true, |q| q.len() > rate as usize * 4);
        if full || s.read.load(Ordering::Relaxed) {
            std::thread::sleep(std::time::Duration::from_millis(25));
            continue;
        }
        match r.next(rate) {
            Some(v) => {
                // (a jump asked for meanwhile: this bit is of the old place)
                if s.jump.lock().is_ok_and(|j| j.is_none()) {
                    if let Ok(mut q) = s.ready.lock() {
                        q.extend(v);
                    }
                }
            }
            None => s.read.store(true, Ordering::Relaxed),
        }
    }
}

pub(crate) fn clock(t: f64) -> String {
    let t = t as u64;
    if t >= 3600 { format!("{}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60) } else { format!("{}:{:02}", t / 60, t % 60) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recording_is_read_at_the_speed_of_the_loudspeaker_and_can_be_gone_through() {
        let p = std::env::temp_dir().join(format!("gr-play-{}.wav", std::process::id()));
        let spec = hound::WavSpec { channels: 1, sample_rate: 8000, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
        let mut w = hound::WavWriter::create(&p, spec).unwrap();
        // three seconds, louder each second
        (0..24_000).for_each(|i| w.write_sample((i / 8000 * 10_000) as i16).unwrap());
        w.finalize().unwrap();
        let mut r = Reader::open(&p).unwrap();
        assert!((r.long.unwrap() - 3.0).abs() < 0.01);
        let mut n = 0;
        while let Some(v) = r.next(48_000) {
            n += v.len() / 2;
        }
        assert!((n as i64 - 144_000).abs() < 50, "{n}");
        let at = r.jump(2.0).unwrap();
        assert!((at - 2.0).abs() < 0.2, "{at}");
        // (it may begin a little before)
        r.next(8000).unwrap();
        let v = r.next(8000).unwrap();
        assert!((v[v.len() / 2] - 20_000.0 / 32_768.0).abs() < 0.01);
        let _ = std::fs::remove_file(p);
        assert!(Reader::open(Path::new("/nothing.mp3")).is_err());
        assert_eq!((clock(65.2), clock(3723.0)), ("1:05".into(), "1:02:03".into()));
    }

    /// GR_SOUNDS=/folder cargo test plays_a_folder -- --ignored --nocapture
    #[test]
    #[ignore]
    fn plays_a_folder() {
        for e in std::fs::read_dir(std::env::var("GR_SOUNDS").unwrap()).unwrap().flatten() {
            let mut r = match Reader::open(&e.path()) {
                Ok(r) => r,
                Err(x) => {
                    println!("{:?}: {x}", e.file_name());
                    continue;
                }
            };
            let (mut n, mut top) = (0, 0f32);
            while let Some(v) = r.next(48_000) {
                n += v.len() / 2;
                top = v.iter().fold(top, |a, b| a.max(b.abs()));
            }
            let (long, to) = (r.long, r.jump(2.0));
            println!("{:?}: says {:?}, read {:.2} s, loudest {top:.2}, to 2 s: {:?}", e.file_name(), long, n as f64 / 48_000.0, to);
        }
    }
}
