# Dev Log #03: Breathing Life

## What I worked on

The logic was solid, but the terminal was just a black void. Today I built the "Engine" layer.

- `TerminalManager`: Handles the "Raw Mode" and clear screen. I learned about RAII (Resource Acquisition Is Initialization) here—using `Drop` to make sure the terminal always returns to normal even if the game crashes.
- `Renderer`: The first version. It was simple: loop through the snake's points and print a Unicode character.
- `InputHandler`: Using `crossterm` to poll for key events without blocking the game.
- `Clock`: A simple timer to manage the game ticks.

## Lessons Learned

### 1. RAII vs. "Hope for the Best"

In JS, I'm used to `try/finally` for cleanup. In Rust, I used the `Drop` trait for `TerminalManager`. It's like having a built-in destructor that _guarantees_ the terminal returns to normal. It's much more robust than a `useEffect` cleanup function.

### 2. The Non-Blocking Loop

Using `poll` for input instead of `addEventListener` was a shift. I have to manually check for input every frame. It's more manual but gives me total control over the "tick rate," something you usually fight with in `requestAnimationFrame`.

### 3. The "Tall Character" Problem

I used `◈` and `■`, but they looked like thin rectangles. This is my first lesson in "Terminal Geometry." In a browser, a pixel is a pixel. In a terminal, a character's aspect ratio is at the mercy of the user's font.

## Reflections

It's working! I can play the game. It's clunky, and the aspect ratio is weird, but it's a real game. The sense of achievement when the snake first grew was way higher than any React component I've ever built.

---

_Next Step: Fixing the "tall snake" problem. It's time for a renderer overhaul._
