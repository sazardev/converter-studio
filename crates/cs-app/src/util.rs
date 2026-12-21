//! Small UI-independent helpers for the desktop app.

use std::path::Path;

use cs_engine::Format;

/// Platform UI font family with real weight/italic faces available.
///
/// GPUI's Linux default maps to "IBM Plex Sans", which is often absent and
/// falls back without weight matching. "Noto Sans" is ubiquitous on Linux and
/// ships regular/bold/italic faces; macOS and Windows keep the system UI font.
pub(crate) const fn ui_font_family() -> &'static str {
    #[cfg(target_os = "linux")]
    {
        "Noto Sans"
    }
    #[cfg(not(target_os = "linux"))]
    {
        ".SystemUIFont"
    }
}

/// Deterministic monospace family per platform for preview code blocks.
pub(crate) const fn mono_family() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "Menlo"
    }
    #[cfg(target_os = "windows")]
    {
        "Consolas"
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        "DejaVu Sans Mono"
    }
}

/// Trim a setting string, mapping blank values to `None`.
pub(crate) fn non_empty(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

/// Human label for an output format.
pub(crate) const fn format_label(format: Format) -> &'static str {
    match format {
        Format::Pdf => "PDF",
        Format::Epub => "EPUB",
        Format::Kindle => "Kindle",
    }
}

/// Format a Unix millisecond timestamp as local `YYYY-MM-DD HH:MM`.
pub(crate) fn format_timestamp(ms: i64) -> String {
    let seconds = ms / 1000;
    match time::OffsetDateTime::from_unix_timestamp(seconds) {
        Ok(dt) => {
            let offset = time::UtcOffset::current_local_offset().unwrap_or(time::UtcOffset::UTC);
            let dt = dt.to_offset(offset);
            format!(
                "{:04}-{:02}-{:02} {:02}:{:02}",
                dt.year(),
                u8::from(dt.month()),
                dt.day(),
                dt.hour(),
                dt.minute()
            )
        },
        Err(_) => "—".to_owned(),
    }
}

/// Open a file or folder with the platform default handler.
pub(crate) fn open_in_os(path: &Path) -> bool {
    #[cfg(target_os = "macos")]
    let mut command = {
        let mut c = std::process::Command::new("open");
        c.arg(path);
        c
    };
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut c = std::process::Command::new("cmd");
        c.args(["/C", "start", ""]).arg(path);
        c
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut command = {
        let mut c = std::process::Command::new("xdg-open");
        c.arg(path);
        c
    };
    command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .is_ok()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn non_empty_trims_and_filters_blank_values() {
        assert_eq!(
            non_empty("  /usr/bin/chrome "),
            Some("/usr/bin/chrome".to_owned())
        );
        assert_eq!(non_empty("   "), None);
        assert_eq!(non_empty(""), None);
    }

    #[test]
    fn timestamps_render_local_date_time() {
        assert_eq!(format_timestamp(0).len(), 16);
        assert!(format_timestamp(0).contains(':'));
        assert_eq!(format_timestamp(i64::MIN), "—");
    }
}
