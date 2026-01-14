# Dev Log #02: The Laws of the Snake

## What I worked on

Today I tackled the core game logic: the `Snake` and the `Food`.

- Implemented `snake.rs`: A `VecDeque`-like behavior using a `Vec` for the body segments.
- Implemented `food.rs`: Basic random spawning logic.
- Implemented the `World` in `mod.rs`: This is where the magic happens. It handles the "Tick" and checks if the snake head collided with a wall or itself.

## Lessons Learned

### 1. Copy vs Reference (The Point Struggle)

In TS, I'd pass a `Point` object around and maybe use `{...point}` to clone it. In Rust, I learned about `#[derive(Copy, Clone)]`. It's like telling the compiler "this data is so small, just duplicate the value instead of worrying about pointers." It's a huge departure from the "everything is a reference" world of JS objects.

### 2. The Command/Event Pattern

I'm using a pattern where I send a `SnakeCommand` and get back a `SnakeEvent`. It feels like Redux but without the boilerplate. In TS, I'd probably use a union type for actions; here, the `enum` is doing all the heavy lifting, and it's much more type-safe.

### 3. Logic != Rendering

Keeping the logic pure (returning a `GameSnapshot`) reminds me of functional programming in TS. The `World` doesn't care how the snake is drawn; it just says "here are the coordinates." This separation of concerns is keeping my brain from melting under the borrow checker's gaze.

## Reflections

Unit tests in Rust are a breath of fresh air. No `jest` config, no `ts-node` headaches. Just `cargo test`. My snake is moving (in logic space), growing, and dying correctly. Now, I need to actually see it on the screen.

---

_Next Step: The Engine. Time to mess with terminal escape codes._
