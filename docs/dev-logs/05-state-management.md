# Dev Log #05: The "Bigger Context"

## What I worked on

the final boss: **State Management**.
My initial design had the `Engine` doing everything—running the loop, holding the world, handles input. It was messy. Following some great advice, I refactored the whole thing into a `GameManager`.

- Created `GameState`: An enum that handles being in-game, paused, or dead.
- Built a UI overlay system: The renderer can now draw centered menus and a legend at the bottom.
- Standardized the loop: The `Engine` is now just a toolbox (Renderer, Clock, Input), and the `GameManager` is the brain.

## Lessons Learned

### 1. Enums with Data (Tagged Unions on Steroids)

In TypeScript, I use `type State = { status: 'playing' } | { status: 'paused', selected: number }`. It works, but Rust's versions feel... more real.

```rust
enum GameState {
    Playing,
    Paused { selected: usize },
    GameOver { selected: usize },
}
```

The fact that I can `match` on this and the compiler _forces_ me to handle all cases is a massive productivity boost. It's like having a senior dev sitting next to you, reminding you that you forgot to handle the "Dead" state.

### 2. No More `any`

Coming from TS, the temptation to "just make it work" is strong. But in Rust, there's no `any`. You have to be explicit. It was painful for the first few hours, but now I trust my codebase more than I've ever trusted a large TS project.

### 3. The "State Machine" Feel

By moving the loop into a `GameManager`, I've created a proper state machine. The `Engine` is just I/O, and the `World` is just logic. It's clean, testable, and incredibly efficient.

## Reflections

I set out to build Snake, but I ended up building an engine. Rust forces you to think deep. It's more than just a language; it's a way of looking at data and ownership that I'm definitely going to bring back to my TypeScript work.

Snake is done. What's next? Maybe a multiplayer version? Or a Raycaster? The terminal is my oyster.

---

_Final Note: I'm really starting to like this language.🦀_
