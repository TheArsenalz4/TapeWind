use url::Url;

/// The 11-character ID of a YouTube video. Having one means the link was checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoId(String);

impl VideoId {
    /// Finds the video ID in a link, or returns `None` if it is not a link to one video.
    pub fn from_link(link: &str) -> Option<Self> {
        let link = link.trim();
        // People often copy "youtube.com/..." without the start
        let url = if link.contains("://") {
            Url::parse(link)
        } else {
            Url::parse(&format!("https://{link}"))
        }
        .ok()?;

        let plain = url.scheme() == "https"
            && url.port().is_none()
            && url.username().is_empty()
            && url.password().is_none();
        if !plain {
            return None;
        }

        let mut path = url.path_segments()?;
        let first = path.next()?;
        let id = match url.host_str()? {
            "youtu.be" => first.to_owned(),
            "youtube.com" | "www.youtube.com" | "m.youtube.com" | "music.youtube.com" => {
                match first {
                    "watch" => url
                        .query_pairs()
                        .find(|(key, _)| key == "v")?
                        .1
                        .into_owned(),
                    "shorts" | "live" => path.next()?.to_owned(),
                    _ => return None,
                }
            }
            _ => return None,
        };

        Self::new(&id)
    }

    /// Checks that the text has the shape of a video ID.
    pub(crate) fn new(id: &str) -> Option<Self> {
        let valid = id.len() == 11
            && id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        valid.then(|| Self(id.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// A clean link built from the ID. This is what yt-dlp gets, never the pasted text.
    pub fn watch_url(&self) -> String {
        format!("https://www.youtube.com/watch?v={}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "aqz-KE-bpKQ";

    #[test]
    fn accepts_links_to_one_video() {
        for link in [
            "https://www.youtube.com/watch?v=aqz-KE-bpKQ",
            "https://youtube.com/watch?v=aqz-KE-bpKQ&t=42s",
            "https://m.youtube.com/watch?app=desktop&v=aqz-KE-bpKQ",
            "https://music.youtube.com/watch?v=aqz-KE-bpKQ",
            "https://youtu.be/aqz-KE-bpKQ?si=abc",
            "https://www.youtube.com/shorts/aqz-KE-bpKQ",
            "https://www.youtube.com/live/aqz-KE-bpKQ?feature=share",
            // A video opened from a playlist is still one video
            "https://www.youtube.com/watch?v=aqz-KE-bpKQ&list=PL123&index=2",
            "  youtu.be/aqz-KE-bpKQ \n",
            "https://WWW.YouTube.com/watch?v=aqz-KE-bpKQ",
        ] {
            let id = VideoId::from_link(link).unwrap_or_else(|| panic!("rejected {link}"));
            assert_eq!(id.as_str(), ID, "{link}");
        }
    }

    #[test]
    fn rejects_everything_else() {
        for link in [
            "",
            "hola",
            "http://www.youtube.com/watch?v=aqz-KE-bpKQ",
            "file:///C:/Windows/win.ini",
            "javascript:alert(1)",
            "https://vimeo.com/12345678901",
            "https://youtube.com.evil.com/watch?v=aqz-KE-bpKQ",
            "https://evil.com/?u=https://youtu.be/aqz-KE-bpKQ",
            "https://youtube.com@evil.com/watch?v=aqz-KE-bpKQ",
            "https://user:pass@youtube.com/watch?v=aqz-KE-bpKQ",
            "https://youtube.com:8080/watch?v=aqz-KE-bpKQ",
            "https://www.youtube.com/playlist?list=PL123",
            "https://www.youtube.com/@Blender",
            "https://www.youtube.com/watch",
            "https://www.youtube.com/watch?v=short",
            "https://www.youtube.com/watch?v=aqz-KE-bpKQextra",
            "https://youtu.be/--exec=calc",
            "https://youtu.be/aqz-KE%20bpK",
            "--exec=calc.exe",
        ] {
            assert_eq!(VideoId::from_link(link), None, "accepted {link}");
        }
    }

    #[test]
    fn builds_a_clean_link() {
        let id = VideoId::from_link("https://youtu.be/aqz-KE-bpKQ?si=tracking").unwrap();
        assert_eq!(
            id.watch_url(),
            "https://www.youtube.com/watch?v=aqz-KE-bpKQ"
        );
    }
}
