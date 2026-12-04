use ratatui::{
    layout::{Position, Rect},
    style::Stylize,
    symbols::border,
    text::Line,
    widgets::{Block, Paragraph},
    Frame,
};

use crate::component::Component;

#[derive(Default)]
pub struct Input {
    value: String,
    cursor_position: u16,
}

impl Input {
    pub fn new() -> Self {
        Self::default()
    }

    fn insert_char(&mut self, to_insert: char) {
        let index = self.byte_index();
        self.value.insert(index, to_insert);
        self.move_cursor_right();
    }

    fn delete_char(&mut self) {
        let is_not_cursor_leftmost = self.cursor_position != 0;
        if is_not_cursor_leftmost {
            // Method "remove" is not used on the saved text for deleting the selected char.
            // Reason: Using remove on String works on bytes instead of the chars.
            // Using remove would require special care because of char boundaries.

            let current_index = self.cursor_position;
            let from_left_to_current_index = current_index - 1;

            // Getting all characters before the selected character.
            let before_char_to_delete =
                self.value.chars().take(from_left_to_current_index as usize);
            // Getting all characters after selected character.
            let after_char_to_delete = self.value.chars().skip(current_index as usize);

            // Put all characters together except the selected one.
            // By leaving the selected one out, it is forgotten and therefore deleted.
            self.value = before_char_to_delete.chain(after_char_to_delete).collect();
            self.move_cursor_left();
        }
    }

    fn reset_cursor(&mut self) {
        self.value.clear();
        self.cursor_position = 0;
    }

    fn clamp_cursor(&self, new_cursor_pos: usize) -> usize {
        new_cursor_pos.clamp(0, self.value.chars().count())
    }

    fn move_cursor_left(&mut self) {
        let cursor_moved_left = self.cursor_position.saturating_sub(1) as usize;
        self.cursor_position = self.clamp_cursor(cursor_moved_left) as u16;
    }

    fn move_cursor_right(&mut self) {
        let cursor_moved_right = self.cursor_position.saturating_add(1) as usize;
        self.cursor_position = self.clamp_cursor(cursor_moved_right) as u16;
    }

    fn byte_index(&self) -> usize {
        self.value
            .char_indices()
            .map(|(i, _)| i)
            .nth(self.cursor_position as usize)
            .unwrap_or(self.value.len())
    }
}

impl Component for Input {
    fn render(&mut self, frame: &mut Frame, rect: Rect) {
        // set cursor position inside box
        frame.set_cursor_position(Position::new(rect.x + 1 + self.cursor_position, rect.y + 1));

        // render input
        let input = Paragraph::new(self.value.to_owned()).block(
            Block::bordered()
                .title(Line::from(" Rename ".bold()).centered())
                .title_bottom(
                    Line::from(vec![
                        " submit ".into(),
                        "<enter>".blue().bold(),
                        " move left ".into(),
                        "<left>".blue().bold(),
                        " move right ".into(),
                        "<right>".blue().bold(),
                        " exit ".into(),
                        "<esc>".blue().bold(),
                    ])
                    .centered(),
                )
                .border_set(border::THICK),
        );
        frame.render_widget(input, rect);
    }
}
