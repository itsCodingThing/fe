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
    components::{file_list::FileList, preview::Preview},
};

pub struct Container {
    file_list: FileList,
    preview: Preview,
}

impl Container {
    pub fn new() -> Self {
        Container {
            file_list: FileList::new(),
            preview: Preview::new(),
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
        let horizontal = Layout::horizontal([Constraint::Fill(1); 2]);

        let [title_area, main_area, bottom_area] = vertical.areas(rect);
        let [file_list_area, preview_area] = horizontal.areas(main_area);

        // render header
        frame.render_widget(Line::from(headers).centered(), title_area);

        // select fuzz for preview
        if let Some(fuzz) = self.file_list.selected_fuzz() {
            self.preview.select_fuzz(fuzz.to_owned());
        }

        // render other layouts
        self.preview.render(frame, preview_area);
        self.file_list.render(frame, file_list_area);
    }

    fn handle_events(&mut self, event: KeyEvent) -> Result<ComponentEvent> {
        self.file_list.handle_events(event)
    }
}
