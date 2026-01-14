# Dev Log 07: Stable Rendering & Performance

## The Wall (Flicker and Scan Lines)

After implementing the state-driven UI, I hit a major visual wall. As I added more UI elements and specialized renderers, the terminal started to "flicker" aggressively. Whenever I toggled the pause menu, the whole screen would flash white (from `Clear(All)`), and when the snake moved, you could see faint "scan lines" as individual characters were written across the screen one-by-one.

## The Solution: Command Queuing

The fix was to move from "immediate mode" rendering to "batched queuing." Instead of telling the terminal "move here, paint red, print X" for every single cell immediately, I refactored the `RenderContext` to use `queue!`.

Now, every sub-renderer (World, Borders, Dashboard, Menus) simply piles their commands into a shared buffer. Only at the very end of the frame do we perform a single `flush()`. This makes the frame updates appear atomic and instant.

## Abstract Factory Refactor

To keep the rendering logic manageable, I adopted an **Abstract Factory** pattern.

- `Renderer` is the orchestrator.
- `RenderContext` is the low-level paint brush.
- Specialized `SubRenderer` components handle distinct parts of the screen.

This allowed me to fix the "dotted wall" issue by doubling border characters (`══` instead of `═ `) in the `BorderRenderer` without complicating the snake's movement logic.

## The "Square Cell" Identity

We finally committed to solid blocks (`■`) for everything—head, body, and food. Mixed Unicode glyphs were too sensitive to terminal font variations, causing "half-and-half" corruption. Solid blocks with distinct colors (Light Green head, Red food) give that perfect retro feel while being technically robust across all environments.

## Final Polish

I also fixed a pesky bug where the snake's speed would persist even after a game over. Now, replaying explicitly resets the heartbeat of the `Engine`.

The game feels smooth, looks solid, and the architecture is finally something I'm proud of.
