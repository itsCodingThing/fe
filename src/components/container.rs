use anyhow::Result;
use crossterm::event::KeyEvent;
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    text::Line,
    Frame,
};

use crate::{
    component::{Component, ComponentEvent},
    components::file_list::FileList,
};

pub struct Container {
    file_list: FileList,
}

impl Container {
    pub fn new() -> Self {
        Container {
            file_list: FileList::new(),
        }
    }
}

impl Component for Container {
    fn render(&mut self, frame: &mut Frame, rect: Rect) {
        let headers = vec![" File Explorer <fe> ".bold()];
        // setup layouts for app
        let vertical = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(3),
        ]);

        let [title_area, main_area, bottom_area] = vertical.areas(rect);

        frame.render_widget(Line::from(headers).centered(), title_area);
        self.file_list.render(frame, main_area);
    }

    fn handle_events(&mut self, event: KeyEvent) -> Result<ComponentEvent> {
        self.file_list.handle_events(event)
    }
}
