# Technical Specifications - Retro Snake Game

This document outlines the architecture, messaging patterns, and algorithms used in the terminal-based Snake game.

## Architecture: State-Driven GameManager

The system is orchestrated by a `GameManager` that maintains the high-level `GameState`. It decouples the core game mechanics (`World`) from the platform-specific systems (`Engine`).

### 1. Class Diagram (Orchestration)

```mermaid
classDiagram
    class GameManager {
        -Engine engine
        -World world
        -GameState state
        +run()
        -handle_input()
        -render()
    }

    class Engine {
        -Clock clock
        -Renderer renderer
        -InputHandler input
        -TerminalManager terminal
        +poll_command(timeout)
        +tick_ready()
        +render(snapshot, state)
    }

    class Renderer {
        -RendererFactory factory
        -SubRenderer[] components
        +draw(snapshot, state)
    }

    class SubRenderer {
        <<interface>>
        +render(context, snapshot, state)
    }

    class RenderContext {
        -Stdout stdout
        +queue_command(cmd)
        +flush()
    }

    GameManager "1" *-- "1" Engine : uses
    GameManager "1" *-- "1" World : owns
    Engine "1" *-- "1" Renderer : includes
    Renderer "1" *-- "n" SubRenderer : orchestrates
    SubRenderer ..> RenderContext : draws to
    World "1" *-- "1" Snake : manages
```

### 2. Sequence Diagram (Game Loop)

```mermaid
sequenceDiagram
    participant GM as GameManager
    participant E as Engine
    participant W as World

    loop Main Loop
        GM->>E: poll_command(timeout)
        E-->>GM: Option~Command~

        alt Command Received
            GM->>W: process(Command)
            GM->>GM: update_state()
        end

        alt Tick Ready
            GM->>W: handle(WorldCommand::Tick)
            W-->>GM: Vec~WorldEvent~
            GM->>GM: process_events(events)
        end

        alt Needs Render
            GM->>E: render(snapshot, state)
        end
    end
```

---

## Algorithms & Techniques

### Command Queuing (Performance)

To eliminate visual "scan lines" and ensure flicker-free updates:

- The `RenderContext` uses `queue!` instead of `execute!`.
- Commands for multiple cells are batched into a single write buffer.
- A final `flush()` is triggered once per frame to send all updates to the terminal as a single atomic operation.

### Flicker-Free Transitions

- Full-screen clearing (`Clear(All)`) is avoided during game state changes.
- Instead, the `Renderer` uses a **Force Overwrite** strategy. When `state` changes, the `WorldRenderer` is forced to redraw every cell in the grid, naturally overwriting any previous frame debris (like menu overlays) with the current game field.

### Square Cell Correction

Terminal characters typically have a ~2:1 height-to-width ratio.

- The `Renderer` operates on a logical grid but prints **two columns per cell**.
- Solid objects use two colored spaces or doubled Unicode characters (e.g., `══`) to ensure a perfectly square, continuous appearance.

### Stable Input & Timing

- **Event Filtering**: The `InputHandler` filters for `KeyEventKind::Press` to prevent "double-triggering" on key release, ensuring stable menu toggles.
- **Timed Input Polling**: Instead of busy-waiting, the `GameManager` calculates `time_until_next_tick` and passes it as a timeout to `crossterm::event::poll`.

---

## Component Breakdown

### 1. GameManager (The Brain)

- **Responsibility**: Owns the main loop and drives state transitions via the `GameState` enum (`Playing`, `Paused`, `GameOver`).
- **Input Filtering**: Translates directional keys to snake moves during play, or menu navigation during pause.

### 2. Engine (The System Provider)

- **Renderer**: Handles Unicode output and incremental buffer diffing.
- **Clock**: Manages the variable heartbeat of the game.
- **InputHandler**: Normalizes hardware keys into high-level `Command` variants.
- **TerminalManager**: Uses RAII (Drop trait) to ensure terminal state restoration.

### 3. World (The Logic)

- Encapsulates collision detection, food spawning (Rejection Sampling), and score tracking.
- Communicates via `WorldCommand` and `WorldEvent` enums.

---

## Communication Contracts

### GameState Data Structure

```rust
enum GameState {
    Playing,
    Paused { selected: usize },
    GameOver { selected: usize },
}
```

### Command Flow

- `Command::Move(Direction)`
- `Command::Confirm`
- `Command::PauseToggle`
- `Command::Resize(w, h)`
