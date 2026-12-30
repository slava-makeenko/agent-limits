//! Draws the tray images: on macOS one menu bar strip with a ring and the percent left per
//! entry; on Windows and Linux a round badge with the number inside (their trays have no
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

/// The encoder hues of the panel: light finish, then graphite.
fn hue(kind: Option<ProviderKind>, dark: bool) -> Option<&'static str> {
    Some(match (kind?, dark) {
        (ProviderKind::Codex, false) => "#2F6BFF",
        (ProviderKind::Codex, true) => "#4D82FF",
        (ProviderKind::Claude, false) => "#FF6A1A",
        (ProviderKind::Claude, true) => "#FF7A33",
        (ProviderKind::Antigravity, false) => "#18B46B",
        (ProviderKind::Antigravity, true) => "#22C47A",
    })
}

/// Colour of a number: ink, or the warning and critical inks of the panel.
fn level_ink(item: &TrayItem, dark: bool, ink: &'static str) -> &'static str {
    match (item.level, dark) {
        _ if item.dim || item.percent.is_none() => ink,
        (LevelDto::Critical, true) => "#FF6B6F",
        (LevelDto::Critical, false) => "#B3141F",
        (LevelDto::Warning, true) => "#F0B429",
        (LevelDto::Warning, false) => "#8A5D00",
        (LevelDto::Normal, _) => ink,
    }
}

/// A ring whose arc, from the top and clockwise, is the share left: the panel's encoder
/// reduced to the menu bar.
fn ring(
    cx: f32,
    cy: f32,
    radius: f32,
    stroke: f32,
    track: &str,
    arc: &str,
    percent: Option<u8>,
) -> String {
    let circle = std::f32::consts::TAU * radius;
    let mut svg = format!(
        r#"<circle cx="{cx}" cy="{cy}" r="{radius}" fill="none" stroke="{track}" stroke-width="{stroke}"/>"#
    );
    if let Some(percent) = percent.filter(|p| *p > 0) {
        let length = circle * f32::from(percent) / 100.0;
        svg.push_str(&format!(
            r#"<circle cx="{cx}" cy="{cy}" r="{radius}" fill="none" stroke="{arc}" stroke-width="{stroke}" stroke-dasharray="{length} {circle}" transform="rotate(-90 {cx} {cy})"/>"#
        ));
    }
    svg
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

    /// The macOS menu bar strip, at 2× (44 px tall = 22 pt): per item a ring in the
    /// provider's hue, its letter when two accounts of one provider sit side by side, and
    /// the percent left.
    pub fn strip(&self, items: &[TrayItem], dark: bool) -> Option<Picture> {
        const HEIGHT: f32 = 44.0;
        const RING: f32 = 28.0;
        const STROKE: f32 = 5.0;
        const TEXT: f32 = 26.0;
        const INITIAL: f32 = 22.0;
        const BASELINE: f32 = 31.5;
        let ink = if dark { "#FFFFFF" } else { "#000000" };
        let track = if dark { "#FFFFFF47" } else { "#0000002E" };
        let mut body = String::new();
        let mut x = 2.0_f32;
        for (index, item) in items.iter().enumerate() {
            if index > 0 {
                x += 16.0;
            }
            let opacity = if item.dim { 0.45 } else { 0.92 };
            if item.kind.is_none() && item.percent.is_none() {
                // The app's own mark before there are numbers: a small encoder, its ring and
                // a pointer turned up.
                let (cx, cy) = (x + RING / 2.0, HEIGHT / 2.0);
                body.push_str(&format!(
                    r#"<g opacity="{opacity}">{}<line x1="{cx}" y1="{cy}" x2="{cx}" y2="{}" stroke="{ink}" stroke-width="4" stroke-linecap="round"/></g>"#,
                    ring(cx, cy, (RING - STROKE) / 2.0, STROKE, track, ink, None),
                    cy - 7.0
                ));
                x += RING;
                continue;
            }
            let arc = if item.dim {
                ink
            } else {
                hue(item.kind, dark).unwrap_or(ink)
            };
            body.push_str(&format!(
                r#"<g opacity="{opacity}">{}</g>"#,
                ring(
                    x + RING / 2.0,
                    HEIGHT / 2.0,
                    (RING - STROKE) / 2.0,
                    STROKE,
                    track,
                    arc,
                    item.percent
                )
            ));
            x += RING + 7.0;
            if let Some(initial) = item.initial {
                let letter = initial.to_string();
                let (left, width) = self.measure(&letter, INITIAL, 650);
                body.push_str(&format!(
                    r#"<text x="{}" y="{BASELINE}" font-family="{}" font-size="{INITIAL}" font-weight="650" fill="{ink}" opacity="{}">{}</text>"#,
                    x - left,
                    escape(&self.family),
                    opacity * 0.6,
                    escape(&letter)
                ));
                x += width + 5.0;
            }
            let text = percent_text(item);
            let (left, width) = self.measure(&text, TEXT, 500);
            body.push_str(&format!(
                r#"<text x="{}" y="{BASELINE}" font-family="{}" font-size="{TEXT}" font-weight="500" fill="{}" opacity="{opacity}">{}</text>"#,
                x - left,
                escape(&self.family),
                level_ink(item, dark, ink),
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

    /// A 32 × 32 tray badge: a graphite dial with the ring in the provider's hue and the
    /// number left inside (these trays have no room for text beside the icon).
    pub fn badge(&self, item: &TrayItem) -> Option<Picture> {
        const SIZE: f32 = 32.0;
        const STROKE: f32 = 3.5;
        let arc = if item.dim {
            "#9C9C95"
        } else {
            hue(item.kind, true).unwrap_or("#F2F2EE")
        };
        let number = if item.dim {
            "#C6C6C0"
        } else {
            level_ink(item, true, "#FFFFFF")
        };
        let text = item
            .percent
            .map_or_else(|| "—".to_owned(), |p| p.to_string());
        let size = if text.chars().count() > 2 { 11.5 } else { 15.0 };
        let (left, width) = self.measure(&text, size, 700);
        let x = (SIZE - width) / 2.0 - left;
        let svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32"><circle cx="16" cy="16" r="16" fill="#1F2023"/>{}<text x="{x}" y="{}" font-family="{}" font-size="{size}" font-weight="700" fill="{number}">{}</text></svg>"##,
            ring(16.0, 16.0, 13.0, STROKE, "#FFFFFF2E", arc, item.percent),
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
            assert!(painted(&badge) > 32 * 32 * 3 / 4 - 40);
        }
    }
}
