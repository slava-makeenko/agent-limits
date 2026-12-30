//! Draws the tray images: on macOS one menu bar strip with a glyph and the percent left
//! per account; on Windows and Linux a square badge with the number (their trays have no
//! room for text). SVG rendered with resvg, text in the system UI font.

use std::sync::Arc;

use limits_domain::ProviderKind;
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{FontdbResolver, Options, Resolvers, Tree, fontdb};

use crate::dto::LevelDto;

/// One entry of the tray.
#[derive(Debug, Clone, PartialEq)]
pub struct TrayItem {
    /// `None`: the app's own glyph (combined mode, no accounts).
    pub kind: Option<ProviderKind>,
    /// Tells two accounts of one provider apart ("W", "P").
    pub initial: Option<char>,
    /// Whole percent left; `None` shows "—".
    pub percent: Option<u8>,
    pub level: LevelDto,
    /// Old numbers or a failed read: drawn faded.
    pub dim: bool,
}

/// RGBA pixels, not premultiplied.
pub struct Picture {
    pub rgba: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

const GLYPH_CODEX: &str = "M7 2h10q5 0 5 5v10q0 5-5 5H7q-5 0-5-5V7q0-5 5-5ZM7 8l4 4-4 4m6 0h4";
const GLYPH_CLAUDE: &str = "M12 2v20M2 12h20M5 5l14 14M5 19 19 5";
const GLYPH_ANTIGRAVITY: &str = "M3 19Q8 14 12 4Q16 14 21 19";
const GLYPH_APP: &str = "M4 7h16M4 12h11M4 17h7";

const CLAUDE: &str = "#D97757";
const ANTIGRAVITY: &str = "#4C8DF6";

fn glyph(kind: Option<ProviderKind>) -> &'static str {
    match kind {
        Some(ProviderKind::Codex) => GLYPH_CODEX,
        Some(ProviderKind::Claude) => GLYPH_CLAUDE,
        Some(ProviderKind::Antigravity) => GLYPH_ANTIGRAVITY,
        None => GLYPH_APP,
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn percent_text(item: &TrayItem) -> String {
    item.percent
        .map_or_else(|| "—".to_owned(), |p| format!("{p}%"))
}

pub struct Renderer {
    fonts: FontdbResolver,
    family: String,
}

impl Renderer {
    /// Loads one system UI font (SF on macOS, Segoe UI on Windows), or every system font
    /// on Linux. Takes a few milliseconds; done once.
    pub fn new() -> Self {
        let mut db = fontdb::Database::new();
        let candidates: &[&str] = if cfg!(target_os = "macos") {
            &[
                "/System/Library/Fonts/SFNS.ttf",
                "/System/Library/Fonts/HelveticaNeue.ttc",
            ]
        } else if cfg!(windows) {
            &[
                "C:\\Windows\\Fonts\\segoeuib.ttf",
                "C:\\Windows\\Fonts\\segoeui.ttf",
                "C:\\Windows\\Fonts\\arialbd.ttf",
            ]
        } else {
            &[]
        };
        for path in candidates {
            if db.load_font_file(path).is_ok() {
                break;
            }
        }
        if db.is_empty() {
            db.load_system_fonts();
        }
        let family = db
            .faces()
            .next()
            .and_then(|face| face.families.first().map(|(name, _)| name.clone()))
            .unwrap_or_else(|| "sans-serif".into());
        let db = Arc::new(db);
        Self {
            fonts: FontdbResolver::new(move || db),
            family,
        }
    }

    fn tree(&self, svg: &str) -> Option<Tree> {
        let resolvers = Resolvers {
            font: &self.fonts,
            ..Resolvers::default()
        };
        Tree::from_str(svg, &Options::default(), &resolvers).ok()
    }

    /// Ink extent of a text: (left bearing, width).
    fn measure(&self, text: &str, size: f32, weight: u16) -> (f32, f32) {
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="600" height="80"><text x="0" y="60" font-family="{}" font-size="{size}" font-weight="{weight}">{}</text></svg>"#,
            escape(&self.family),
            escape(text)
        );
        self.tree(&svg)
            .and_then(|tree| tree.root().abs_bounding_box())
            .map_or((0.0, size * 0.6 * text.chars().count() as f32), |b| {
                (b.x(), b.width())
            })
    }

    fn rasterize(&self, svg: &str, width: u32, height: u32) -> Option<Picture> {
        let tree = self.tree(svg)?;
        let mut pixmap = Pixmap::new(width, height)?;
        resvg::render(&tree, Transform::identity(), &mut pixmap.as_mut());
        let rgba = pixmap
            .pixels()
            .iter()
            .flat_map(|p| {
                let c = p.demultiply();
                [c.red(), c.green(), c.blue(), c.alpha()]
            })
            .collect();
        Some(Picture {
            rgba,
            width,
            height,
        })
    }

    /// The macOS menu bar strip, at 2× (44 px tall = 22 pt).
    pub fn strip(&self, items: &[TrayItem], dark: bool) -> Option<Picture> {
        const HEIGHT: f32 = 44.0;
        const GLYPH: f32 = 30.0;
        const TEXT: f32 = 26.0;
        const INITIAL: f32 = 19.0;
        const BASELINE: f32 = 31.5;
        let foreground = if dark { "#FFFFFF" } else { "#000000" };
        let mut body = String::new();
        let mut x = 2.0_f32;
        for (index, item) in items.iter().enumerate() {
            if index > 0 {
                x += 14.0;
            }
            let opacity = if item.dim { 0.45 } else { 0.9 };
            let glyph_color = match item.kind {
                Some(ProviderKind::Claude) => CLAUDE,
                Some(ProviderKind::Antigravity) => ANTIGRAVITY,
                _ => foreground,
            };
            let scale = GLYPH / 24.0;
            body.push_str(&format!(
                r#"<path d="{}" transform="translate({x} {}) scale({scale})" fill="none" stroke="{glyph_color}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" opacity="{opacity}"/>"#,
                glyph(item.kind),
                (HEIGHT - GLYPH) / 2.0
            ));
            x += GLYPH + 4.0;
            if let Some(initial) = item.initial {
                let letter = initial.to_string();
                let (left, width) = self.measure(&letter, INITIAL, 600);
                body.push_str(&format!(
                    r#"<text x="{}" y="{BASELINE}" font-family="{}" font-size="{INITIAL}" font-weight="600" fill="{foreground}" opacity="{}">{}</text>"#,
                    x - left,
                    escape(&self.family),
                    opacity * 0.75,
                    escape(&letter)
                ));
                x += width + 4.0;
            }
            let text = percent_text(item);
            let color = match (item.level, dark) {
                _ if item.dim || item.percent.is_none() => foreground,
                (LevelDto::Critical, true) => "#FF6369",
                (LevelDto::Critical, false) => "#D93640",
                (LevelDto::Warning, true) => "#F5B52E",
                (LevelDto::Warning, false) => "#A86F00",
                (LevelDto::Normal, _) => foreground,
            };
            let (left, width) = self.measure(&text, TEXT, 500);
            body.push_str(&format!(
                r#"<text x="{}" y="{BASELINE}" font-family="{}" font-size="{TEXT}" font-weight="500" fill="{color}" opacity="{opacity}">{}</text>"#,
                x - left,
                escape(&self.family),
                escape(&text)
            ));
            x += width;
        }
        let width = (x + 2.0).ceil().max(HEIGHT) as u32;
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{HEIGHT}" viewBox="0 0 {width} {HEIGHT}">{body}</svg>"#
        );
        self.rasterize(&svg, width, HEIGHT as u32)
    }

    /// A 32 × 32 tray badge: rounded square in the provider's (or the warning) colour with
    /// the number in white.
    pub fn badge(&self, item: &TrayItem) -> Option<Picture> {
        const SIZE: f32 = 32.0;
        let background = match (item.level, item.kind) {
            _ if item.dim || item.percent.is_none() => "#6B7079",
            (LevelDto::Critical, _) => "#E5484D",
            (LevelDto::Warning, _) => "#D99A06",
            (_, Some(ProviderKind::Claude)) => CLAUDE,
            (_, Some(ProviderKind::Antigravity)) => ANTIGRAVITY,
            _ => "#3A3E46",
        };
        let text = item
            .percent
            .map_or_else(|| "—".to_owned(), |p| p.to_string());
        let size = if text.chars().count() > 2 { 15.0 } else { 21.0 };
        let (left, width) = self.measure(&text, size, 700);
        let x = (SIZE - width) / 2.0 - left;
        let svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32"><rect x="0.5" y="0.5" width="31" height="31" rx="7" fill="{background}"/><text x="{x}" y="{}" font-family="{}" font-size="{size}" font-weight="700" fill="#FFFFFF">{}</text></svg>"##,
            SIZE / 2.0 + size * 0.36,
            escape(&self.family),
            escape(&text)
        );
        self.rasterize(&svg, SIZE as u32, SIZE as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(kind: Option<ProviderKind>, percent: Option<u8>, level: LevelDto) -> TrayItem {
        TrayItem {
            kind,
            initial: None,
            percent,
            level,
            dim: false,
        }
    }

    fn painted(picture: &Picture) -> usize {
        picture.rgba.chunks(4).filter(|p| p[3] > 0).count()
    }

    #[test]
    fn strip_grows_with_items_and_draws_text() {
        let renderer = Renderer::new();
        let one = renderer
            .strip(
                &[item(Some(ProviderKind::Codex), Some(62), LevelDto::Normal)],
                true,
            )
            .unwrap();
        let mut two_items = vec![item(Some(ProviderKind::Codex), Some(62), LevelDto::Normal)];
        two_items.push(TrayItem {
            initial: Some('P'),
            ..item(Some(ProviderKind::Claude), Some(8), LevelDto::Critical)
        });
        let two = renderer.strip(&two_items, false).unwrap();
        assert_eq!(one.height, 44);
        assert!(two.width > one.width + 40);
        assert_eq!(one.rgba.len(), (one.width * one.height * 4) as usize);
        // The percent is really drawn, not only the glyph.
        let glyph_only = renderer
            .strip(
                &[item(Some(ProviderKind::Codex), None, LevelDto::Normal)],
                true,
            )
            .unwrap();
        assert!(painted(&one) > painted(&glyph_only));
    }

    #[test]
    fn badge_is_square_and_filled() {
        let renderer = Renderer::new();
        for percent in [Some(5), Some(62), Some(100), None] {
            let badge = renderer
                .badge(&item(
                    Some(ProviderKind::Claude),
                    percent,
                    LevelDto::Warning,
                ))
                .unwrap();
            assert_eq!((badge.width, badge.height), (32, 32));
            assert!(painted(&badge) > 32 * 32 * 3 / 4);
        }
    }
}
