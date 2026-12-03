use std::fmt::Debug;

/// Replace route-key formatting and parsing as a pair.
pub trait RouteKeys: Debug + Send + Sync + 'static {
    /// Format a canonical route key for an integer, UUID, ULID, or custom identifier.
    fn build(&self, slug: &str, identifier: &str, separator: &str) -> String;
    /// Extract an identifier, or return None for malformed keys.
    fn identifier(&self, value: &str, separator: &str) -> Option<String>;
}

/// The default `{slug}{separator}{id}` format.
#[derive(Debug, Clone, Copy, Default)]
pub struct SelfHealingRouteKeys;

impl RouteKeys for SelfHealingRouteKeys {
    fn build(&self, slug: &str, identifier: &str, separator: &str) -> String {
        if slug.is_empty() {
            identifier.into()
        } else {
            format!("{slug}{separator}{identifier}")
        }
    }

    fn identifier(&self, value: &str, separator: &str) -> Option<String> {
        if separator.is_empty() || value.is_empty() {
            return None;
        }
        let identifier = value
            .rsplit_once(separator)
            .map_or(value, |(_, identifier)| identifier);
        (!identifier.is_empty()).then(|| identifier.into())
    }
}

/// A resolved model exists, but its incoming route key is stale.
/// Applications can replace the provider's renderer to log, reject, or customize redirects.
#[derive(Debug, Clone, thiserror::Error)]
#[error("Stale self-healing route key {stale:?}; canonical key is {canonical:?}")]
pub struct StaleSelfHealingUrl {
    /// Incoming route key.
    pub stale: String,
    /// Current route key.
    pub canonical: String,
}

impl StaleSelfHealingUrl {
    /// Redirect the matching URL segment with 308, preserving the query string.
    /// Returns None if the request does not contain the stale key as a whole segment.
    pub fn redirect(&self, request: &laravel::http::Request) -> Option<laravel::http::Redirect> {
        use percent_encoding::{CONTROLS, percent_decode_str, utf8_percent_encode};
        const SEGMENT: &percent_encoding::AsciiSet = &CONTROLS
            .add(b' ')
            .add(b'"')
            .add(b'#')
            .add(b'%')
            .add(b'/')
            .add(b'<')
            .add(b'>')
            .add(b'?')
            .add(b'`')
            .add(b'{')
            .add(b'}')
            .add(b'\\');
        let mut segments: Vec<_> = request.path().split('/').map(str::to_owned).collect();
        let position = segments.iter().rposition(|segment| {
            percent_decode_str(segment)
                .decode_utf8()
                .is_ok_and(|segment| segment == self.stale)
        })?;
        segments[position] = utf8_percent_encode(&self.canonical, SEGMENT).to_string();
        let mut target = format!("/{}", segments.join("/").trim_start_matches('/'));
        if let Some(query) = request.uri().query() {
            target.push('?');
            target.push_str(query);
        }
        Some(laravel::http::Redirect::to(target).status(308))
    }
}
