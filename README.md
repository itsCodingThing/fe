# fe

Terminal file explorer .

## About

fe is a Rust-based tool that provides enhanced terminal file explorer 

- **File Discovery (fd)** - Interactive TUI-based file explorer with preview

**Keybindings in fd:**

- `j` / `k` - Navigate up/down
- `Enter` - Toggle selection
- `a` - Create new file/directory
- `r` - Rename
- `d` - Delete
- `q` - Quit

## Build

```bash
# Build the project
cargo build

# Run in development
cargo run

# Build release version
cargo build --release

# Install using cargo (requires Rust installed)
cargo install --git https://github.com/yourusername/fe.git
```
