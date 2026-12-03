use anyhow::Result;
use crossterm::event::KeyEvent;
use ratatui::{layout::Rect, style::Stylize, text::Line, Frame};

use crate::component::{Component, ComponentEvent};

pub struct Container {}

impl Container {
    pub fn new() -> Self {
        Container {}
    }
}

impl Component for Container {
    fn render(&mut self, frame: &mut Frame, rect: Rect) {
        let headers = vec![" File Explorer <fe> ".bold()];
        frame.render_widget(Line::from(headers).centered(), rect);
    }

    fn handle_events(&mut self, event: KeyEvent) -> Result<ComponentEvent> {
        Ok(ComponentEvent::Handled)
    }
}
