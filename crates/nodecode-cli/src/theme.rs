use ratatui::layout::{Margin, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;

pub const BG: Color = Color::Rgb(0x12, 0x13, 0x17);
pub const BG_BAR: Color = Color::Rgb(0x14, 0x15, 0x19);
pub const BG_PANEL: Color = Color::Rgb(0x14, 0x15, 0x19);
pub const BG_VIEW: Color = Color::Rgb(0x11, 0x12, 0x15);
pub const BORDER: Color = Color::Rgb(0x26, 0x29, 0x33);
pub const ACCENT: Color = Color::Rgb(0x3B, 0x42, 0x68);
pub const TEXT: Color = Color::Rgb(0xD6, 0xDA, 0xE6);
pub const MUTED: Color = Color::Rgb(0x9A, 0xA0, 0xB2);
pub const DIM: Color = Color::Rgb(0x66, 0x6C, 0x7C);
pub const BAR: Color = Color::Rgb(0x5C, 0x64, 0x80);

pub fn panel_inner(area: Rect) -> Rect {
    area.inner(Margin {
        horizontal: 1,
        vertical: 0,
    })
}

pub fn title_span(text: &str, active: bool) -> Span<'static> {
    let style = if active {
        Style::default()
            .fg(TEXT)
            .bg(ACCENT)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(MUTED).add_modifier(Modifier::BOLD)
    };
    Span::styled(format!(" {} ", text), style)
}
