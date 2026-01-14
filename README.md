# Retro Snake Game (Rust)

A high-performance, responsive terminal-based Snake game built in Rust. This project was developed as a deep dive into Rust for a developer moving from a TypeScript background.

![Snake Gameplay](https://via.placeholder.com/800x400.png?text=Retro+Snake+Gameplay+Placeholder)

## Features

- **Flicker-Free Rendering**: Optimized terminal output using command queuing (`queue!`) and a batch-flushing system to eliminate visual stutter and scan lines.
- **Abstract Factory Architecture**: Modular rendering system with specialized sub-renderers for World, UI, Borders, and Dashboard elements.
- **Square Cell Mode**: Refined Unicode doubling and background coloring for a consistent, high-fidelity retro look.
- **State-Driven UI**: Managed by a central `GameManager` for seamless transitions between Playing, Paused, and Game Over states.
- **Interactive Menus**: Centered overlays and dynamic UI legends that provide real-time control hints.
- **Zero-Warning Build**: Meticulously cleaned codebase ensuring optimal performance and stability.

## Technology Stack

- **Language**: Rust
- **Terminal I/O**: `crossterm` for cross-platform terminal manipulation.
- **Randomness**: `rand` for food spawning.
- **Architecture**: Message-passing system (Command/Event pattern).

## Controls

- **Move**: Arrow Keys or `W`, `A`, `S`, `D`
- **Pause**: `P` or `Esc`
- **Confirm/Start**: `Enter` or `Space`
- **Quit**: `Q` (at any time)

## Architecture

The project follows a decoupling strategy focused on separate concerns:

- **Logic Layer**: `World`, `Snake`, and `Food`. Pure game mechanics using a Command/Event pattern.
- **Engine Layer**: `Renderer`, `InputHandler`, `Clock`, and `TerminalManager`. Systems-level orchestration.
- **Manager Layer**: `GameManager`. The "brain" that coordinates state transitions and main loop.

## Dev Logs

Follow the development journey in the `docs/dev-logs/` directory! They document the learning process, technical challenges, and comparisons to TypeScript/JavaScript development.

## Building and Running

Ensure you have Rust and Cargo installed.

```powershell
# Build and run in debug mode
cargo run

# Build optimized release version
cargo build --release
.\target\release\snake.exe
```

## Testing

The core game logic is covered by unit tests.

```powershell
cargo test
```

---

_Built with ❤️ and a lot of help from the borrow checker._
