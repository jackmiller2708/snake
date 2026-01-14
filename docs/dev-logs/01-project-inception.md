# Dev Log #01: Project Inception 

## The Vision

I wanted to build something classic. Something that every developer eventually builds: **Snake**. But I wanted to do it in Rust to try out new things while learning the language.

## What I worked on

Instead of jumping straight into `cargo run`, I followed training from college and wrote down the specifications first.

- Created `BUSINESS_SPECS.md`: Defined the grid, the growth mechanic, and the speed progression.
- Created `TECH_SPECS.md`: Mapped out the architecture. I decided to go with a "Message Passing" style interface to keep things decoupled.

## Lessons Learned

### 1. Specs are Documentation, but also a Map

Writing the UML-style diagrams in markdown was surprisingly helpful. It made me realize I needed a `World` struct to act as the orchestrator. In the TS world, I'd probably have just reached for a `useEffect` or a root component, but here, the separation of concerns feels much more rigid (in a good way).

### 2. The Module Mystery (mod.rs vs index.ts)

Setting up folders in Rust isn't as "magical" as TS index files. You have to explicitly declare `mod` in the parent. It feels a bit like manually wiring up exports, but it makes the project structure incredibly clear. No more hunting through barrel files to find where a type is defined.

## Reflections

Coming from TypeScript, I'm used to `interface` and `type` being purely "conceptual" at runtime. In Rust, these structs are real, they have memory layouts, and they have rules. My goal is a "Zero Warning" build—let's see if the borrow checker is as scary as the TS playground's red squiggly lines.

---

_Next Step: Writing the actual logic for the snake. How hard can a moving list of points be?_
