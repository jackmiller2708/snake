# Business Specifications - Retro Snake Game

## Game Mechanics

- **Grid-based Movement**: The game takes place on a fixed-size rectangular grid. Coordinates are integer-based.
- **Snake Growth**: The snake grows by 1 segment whenever its head occupies the same coordinate as a food item.
- **Food Spawning**: A single food item spawns at a random coordinate not currently occupied by the snake.
- **Collision Rules**:
  - **Wall Collision**: The game ends if the snake's head moves outside the grid boundaries (which are clearly marked by a border).
  - **Self-Collision**: The game ends if the snake's head coordinate matches any coordinate in its existing body.
- **Scoring**: Each piece of food consumed adds 10 points to the score.
- **Speed Progression**: Initial speed starts at **150ms**. The interval decreases by **10ms for every 5 points** earned, down to a minimum of **50ms**.

## Controls & UI

- **Input Handling**:
  - `Arrows` / `WASD`: Set snake direction (Playing) or Navigate menus (Paused/GameOver).
  - `Enter` / `Space`: Confirm menu selection.
  - `Esc` / `P`: Toggle Pause.
  - `Q`: Quit the application at any time.
- **Visuals**:
  - **Snake Head**: `▣`
  - **Snake Body**: `■`
  - **Food**: `◈`
  - **Border**: `║`, `═`, `╔`, `╗`, `╚`, `╝`
  - **Rendering**: Employs a **"Square Cell" mode** using two terminal spaces per grid cell to preserve a retro 1:1 aspect ratio.
- **UI Components**:
  - **Scoreboard**: Displays "Score: [N]" at the top left.
  - **Menus**: Centered overlay boxes for "PAUSED" and "GAME OVER" with interactive options (Resume, Replay, Exit).
  - **Legend**: Context-sensitive control hints displayed at the bottom of the screen (e.g., "[Arrows/WASD]: Move | [P/Esc]: Pause").
