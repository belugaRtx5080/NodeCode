use ratatui::layout::{Margin, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;

pub const BG: Color = Color::Rgb(0x11, 0x12, 0x15);
pub const BG_BAR: Color = Color::Rgb(0x16, 0x18, 0x1D);
pub const BG_PANEL: Color = Color::Rgb(0x16, 0x18, 0x1D);
pub const BG_VIEW: Color = Color::Rgb(0x0C, 0x0D, 0x10);
pub const BORDER: Color = Color::Rgb(0x1E, 0x20, 0x28);
pub const ACCENT: Color = Color::Rgb(0x3B, 0x42, 0x68);
pub const TEXT: Color = Color::Rgb(0xE6, 0xE8, 0xF0);
pub const MUTED: Color = Color::Rgb(0x8A, 0x8F, 0xA8);
pub const DIM: Color = Color::Rgb(0x58, 0x5D, 0x6C);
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
