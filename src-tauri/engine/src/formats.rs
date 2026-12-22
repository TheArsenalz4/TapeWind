use crate::Error;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::cmp::Reverse;
use std::collections::BTreeMap;

/// H.264 plays almost everywhere, so it wins up to this quality. Above it, YouTube has no H.264.
pub(crate) const MAX_H264_QUALITY: u32 = 1080;
const MP3_BITS_PER_SECOND: f64 = 192_000.0;

/// What the interface needs to show about a video.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Analysis {
    pub id: String,
    pub title: String,
    pub thumbnail: Option<String>,
    /// In seconds
    pub duration: Option<f64>,
    /// Best quality first
    pub videos: Vec<VideoOption>,
    pub audio: Option<AudioOption>,
}

/// Sizes are approximate, in bytes. `None` means there is no data to estimate it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoOption {
    /// 1080 for 1080p, also in vertical videos
    pub quality: u32,
    pub size: Option<u64>,
    /// yt-dlp format IDs, like `299+140`
    #[serde(skip)]
    pub formats: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioOption {
    pub mp3_size: Option<u64>,
    pub m4a_size: Option<u64>,
    #[serde(skip)]
    pub format: String,
}

#[derive(Deserialize)]
struct RawVideo {
    id: String,
    title: Option<String>,
    thumbnail: Option<String>,
    duration: Option<f64>,
    live_status: Option<String>,
    #[serde(default)]
    formats: Vec<RawFormat>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct RawFormat {
    format_id: String,
    width: Option<f64>,
    height: Option<f64>,
    fps: Option<f64>,
    vcodec: Option<String>,
    acodec: Option<String>,
    audio_channels: Option<f64>,
    filesize: Option<f64>,
    filesize_approx: Option<f64>,
    /// Kilobits per second
    tbr: Option<f64>,
    protocol: Option<String>,
    language_preference: Option<f64>,
    format_note: Option<String>,
    dynamic_range: Option<String>,
    /// Can be true, false or "maybe"
    has_drm: Option<Value>,
}

impl RawFormat {
    fn has_video(&self) -> bool {
        self.vcodec.as_deref().is_some_and(|codec| codec != "none")
    }

    fn has_audio(&self) -> bool {
        self.acodec.as_deref().is_some_and(|codec| codec != "none")
    }

    fn is_usable(&self) -> bool {
        self.has_drm != Some(Value::Bool(true))
    }

    /// A single file, instead of a list of small pieces. Its size is known.
    fn is_direct(&self) -> bool {
        self.protocol.as_deref() == Some("https")
    }

    /// Uses YouTube's own label ("1080p60"), because wide videos have fewer lines than
    /// their name says. Without it, the short side also works for vertical videos.
    fn quality(&self) -> Option<u32> {
        let note = self.format_note.as_deref().unwrap_or_default();
        let labelled = note
            .split_once('p')
            .and_then(|(digits, _)| digits.parse().ok());
        labelled.or_else(|| Some(self.width?.min(self.height?) as u32))
    }

    fn size(&self, duration: Option<f64>) -> Option<f64> {
        self.filesize
            .or(self.filesize_approx)
            .or_else(|| Some(self.tbr? * 1000.0 / 8.0 * duration?))
            .filter(|size| *size > 0.0)
    }

    fn video_rank(&self, quality: u32) -> impl Ord + use<> {
        let codec = self.vcodec.as_deref().unwrap_or_default();
        let codec_rank = if codec.starts_with("avc1") {
            2
        } else {
            i32::from(codec.starts_with("av01"))
        };
        let sdr = self.dynamic_range.as_deref().is_none_or(|r| r == "SDR");
        (
            quality <= MAX_H264_QUALITY && codec_rank == 2,
            sdr,
            self.is_direct(),
            self.fps.unwrap_or(0.0) as i64,
            !self.has_audio(),
            codec_rank,
            thousandths(self.tbr),
        )
    }

    fn audio_rank(&self) -> impl Ord + use<> {
        let codec = self.acodec.as_deref().unwrap_or_default();
        (
            // The original language, before automatic dubs
            thousandths(self.language_preference),
            // Surround sound is bigger and some players handle it badly
            self.audio_channels.is_none_or(|channels| channels <= 2.0),
            !self.has_video(),
            // DRC is a copy with the volume differences flattened
            !self.format_id.ends_with("-drc"),
            codec.starts_with("mp4a"),
            self.is_direct(),
            thousandths(self.tbr),
        )
    }
}

/// Decimals cannot be ordered directly in Rust, whole numbers can.
fn thousandths(value: Option<f64>) -> i64 {
    (value.unwrap_or(0.0) * 1000.0) as i64
}

impl Analysis {
    /// Reads the answer of `yt-dlp -J`.
    pub(crate) fn from_json(json: &[u8]) -> Result<Self, Error> {
        let raw: RawVideo = serde_json::from_slice(json).map_err(Error::unexpected)?;
        if matches!(
            raw.live_status.as_deref(),
            Some("is_live" | "is_upcoming" | "post_live")
        ) {
            return Err(Error::Live);
        }

        let usable = || raw.formats.iter().filter(|format| format.is_usable());
        let audio = usable()
            .filter(|format| format.has_audio())
            .max_by_key(|format| format.audio_rank());

        let mut by_quality: BTreeMap<Reverse<u32>, Vec<&RawFormat>> = BTreeMap::new();
        for format in usable().filter(|format| format.has_video()) {
            if let Some(quality) = format.quality() {
                by_quality.entry(Reverse(quality)).or_default().push(format);
            }
        }
        let videos: Vec<VideoOption> = by_quality
            .into_iter()
            .filter_map(|(Reverse(quality), formats)| {
                let video = formats.into_iter().max_by_key(|f| f.video_rank(quality))?;
                // Some formats already include sound
                let extra = audio.filter(|_| !video.has_audio());
                let video_size = video.size(raw.duration);
                let size = match extra {
                    Some(audio) => video_size.zip(audio.size(raw.duration)).map(|(v, a)| v + a),
                    None => video_size,
                };
                Some(VideoOption {
                    quality,
                    size: size.map(|size| size as u64),
                    formats: match extra {
                        Some(audio) => format!("{}+{}", video.format_id, audio.format_id),
                        None => video.format_id.clone(),
                    },
                })
            })
            .collect();

        if videos.is_empty() && audio.is_none() {
            return Err(Error::unexpected("yt-dlp found no video or audio"));
        }

        Ok(Self {
            title: raw.title.unwrap_or_else(|| raw.id.clone()),
            id: raw.id,
            thumbnail: raw.thumbnail,
            duration: raw.duration,
            videos,
            audio: audio.map(|audio| AudioOption {
                // The MP3 is encoded again, so the size of the original does not matter
                mp3_size: raw
                    .duration
                    .map(|seconds| (seconds * MP3_BITS_PER_SECOND / 8.0) as u64),
                m4a_size: audio.size(raw.duration).map(|size| size as u64),
                format: audio.format_id.clone(),
            }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn analyze(formats: Value) -> Result<Analysis, Error> {
        let video = json!({ "id": "x", "title": "t", "duration": 100, "formats": formats });
        Analysis::from_json(video.to_string().as_bytes())
    }

    #[test]
    fn reads_a_real_video() {
        let json = include_bytes!("../tests/fixtures/big-buck-bunny.json");
        let video = Analysis::from_json(json).unwrap();
        assert_eq!(video.duration, Some(635.0));

        let chosen: Vec<_> = video
            .videos
            .iter()
            .map(|v| (v.quality, v.formats.as_str()))
            .collect();
        assert_eq!(
            chosen,
            [
                (2160, "401+140"),
                (1440, "400+140"),
                (1080, "299+140"),
                (720, "298+140"),
                (480, "135+140"),
                (360, "134+140"),
                (240, "133+140"),
                (144, "160+140"),
            ]
        );
        // The same size yt-dlp reports for 299+140
        assert_eq!(video.videos[2].size, Some(292_480_667));

        let audio = video.audio.unwrap();
        assert_eq!(audio.format, "140");
        assert_eq!(audio.m4a_size, Some(10_271_496));
        assert_eq!(audio.mp3_size, Some(15_240_000));
    }

    #[test]
    fn uses_the_label_or_the_short_side_as_quality() {
        let video = analyze(json!([
            { "format_id": "wide", "vcodec": "avc1", "width": 1920, "height": 800, "format_note": "1080p" },
            { "format_id": "vertical", "vcodec": "avc1", "width": 720, "height": 1280 },
        ]))
        .unwrap();
        let qualities: Vec<_> = video.videos.iter().map(|v| v.quality).collect();
        assert_eq!(qualities, [1080, 720]);
    }

    #[test]
    fn estimates_the_size_or_admits_it_is_unknown() {
        let video = analyze(json!([
            { "format_id": "a", "vcodec": "avc1", "width": 1920, "height": 1080, "tbr": 800 },
            { "format_id": "b", "vcodec": "avc1", "width": 1280, "height": 720 },
        ]))
        .unwrap();
        assert_eq!(video.videos[0].size, Some(10_000_000));
        assert_eq!(video.videos[1].size, None);
        assert_eq!(video.audio, None);
    }

    #[test]
    fn prefers_the_original_language() {
        let video = analyze(json!([
            { "format_id": "dub", "vcodec": "none", "acodec": "mp4a.40.2", "tbr": 200, "language_preference": -1 },
            { "format_id": "original", "vcodec": "none", "acodec": "mp4a.40.2", "tbr": 100, "language_preference": 10 },
        ]))
        .unwrap();
        assert_eq!(video.audio.unwrap().format, "original");
    }

    #[test]
    fn does_not_add_sound_twice() {
        let video = analyze(json!([
            { "format_id": "18", "vcodec": "avc1", "acodec": "mp4a.40.2", "width": 640, "height": 360, "filesize": 500 },
        ]))
        .unwrap();
        assert_eq!(video.videos[0].formats, "18");
        assert_eq!(video.videos[0].size, Some(500));
        assert_eq!(video.audio.unwrap().format, "18");
    }

    #[test]
    fn skips_protected_formats() {
        let drm = json!([{ "format_id": "1", "vcodec": "avc1", "width": 640, "height": 360, "has_drm": true }]);
        assert!(matches!(analyze(drm), Err(Error::Unexpected { .. })));
    }

    #[test]
    fn rejects_live_videos_and_broken_answers() {
        let live = json!({ "id": "x", "live_status": "is_live", "formats": [] }).to_string();
        assert_eq!(Analysis::from_json(live.as_bytes()), Err(Error::Live));
        assert!(matches!(
            Analysis::from_json(b"null"),
            Err(Error::Unexpected { .. })
        ));
    }
}
