mod fd;
mod fuzzy;

fn main() {
    if fd::init().is_err() {
        println!("ratatui error");
    }
}
