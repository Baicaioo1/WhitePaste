use crate::models::ClipKind;
use regex::Regex;
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassifiedText {
    pub kind: ClipKind,
    pub color_hex: Option<String>,
    pub color_rgb: Option<String>,
}

fn hex_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$").unwrap())
}

fn rgb_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)^rgba?\(\s*(\d{1,3})\s*,\s*(\d{1,3})\s*,\s*(\d{1,3})(?:\s*,\s*(0|1|0?\.\d+))?\s*\)$").unwrap()
    })
}

fn hsl_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)^hsla?\(\s*(\d{1,3}(?:\.\d+)?)\s*,\s*(\d{1,3}(?:\.\d+)?)%\s*,\s*(\d{1,3}(?:\.\d+)?)%(?:\s*,\s*(0|1|0?\.\d+))?\s*\)$").unwrap()
    })
}

fn parse_color(trimmed: &str) -> Option<(String, String)> {
    if let Some(caps) = hex_re().captures(trimmed) {
        let raw = caps.get(1)?.as_str();
        let (r, g, b) = if raw.len() == 3 {
            let mut it = raw.chars();
            let c1 = it.next()?;
            let c2 = it.next()?;
            let c3 = it.next()?;
            (
                u8::from_str_radix(&format!("{c1}{c1}"), 16).ok()?,
                u8::from_str_radix(&format!("{c2}{c2}"), 16).ok()?,
                u8::from_str_radix(&format!("{c3}{c3}"), 16).ok()?,
            )
        } else {
            (
                u8::from_str_radix(&raw[0..2], 16).ok()?,
                u8::from_str_radix(&raw[2..4], 16).ok()?,
                u8::from_str_radix(&raw[4..6], 16).ok()?,
            )
        };
        let norm_hex = if raw.len() == 8 {
            format!("#{}", raw.to_uppercase())
        } else {
            format!("#{r:02X}{g:02X}{b:02X}")
        };
        return Some((norm_hex, format!("rgb({r}, {g}, {b})")));
    }

    if let Some(caps) = rgb_re().captures(trimmed) {
        let r: u16 = caps.get(1)?.as_str().parse().ok()?;
        let g: u16 = caps.get(2)?.as_str().parse().ok()?;
        let b: u16 = caps.get(3)?.as_str().parse().ok()?;
        if r <= 255 && g <= 255 && b <= 255 {
            let hex = format!("#{r:02X}{g:02X}{b:02X}");
            let rgb = if let Some(a) = caps.get(4) {
                format!("rgba({r}, {g}, {b}, {})", a.as_str())
            } else {
                format!("rgb({r}, {g}, {b})")
            };
            return Some((hex, rgb));
        }
    }

    if let Some(caps) = hsl_re().captures(trimmed) {
        let h: f64 = caps.get(1)?.as_str().parse().ok()?;
        let s: f64 = caps.get(2)?.as_str().parse().ok()?;
        let l: f64 = caps.get(3)?.as_str().parse().ok()?;
        if h <= 360.0 && s <= 100.0 && l <= 100.0 {
            let (r, g, b) = hsl_to_rgb(h, s / 100.0, l / 100.0);
            return Some((
                format!("#{r:02X}{g:02X}{b:02X}"),
                format!("rgb({r}, {g}, {b})"),
            ));
        }
    }

    None
}

fn hsl_to_rgb(h: f64, s: f64, l: f64) -> (u8, u8, u8) {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
    let m = l - c / 2.0;
    let (r1, g1, b1) = match h {
        h if h < 60.0 => (c, x, 0.0),
        h if h < 120.0 => (x, c, 0.0),
        h if h < 180.0 => (0.0, c, x),
        h if h < 240.0 => (0.0, x, c),
        h if h < 300.0 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (
        ((r1 + m) * 255.0).round() as u8,
        ((g1 + m) * 255.0).round() as u8,
        ((b1 + m) * 255.0).round() as u8,
    )
}

fn is_url(trimmed: &str) -> bool {
    if trimmed.contains(char::is_whitespace) || trimmed.len() > 2048 {
        return false;
    }
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return false;
    }
    url::Url::parse(trimmed)
        .map(|u| u.host_str().is_some())
        .unwrap_or(false)
}

const MAX_CODE_INSPECT_BYTES: usize = 64 * 1024;

fn utf8_prefix(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

fn looks_like_code(text: &str) -> bool {
    let trimmed = utf8_prefix(text.trim(), MAX_CODE_INSPECT_BYTES);
    if trimmed.len() < 8 {
        return false;
    }

    // Valid JSON object or array (only parse full text when bounded within 64 KiB)
    if text.trim().len() <= MAX_CODE_INSPECT_BYTES
        && ((trimmed.starts_with('{') && trimmed.ends_with('}'))
            || (trimmed.starts_with('[') && trimmed.ends_with(']')))
        && serde_json::from_str::<serde_json::Value>(trimmed).is_ok()
    {
        return true;
    }

    let tokens = [
        "const ", "let ", "var ", "function ", "async ", "export ", "import ",
        "fn ", "pub fn ", "impl ", "struct ", "enum ", "def ", "class ",
        "return ", "SELECT ", "INSERT ", "UPDATE ", "DELETE ", "CREATE TABLE",
        "#!/", "package ", "interface ", "type ", "=>", "->", "::",
    ];
    let hit_count = tokens.iter().filter(|t| trimmed.contains(*t)).count();
    let has_braces = trimmed.contains('{') && trimmed.contains('}');
    let mut line_count = 0usize;
    let mut has_semicolons = 0usize;
    let mut indented = 0usize;
    for l in trimmed.lines() {
        line_count += 1;
        if l.trim_end().ends_with(';') {
            has_semicolons += 1;
        }
        if l.starts_with("  ") || l.starts_with('\t') {
            indented += 1;
        }
    }

    (hit_count >= 2 && (line_count >= 2 || has_braces))
        || (hit_count >= 1 && (has_braces || indented >= 1 || has_semicolons >= 2))
        || (line_count >= 3 && has_braces && indented >= 1)
}

pub fn classify_text(text: &str, has_html_or_rtf: bool) -> ClassifiedText {
    let trimmed = text.trim();

    if let Some((hex, rgb)) = parse_color(trimmed) {
        return ClassifiedText {
            kind: ClipKind::Color,
            color_hex: Some(hex),
            color_rgb: Some(rgb),
        };
    }

    if is_url(trimmed) {
        return ClassifiedText {
            kind: ClipKind::Link,
            color_hex: None,
            color_rgb: None,
        };
    }

    if looks_like_code(text) {
        return ClassifiedText {
            kind: ClipKind::Code,
            color_hex: None,
            color_rgb: None,
        };
    }

    ClassifiedText {
        kind: if has_html_or_rtf {
            ClipKind::RichText
        } else {
            ClipKind::Text
        },
        color_hex: None,
        color_rgb: None,
    }
}

pub fn is_app_ignored(ignored_apps: &[String], app_name: Option<&str>, bundle_id: Option<&str>) -> bool {
    let name_l = app_name.map(|s| s.to_lowercase());
    let bundle_l = bundle_id.map(|s| s.to_lowercase());
    ignored_apps.iter().any(|rule| {
        let r = rule.trim().to_lowercase();
        if r.is_empty() {
            return false;
        }
        name_l.as_deref().map(|n| n.contains(&r)).unwrap_or(false)
            || bundle_l.as_deref().map(|b| b.contains(&r)).unwrap_or(false)
    })
}

pub fn has_privacy_format(formats: &[String]) -> bool {
    has_privacy_format_with_history_flag(formats, None)
}

/// Windows `CanIncludeInClipboardHistory` is a DWORD where `0` excludes and `1` explicitly allows.
pub fn has_privacy_format_with_history_flag(
    formats: &[String],
    can_include_history: Option<u32>,
) -> bool {
    if can_include_history == Some(0) {
        return true;
    }
    const SENSITIVE_MARKERS: &[&str] = &[
        "org.nspasteboard.concealedtype",
        "org.nspasteboard.transienttype",
        "org.nspasteboard.autogeneratedtype",
        "com.agilebits.onepassword",
        "excludeclipboardcontentfrommonitorprocessing",
        "clipboard view ignore",
    ];
    formats.iter().any(|f| {
        let lower = f.to_lowercase();
        if lower.contains("canincludeinclipboardhistory") {
            return can_include_history != Some(1);
        }
        SENSITIVE_MARKERS.iter().any(|m| lower.contains(m))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_colors_links_code_and_text() {
        let c1 = classify_text("#0a84ff", false);
        assert_eq!(c1.kind, ClipKind::Color);
        assert_eq!(c1.color_hex.as_deref(), Some("#0A84FF"));
        assert_eq!(c1.color_rgb.as_deref(), Some("rgb(10, 132, 255)"));

        let c2 = classify_text("rgb(255, 69, 58)", false);
        assert_eq!(c2.kind, ClipKind::Color);
        assert_eq!(c2.color_hex.as_deref(), Some("#FF453A"));

        let l = classify_text("https://tauri.app/v2/guide/", false);
        assert_eq!(l.kind, ClipKind::Link);
        assert!(has_privacy_format_with_history_flag(&["CanIncludeInClipboardHistory".to_string()], Some(0)));
        assert!(!has_privacy_format_with_history_flag(&["CanIncludeInClipboardHistory".to_string()], Some(1)));

        let huge = "plain text line ".repeat(700_000);
        let t0 = std::time::Instant::now();
        let _ = classify_text(&huge, false);
        assert!(t0.elapsed() < std::time::Duration::from_millis(100));

        let code = classify_text("pub fn hello() {\n  println!(\"hi\");\n}", false);
        assert_eq!(code.kind, ClipKind::Code);

        let json = classify_text("{\"name\": \"WhitePaste\", \"v\": 1}", false);
        assert_eq!(json.kind, ClipKind::Code);

        let plain = classify_text("今天下午三点开会", false);
        assert_eq!(plain.kind, ClipKind::Text);
    }

    #[test]
    fn privacy_detection_and_ignore_list() {
        assert!(has_privacy_format(&["org.nspasteboard.ConcealedType".to_string()]));
        assert!(has_privacy_format(&["ExcludeClipboardContentFromMonitorProcessing".to_string()]));
        assert!(!has_privacy_format(&["public.utf8-plain-text".to_string()]));

        let rules = vec!["1Password".to_string(), "bitwarden".to_string()];
        assert!(is_app_ignored(&rules, Some("1Password 8"), None));
        assert!(is_app_ignored(&rules, None, Some("com.bitwarden.desktop")));
        assert!(!is_app_ignored(&rules, Some("VS Code"), Some("com.microsoft.VSCode")));
    }
}
