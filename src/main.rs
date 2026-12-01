mod app;
mod fuzzy;

use crate::app::App;

fn main() {
    if App::init().is_err() {
        println!("ratatui error");
    }
}
