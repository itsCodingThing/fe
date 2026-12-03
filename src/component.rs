use anyhow::Result;
use crossterm::event::KeyEvent;
use ratatui::layout::Rect;
use ratatui::Frame;

pub enum ComponentEvent {
    Handled,
    Ignored,
}

pub trait Component {
    fn render(&mut self, f: &mut Frame, rect: Rect);
    fn handle_events(&mut self, event: KeyEvent) -> Result<ComponentEvent> {
        let _ = event;
        Ok(ComponentEvent::Ignored)
    }
}
