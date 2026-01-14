# Dev Log #04: The Square Deal

## What I worked on

Today was all about the "feel" of the game. I realized that terminal characters are tall and skinny (usually a 2:1 height-to-width ratio), which made my snake look like a stretched-out noodle. Not exactly the "retro" vibe I was going for.

I decided to build a more robust renderer. Instead of just printing characters directly, I implemented a `RenderBuffer`.

## Lessons Learned

### 1. `std::mem::swap` is Magic

In TS, if I wanted to swap two buffers, I'd do `[a, b] = [b, a]` and let the GC handle it. In Rust, `std::mem::swap(&mut self.current, &mut self.last)` is zero-cost and bypasses all the "who owns the pointer" drama. It's incredibly satisfying to write code that you know is exactly as fast as C.

### 2. Terminal Physics

To get "square" cells, I had to render two spaces for every one coordinate. This doubled my width and broke my wall collision logic instantly. It's a reminder that the "View" layer can't just be ignored—it has to be part of the architectural plan.

### 3. Batching for Speed

In React, we worry about "rerenders." In a terminal, we worry about "serial writes." Moving the cursor is an expensive I/O operation. By batching my prints and only updating what _changed_ (the delta), I went from "flickering mess" to "smooth 60fps."

## Reflections

Rust makes me think about memory layout way more than TypeScript ever did. It's frustrating when the borrow checker screams at you, but once you fix it, you feel like you've actually _designed_ the memory, not just used it.

---

_Learning note: I need to look more into Enums with data. They seem like a super-powered version of what I'm used to in other languages._
