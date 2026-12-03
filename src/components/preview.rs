use anyhow::Result;
use crossterm::event::KeyEvent;
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Style, Stylize},
    symbols::border,
    text::{Line, Span},
    widgets::{Block, Paragraph},
    Frame,
};

use crate::{
    component::{Component, ComponentEvent},
    fuzzy::Fuzz,
};

pub struct Preview {
    fuzz: Option<Fuzz>,
}

impl Preview {
    pub fn new() -> Self {
        Preview { fuzz: None }
    }

    pub fn select_fuzz(&mut self, fuzz: Fuzz) {
        self.fuzz = Some(fuzz);
    }
}

impl Component for Preview {
    fn render(&mut self, frame: &mut Frame, rect: Rect) {
        let Some(item) = self.fuzz.as_ref() else {
            frame.render_widget(
                Block::bordered()
                    .title(Line::from(" Details ".bold()).centered())
                    .border_set(border::THICK),
                rect,
            );
            return;
        };

        let [info_area, preview_area] =
            Layout::vertical([Constraint::Length(7), Constraint::Min(0)]).areas(rect);

        let details = vec![
            Line::from(vec![
                Span::raw("name: "),
                Span::styled(item.name().to_owned(), Style::new().green().italic()),
            ]),
            Line::from(vec![
                Span::raw("path: "),
                Span::styled(
                    item.path().to_string_lossy().to_string(),
                    Style::new().green().italic(),
                ),
            ]),
            Line::from(vec![
                Span::raw("direct_parent: "),
                Span::styled(
                    format!("{:?}", item.direct_parent()),
                    Style::new().green().italic(),
                ),
            ]),
            Line::from(vec![
                Span::raw("parents: "),
                Span::styled(
                    format!("{:?}", item.parents()),
                    Style::new().green().italic(),
                ),
            ]),
            Line::from(vec![
                Span::raw("size: "),
                Span::styled(item.hsize().to_string(), Style::new().green().italic()),
            ]),
        ];

        let preview = vec![Line::from(vec![
            Span::raw("name: "),
            Span::styled(item.name().to_owned(), Style::new().green().italic()),
        ])];

        let file_info = Paragraph::new(details).block(
            Block::bordered()
                .title(Line::from(" Details ".bold()).centered())
                .border_set(border::THICK),
        );
        let file_preview = Paragraph::new(preview).block(
            Block::bordered()
                .title(Line::from(" Preview ".bold()).centered())
                .border_set(border::THICK),
        );

        frame.render_widget(file_info, info_area);
        frame.render_widget(file_preview, preview_area);
    }

    fn handle_events(&mut self, event: KeyEvent) -> Result<ComponentEvent> {
        let _ = event;
        Ok(ComponentEvent::Handled)
    }
}
