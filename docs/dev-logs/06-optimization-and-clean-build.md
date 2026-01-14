# Dev Log #06: The Polishing Phase

## What I worked on

The game was functional, but it was "busy-looping" even when paused. As a web dev, I hate seeing a process eat CPU for no reason. I spent this final session optimizing the loop.

- **Poll with Timeout**: Swapped `poll(Duration::from_millis(0))` for a calculated timeout based on when the next tick is due.
- **Dirty Rendering**: The renderer now only runs if something actually _happened_.
- **The Warning Purge**: Deleted all dead code, unused variants, and the legacy "Classic" rendering mode.

## Lessons Learned

### 1. CPU Efficiency is satisfying

In a browser, we don't always think about the cost of a `setTimeout`. But in Rust, when you see your process drop from 10% CPU to <1% while paused, it feels like a victory. It's the difference between "just works" and "engineered."

### 2. The Beauty of a Clean Build

Rust's compiler warnings are actually helpful. Clearing them out wasn't just about aesthetics; it helped me find variables I'd forgotten about and logic paths that were truly redundant. The result is a much leaner binary.

### 3. Final Reflections on the Journey

I came into this thinking Rust was just "C++ but safer." I'm leaving with a different view. It's a language that encourages you to build systems, not just code. The way it handles state (Enums), errors (`Result`), and boundaries (Modules) has fundamentally changed how I think about my TypeScript code.

## The Milestone

- **Binary Size**: Tiny.
- **CPU Usage**: Minimal.
- **Warnings**: ZERO.
- **Fun**: Maximum.

---

_The project is finished. I'm officially a 🦀 (at least a junior one)._
