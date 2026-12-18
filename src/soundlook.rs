//! What a recording holds besides its sound: the picture, the title and who made it, words written
//! down in it (a Voice Memo's transcript, or lyrics), how long it is, and the shape of the sound.

use super::*;
use symphonia::core::meta::{MetadataRevision, StandardTagKey as Key};

#[derive(Default)]
pub(crate) struct Inside {
    /// What the file says about itself: ("Title", "Grandma, 1985").
    pub(crate) says: Vec<(&'static str, String)>,
    /// Words written down in the file.
    pub(crate) words: String,
    pub(crate) picture: Option<Vec<u8>>,
    /// Seconds.
    pub(crate) long: Option<f64>,
    /// How loud it is from beginning to end, 0 to 1.
    pub(crate) shape: Vec<f32>,
}

const BARS: usize = 140;

impl Inside {
    pub(crate) fn read(p: &Path) -> Inside {
        let mut me = Inside::default();
        if matches!(ext_of(&p.to_string_lossy()).as_str(), "m4a" | "m4b" | "mp4" | "qta") {
            me.words = memo_words(p).unwrap_or_default();
        }
        let Ok(mut r) = crate::audioplay::Reader::open(p) else { return me };
        me.long = r.long;
        std::mem::take(&mut r.about).iter().for_each(|m| me.take(m));
        if let Some(m) = r.format.metadata().current() {
            me.take(m);
        }
        me.shape = r.shape(BARS);
        me
    }

    fn take(&mut self, m: &MetadataRevision) {
        for t in m.tags() {
            let v = t.value.to_string().trim().trim_matches('\0').to_string();
            let name = match t.std_key {
                Some(Key::TrackTitle) => "Title",
                Some(Key::Artist | Key::AlbumArtist | Key::Composer) => "By",
                Some(Key::Album) => "Album",
                Some(Key::Date | Key::OriginalDate | Key::ReleaseDate) => "Date",
                Some(Key::Genre) => "Kind",
                Some(Key::Comment | Key::Description) => "Comment",
                Some(Key::Lyrics) => {
                    if self.words.is_empty() {
                        self.words = v;
                    }
                    continue;
                }
                _ => continue,
            };
            // (programs leave notes of their own among the comments)
            let junk = v.is_empty() || v.len() > 2000 || name == "Comment" && (v.starts_with(" 0000") || v.split_whitespace().all(|w| w.len() == 8 && w.chars().all(|c| c.is_ascii_hexdigit())));
            if !junk && !self.says.iter().any(|s| s.0 == name || s.1 == v) {
                self.says.push((name, v));
            }
        }
        if self.picture.is_none() {
            self.picture = m.visuals().iter().map(|v| v.data.to_vec()).find(|d| !d.is_empty());
        }
    }

    pub(crate) fn clock(&self) -> String {
        self.long.map(crate::audioplay::clock).unwrap_or_default()
    }

    /// The shape of the sound, as bars.
    pub(crate) fn draw(&self, p: &egui::Painter, room: Rect, col: Color32) {
        let n = ((room.width() / 4.0) as usize).clamp(1, BARS);
        let step = room.width() / n as f32;
        for i in 0..n {
            let (a, b) = (i * self.shape.len() / n, ((i + 1) * self.shape.len() / n).max(i * self.shape.len() / n + 1));
            let v = self.shape.get(a..b.min(self.shape.len())).unwrap_or(&[]).iter().copied().fold(0.0, f32::max);
            let h = (v * room.height()).max(2.0);
            let x = room.min.x + (i as f32 + 0.5) * step;
            p.rect_filled(Rect::from_center_size(pos2(x, room.center().y), vec2((step * 0.6).max(1.0), h)), 1.0, col);
        }
    }

    /// All of it, in a panel or window.
    pub(crate) fn show(&self, ui: &mut egui::Ui, most: f32) {
        let tr = crate::i18n::tr;
        if !self.says.is_empty() {
            egui::Grid::new("sound says").num_columns(2).spacing([12.0, 4.0]).show(ui, |ui| {
                for (k, v) in &self.says {
                    ui.label(RichText::new(match *k {
                        "By" => tr("By"),
                        "Comment" => tr("Comment"),
                        k => crate::i18n::trv(k),
                    }).weak());
                    ui.add(egui::Label::new(v.as_str()).wrap());
                    ui.end_row();
                }
            });
        }
        if !self.words.is_empty() {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("Words written down in the file")).strong());
                if ui.small_button(tr("Copy")).on_hover_text(tr("Copy them, to paste in the transcription")).clicked() {
                    ui.output_mut(|o| o.copied_text = self.words.clone());
                }
            });
            egui::ScrollArea::vertical().id_salt("sound words").max_height(most).auto_shrink([false, true]).show(ui, |ui| {
                ui.add(egui::Label::new(self.words.as_str()).wrap().selectable(true));
            });
        }
    }
}

/// The transcript that Voice Memos on iPhone and Mac keeps in its recordings: a box named "tsrp"
/// with JSON in it, the words in turn with the moments they were said.
fn memo_words(p: &Path) -> Option<String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(p).ok()?;
    let end = f.metadata().ok()?.len();
    let mut at = 0u64;
    // the parts of the file, up to the one that says what the others are
    let moov = loop {
        f.seek(SeekFrom::Start(at)).ok()?;
        let mut h = [0u8; 16];
        f.read_exact(&mut h[..8]).ok()?;
        let (mut n, mut head) = (u32::from_be_bytes(h[..4].try_into().ok()?) as u64, 8);
        if n == 1 {
            f.read_exact(&mut h[8..]).ok()?;
            (n, head) = (u64::from_be_bytes(h[8..].try_into().ok()?), 16);
        } else if n == 0 {
            n = end - at;
        }
        if n < head || at.checked_add(n)? > end {
            return None;
        }
        if &h[4..8] == b"moov" {
            if n > 64 << 20 {
                return None;
            }
            let mut b = vec![0; (n - head) as usize];
            f.read_exact(&mut b).ok()?;
            break b;
        }
        at += n;
    };
    fn find(b: &[u8], deep: u8) -> Option<&[u8]> {
        let mut b = b;
        while b.len() >= 8 {
            let n = u32::from_be_bytes(b[..4].try_into().ok()?) as usize;
            let inner = b.get(8..n)?;
            match &b[4..8] {
                b"tsrp" => return Some(inner),
                b"trak" | b"udta" | b"mdia" | b"meta" if deep < 6 => {
                    if let Some(x) = find(inner, deep + 1) {
                        return Some(x);
                    }
                }
                _ => {}
            }
            b = &b[n..];
        }
        None
    }
    let j = find(&moov, 0)?;
    let j: serde_json::Value = serde_json::from_slice(&j[j.iter().position(|c| *c == b'{')?..=j.iter().rposition(|c| *c == b'}')?]).ok()?;
    let s = j.get("attributedString")?;
    let runs = s.as_array().or_else(|| s.get("runs")?.as_array())?;
    let t: String = runs.iter().filter_map(|r| r.as_str()).collect();
    Some(t.trim().to_string()).filter(|t| !t.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(name: &[u8; 4], b: &[u8]) -> Vec<u8> {
        [&(b.len() as u32 + 8).to_be_bytes()[..], name, b].concat()
    }

    #[test]
    fn the_transcript_of_a_voice_memo_is_found() {
        let p = std::env::temp_dir().join(format!("gr-memo-{}.m4a", std::process::id()));
        let words = |j: &str| {
            let moov = part(b"moov", &[part(b"mvhd", &[0; 20]), part(b"trak", &[part(b"tkhd", &[1; 9]), part(b"udta", &part(b"tsrp", j.as_bytes()))].concat())].concat());
            std::fs::write(&p, [part(b"ftyp", b"M4A "), part(b"mdat", &[7; 50]), moov].concat()).unwrap();
            memo_words(&p)
        };
        assert_eq!(words(r#"{"locale":"en","attributedString":{"attributeTable":[{"timeRange":[0,1]}],"runs":["My mother",0," was born",1," in Moy.",2]}}"#).unwrap(), "My mother was born in Moy.");
        assert_eq!(words(r#"{"attributedString":["Hello",{"timeRange":[0,1]}," there"]}"#).unwrap(), "Hello there");
        assert!(words("{}").is_none() && words("").is_none() && words("}{").is_none());
        std::fs::write(&p, [0xff; 40]).unwrap();
        assert!(memo_words(&p).is_none());
        let _ = std::fs::remove_file(p);
    }

    #[test]
    fn the_shape_of_a_recording() {
        let p = std::env::temp_dir().join(format!("gr-shape-{}.wav", std::process::id()));
        let spec = hound::WavSpec { channels: 1, sample_rate: 8000, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
        let mut w = hound::WavWriter::create(&p, spec).unwrap();
        // quiet for a second, loud for a second
        (0..16_000).for_each(|i| w.write_sample(if i < 8000 { 0 } else { 8000i16 }).unwrap());
        w.finalize().unwrap();
        let i = Inside::read(&p);
        assert_eq!((i.shape.len(), i.clock().as_str()), (BARS, "0:02"));
        assert!(i.shape[10] < 0.1 && i.shape[BARS - 10] > 0.9, "{:?}", i.shape);
        let _ = std::fs::remove_file(p);
        assert!(Inside::read(Path::new("/none.mp3")).shape.is_empty());
    }

    /// GR_SOUNDS=/folder cargo test looks_in_a_folder -- --ignored --nocapture
    #[test]
    #[ignore]
    fn looks_in_a_folder() {
        for e in std::fs::read_dir(std::env::var("GR_SOUNDS").unwrap()).unwrap().flatten() {
            let t = std::time::Instant::now();
            let i = Inside::read(&e.path());
            println!("{:?}: {} {:?} words {:?} picture {:?} bars {} in {:?}", e.file_name(), i.clock(), i.says, i.words, i.picture.map(|p| p.len()), i.shape.len(), t.elapsed());
        }
    }
}
