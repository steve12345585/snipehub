//! The header's SnipeHub logo, in the style chosen in Settings > Appearance.
//!
//! Invariants: every style paints the supplied Snipe brand files untinted; nothing is redrawn,
//! clipped or measured here (the downstream kit ships PNGs and has no split white part files,
//! so the tinted styles upstream supports all render the supplied art). The logo keeps the
//! brand's own colours whatever the theme: a theme recolours the header behind it, never the
//! logo. The marks are Snipe trademarks (`docs/brand/LICENSE-brand.txt`).

use egui::{Color32, Rect, Ui, Vec2, vec2};
use serde::{Deserialize, Serialize};

use crate::theme::Tokens;

/// How the SnipeHub logo is drawn in the header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LogoStyle {
    /// The wordmark as supplied: black or white for the "A" and the letters.
    Wordmark,
    /// The whole wordmark in the brand blue.
    AccentWordmark,
    /// The "A" alone, in black or white.
    Mark,
    /// The "A" alone, in the brand blue.
    AccentMark,
    /// The white "A" on a brand blue tile.
    Tile,
    /// The wordmark with the "A" in the brand blue. Default, including unknown future styles.
    #[default]
    #[serde(other)]
    AccentA,
}

impl LogoStyle {
    pub const ALL: [Self; 6] = [Self::AccentA, Self::Wordmark, Self::AccentWordmark, Self::Mark, Self::AccentMark, Self::Tile];

    pub fn label(self) -> &'static str {
        match self {
            Self::Wordmark => tl!("Wordmark"),
            Self::AccentA => tl!("Wordmark, accent A"),
            Self::AccentWordmark => tl!("Accent wordmark"),
            Self::Mark => tl!("A mark"),
            Self::AccentMark => tl!("Accent A mark"),
            Self::Tile => tl!("A mark on accent"),
        }
    }

    fn has_letters(self) -> bool {
        matches!(self, Self::Wordmark | Self::AccentA | Self::AccentWordmark)
    }
}

/// The brand's colours: the accent blue of the Snipe mark, and the black and the white the
/// supplied wordmark PNGs draw (`snipe-hub-wordmark-light.png`, `snipe-hub-wordmark-dark.png`).
const BRAND_BLUE: Color32 = Color32::from_rgb(0x4e, 0x7b, 0xfb);
const BRAND_BLACK: Color32 = Color32::from_rgb(0x0b, 0x0b, 0x0c);
const BRAND_WHITE: Color32 = Color32::from_rgb(0xf2, 0xf1, 0xee);

/// Whether the white logo stands out more than the black one on `back`.
fn white_on(back: Color32) -> bool {
    let rgba = |c: Color32| craft_theme::Rgba(c.to_srgba_unmultiplied());
    craft_theme::contrast_ratio(rgba(BRAND_WHITE), rgba(back)) >= craft_theme::contrast_ratio(rgba(BRAND_BLACK), rgba(back))
}

/// The wordmark's height in the header, and the side of the square the mark alone is drawn in.
const WORDMARK_H: f32 = 34.0;
pub(crate) const MARK: f32 = 28.0;
/// The share of the accent tile's side that the "A" picture takes.
const TILE_MARK: f32 = 0.8;

/// The room `style` takes. `compact` is the narrow header, where every style is the "A" alone.
pub(crate) fn size(style: LogoStyle, compact: bool) -> Vec2 {
    if style.has_letters() && !compact { vec2(WORDMARK_H * crate::icons::SNIPE_HUB_LOGO_ASPECT, WORDMARK_H) } else { Vec2::splat(MARK) }
}

/// Paints `style` into `rect`, which is [`size`] for the same `style` and `compact`. Every style
/// draws the supplied Snipe art untinted; the accent styles share the wordmark or the mark art.
pub(crate) fn paint(ui: &Ui, style: LogoStyle, compact: bool, rect: Rect, t: &Tokens) {
    let letters = style.has_letters() && !compact;
    let white = white_on(t.top_bar);
    if letters {
        egui::Image::new(crate::icons::snipe_hub_logo(white)).paint_at(ui, rect);
        return;
    }
    let mut room = rect;
    if style == LogoStyle::Tile {
        ui.painter().rect_filled(rect, (rect.width() * 0.21).round(), BRAND_BLUE);
        room = Rect::from_center_size(rect.center(), rect.size() * TILE_MARK);
    }
    egui::Image::new(crate::icons::snipe_hub_mark()).paint_at(ui, room);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mono logo is white on a dark header and black on a light one, whatever the theme.
    #[test]
    fn the_mono_logo_stands_out_on_the_header() {
        for palette in crate::theme::Palette::ALL {
            assert!(white_on(crate::theme::Tokens::of(palette, true).top_bar), "{palette:?} dark");
            assert!(!white_on(crate::theme::Tokens::of(palette, false).top_bar), "{palette:?} light");
        }
    }

    #[test]
    fn the_narrow_header_draws_every_style_as_a_square_no_wider_than_the_wordmark() {
        let wordmark = size(LogoStyle::Wordmark, false);
        for style in LogoStyle::ALL {
            let narrow = size(style, true);
            assert!((narrow.x - narrow.y).abs() < f32::EPSILON && narrow.x < wordmark.x, "{style:?}");
            assert!(size(style, false).x <= wordmark.x, "{style:?}");
        }
    }
}
