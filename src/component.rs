use ratatui::layout::Rect;
use ratatui::Frame;

pub trait Component {
    fn render(&mut self, f: &mut Frame, rect: Rect);
}
