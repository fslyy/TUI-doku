use crate::app::App;
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Paragraph},
};

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let buf = frame.buffer_mut();

    let overlay = Rect {
        x: area.x + area.width.saturating_sub(76) / 2,
        y: area.y + area.height.saturating_sub(15) / 2,
        width: 76u16.min(area.width),
        height: 15u16.min(area.height),
    };

    for y in overlay.y..overlay.y + overlay.height {
        for x in overlay.x..overlay.x + overlay.width {
            buf[(x, y)]
                .set_char(' ')
                .set_bg(app.theme.bg_grid_highlight);
        }
    }

    let prompt = r#"
██████╗ ██╗███████╗███████╗██╗ ██████╗██╗   ██╗██╗  ████████╗██╗   ██╗
██╔══██╗██║██╔════╝██╔════╝██║██╔════╝██║   ██║██║  ╚══██╔══╝╚██╗ ██╔╝
██║  ██║██║█████╗  █████╗  ██║██║     ██║   ██║██║     ██║    ╚████╔╝ 
██║  ██║██║██╔══╝  ██╔══╝  ██║██║     ██║   ██║██║     ██║     ╚██╔╝  
██████╔╝██║██║     ██║     ██║╚██████╗╚██████╔╝███████╗██║      ██║   
╚═════╝ ╚═╝╚═╝     ╚═╝     ╚═╝ ╚═════╝ ╚═════╝ ╚══════╝╚═╝      ╚═╝   

[E] Easy
[M] Medium
[H] Hard
[Esc] Back
"#;

    let popup = Paragraph::new(prompt)
        .alignment(Alignment::Center)
        .style(
            Style::default()
                .fg(app.theme.number_fixed)
                .add_modifier(Modifier::BOLD),
        )
        .block(Block::default().borders(Borders::ALL));

    frame.render_widget(popup, overlay);
}
