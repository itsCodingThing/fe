use std::{env, str::FromStr};

use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent};
use devicons::FileIcon;
use ratatui::{
    layout::Rect,
    style::{palette::tailwind::SLATE, Color, Modifier, Style, Stylize},
    symbols::border,
    text::{Line, Span, Text},
    widgets::{Block, HighlightSpacing, List, ListItem, ListState},
    Frame,
};

use crate::{
    component::{Component, ComponentEvent},
    fuzzy::{Fuzz, Fuzzy},
};

const SELECTED_STYLE: Style = Style::new().bg(SLATE.c800).add_modifier(Modifier::BOLD);

pub struct FileList {
    fuzzy: Fuzzy,
    list_state: ListState,
}

impl FileList {
    pub fn new() -> Self {
        let current_dir = env::current_dir().unwrap();

        FileList {
            fuzzy: Fuzzy::new(current_dir),
            list_state: ListState::default(),
        }
    }

    pub fn selected_fuzz(&mut self) -> Option<&Fuzz> {
        let index = self.list_state.selected()?;
        self.fuzzy.get_fuzzy(index)
    }
}

impl Component for FileList {
    fn render(&mut self, frame: &mut Frame, rect: Rect) {
        let items: Vec<ListItem> = self
            .fuzzy
            .fuzzies()
            .iter()
            .map(|f| {
                let icon = FileIcon::from(f.path());
                let spacer = f.spacer();

                ListItem::from(
                    Text::from(Line::from(vec![
                        // spacer to show
                        Span::from(spacer),
                        // icon with color
                        Span::from(icon.to_string())
                            .style(Style::new().fg(Color::from_str(icon.color).unwrap())),
                        Span::from(" "),
                        // filename
                        Span::from(f.name()),
                    ]))
                    .bold(),
                )
            })
            .collect();

        let list = List::new(items)
            .block(
                Block::bordered()
                    .title(Line::from(" All File/Dir ".bold()).centered())
                    .border_set(border::THICK),
            )
            .highlight_symbol(">> ".bold())
            .highlight_spacing(HighlightSpacing::Always)
            .highlight_style(SELECTED_STYLE);

        frame.render_stateful_widget(list, rect, &mut self.list_state);
    }

    fn handle_events(&mut self, event: KeyEvent) -> Result<ComponentEvent> {
        match event.code {
            KeyCode::Char('j') => {
                match self.list_state.selected() {
                    Some(index) => {
                        if index == self.fuzzy.fuzzies().len() - 1 {
                            self.list_state.select_first();
                        } else {
                            self.list_state.select_next();
                        }
                    }
                    None => self.list_state.select_next(),
                }

                Ok(ComponentEvent::Handled)
            }

            KeyCode::Char('k') => {
                match self.list_state.selected() {
                    Some(index) => {
                        if index == 0 {
                            self.list_state.select_last();
                        } else {
                            self.list_state.select_previous();
                        }
                    }
                    None => self.list_state.select_previous(),
                }

                Ok(ComponentEvent::Handled)
            }

            _ => Ok(ComponentEvent::Ignored),
        }
    }
}
