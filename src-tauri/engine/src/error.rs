use serde::Serialize;

/// What went wrong. The interface picks the text to show for each case.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Error {
    InvalidLink,
    Private,
    Unavailable,
    AgeRestricted,
    RegionBlocked,
    Live,
    Offline,
    /// YouTube refused, usually because yt-dlp is out of date
    Rejected,
    NoSpace,
    /// The folder is gone or is protected
    CannotWrite,
    Cancelled,
    Unexpected {
        detail: String,
    },
}

/// Texts yt-dlp uses for each problem, in lowercase. Order matters: the first match wins,
/// because messages often start with a general "video unavailable".
const KNOWN: &[(&str, Error)] = &[
    ("no space left", Error::NoSpace),
    ("not enough space", Error::NoSpace),
    ("private video", Error::Private),
    ("video is private", Error::Private),
    ("confirm your age", Error::AgeRestricted),
    ("age-restricted", Error::AgeRestricted),
    ("in your country", Error::RegionBlocked),
    ("live event will begin", Error::Live),
    ("premieres in", Error::Live),
    ("not a bot", Error::Rejected),
    ("http error 403", Error::Rejected),
    ("http error 429", Error::Rejected),
    ("video unavailable", Error::Unavailable),
    ("video is unavailable", Error::Unavailable),
    ("video is not available", Error::Unavailable),
    ("recording is not available", Error::Unavailable),
    ("no longer available", Error::Unavailable),
    ("has been removed", Error::Unavailable),
    ("getaddrinfo failed", Error::Offline),
    ("failed to resolve", Error::Offline),
    ("name resolution", Error::Offline),
    ("network is unreachable", Error::Offline),
    ("failed to establish a new connection", Error::Offline),
    // From curl, which downloads the updates on Mac
    ("could not resolve host", Error::Offline),
    ("failed to connect", Error::Offline),
    ("timed out", Error::Offline),
];

impl Error {
    pub(crate) fn unexpected(detail: impl ToString) -> Self {
        Self::Unexpected {
            detail: detail.to_string(),
        }
    }

    /// Turns what yt-dlp wrote to stderr into an error. Warnings are ignored,
    /// because yt-dlp also prints them when everything goes well.
    pub(crate) fn from_stderr(stderr: &str) -> Self {
        let errors: Vec<&str> = stderr
            .lines()
            .filter(|line| line.contains("ERROR:"))
            .collect();
        let text = errors.join("\n");
        let lower = text.to_lowercase();
        KNOWN
            .iter()
            .find(|(pattern, _)| lower.contains(pattern))
            .map(|(_, error)| error.clone())
            .unwrap_or_else(|| {
                Self::unexpected(if text.is_empty() {
                    stderr.trim()
                } else {
                    &text
                })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_known_messages() {
        for (message, expected) in [
            (
                "ERROR: [youtube] aaaaaaaaaaa: This video is unavailable",
                Error::Unavailable,
            ),
            (
                "ERROR: [youtube] x: Private video. Sign in if you've been granted access to this video",
                Error::Private,
            ),
            (
                "ERROR: [youtube] x: Video unavailable. This video is private",
                Error::Private,
            ),
            (
                "ERROR: [youtube] x: Sign in to confirm your age. This video may be inappropriate for some users.",
                Error::AgeRestricted,
            ),
            (
                "ERROR: [youtube] x: Video unavailable. The uploader has not made this video available in your country",
                Error::RegionBlocked,
            ),
            (
                "ERROR: [youtube] x: This live event will begin in 3 hours.",
                Error::Live,
            ),
            (
                "ERROR: [youtube] x: Sign in to confirm you’re not a bot.",
                Error::Rejected,
            ),
            (
                "ERROR: [youtube] jfKfPfyJRdk: This live stream recording is not available.",
                Error::Unavailable,
            ),
            (
                "ERROR: unable to write data: [Errno 28] No space left on device",
                Error::NoSpace,
            ),
            (
                "ERROR: unable to download video data: HTTP Error 403: Forbidden",
                Error::Rejected,
            ),
            (
                "ERROR: [youtube] x: Unable to download API page: Failed to resolve 'www.youtube.com' ([Errno 11001] getaddrinfo failed)",
                Error::Offline,
            ),
        ] {
            assert_eq!(Error::from_stderr(message), expected, "{message}");
        }
    }

    #[test]
    fn keeps_the_detail_of_unknown_errors() {
        let stderr = "WARNING: [youtube] timed out. Retrying\nERROR: something new\n";
        assert_eq!(
            Error::from_stderr(stderr),
            Error::unexpected("ERROR: something new")
        );
        assert_eq!(Error::from_stderr("crash\n"), Error::unexpected("crash"));
    }
}
