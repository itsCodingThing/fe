mod action;
mod app;
mod component;
mod components;
mod fuzzy;

use crate::app::App;

fn main() {
    let mut fe = App::new();
    if ratatui::run(|terminal| fe.run(terminal)).is_err() {
        println!("fe error!");
    };
}
