# Meteor Dodge: a Rust game development course

## Starting point

The game uses Macroquad. At the start of this course, `src/main.rs` opens a window, moves a blue circle with the arrow keys, and makes it sprint while Space is held. Movement uses frame time so its speed does not depend on the frame rate. The `assets/` folder has ship and meteor sprites, a background, and two sounds, but the game does not load them yet. There are no meteors, collisions, or score yet.

Run the game from this folder with `cargo run`. Use `cargo check` for a quick compile check.

## The course

You write the game code. I explain each idea, give you a small task, and review your attempt. Each completed lesson should leave the game runnable.

| Lesson | Game development idea | Rust idea | Done when |
| --- | --- | --- | --- |
| 1. Give the player a home **(current)** | Keep player input, movement, and drawing together | Modules, `struct`, `impl`, private fields, `&mut self` | The same blue circle moves and sprints, with player code in `src/player.rs` |
| 2. Stay on screen | Clamp the player's center using the window size and circle radius | Functions, constants, `f32` arithmetic | The whole player remains visible at every edge |
| 3. Draw one meteor | Represent and move one falling obstacle | A second module and another struct | A meteor falls from the top and leaves the screen |
| 4. Make a shower | Spawn meteors over time and remove those that leave | `Vec`, loops, borrowing, and retaining items | Multiple meteors fall without the collection growing forever |
| 5. Detect a hit | Compare distances between circles | Methods returning `bool`, references | A collision reliably ends the run |
| 6. Finish the game loop | Show survival time and restart after a hit | An enum for game state and resetting values | The player can lose, see a score, and play again |
| 7. Use the art and sounds | Load the existing sprites, background, and sound cues | Asset loading and handling results | The game uses its supplied assets |
| 8. Tune and polish | Adjust difficulty and show controls on screen | Small functions and readable constants | The game is understandable without reading its source |

## Lesson 1: give the player a home

Your task is to move the existing player behavior into a new `src/player.rs` file. Keep the arrow-key movement and Space sprint working exactly as they do now.

1. Create a `Player` struct that stores the circle's position.
2. Give it a constructor, a method that updates movement, and a method that draws the circle. Move the existing input and movement code into those methods.
3. In `main.rs`, declare the `player` module, create one player, and call its update and draw methods once per frame.
4. Run `cargo check`, then `cargo run` and try walking, sprinting, and diagonal movement.

Rust clues: `mod player;` loads `player.rs`. `pub` makes a type or method accessible from `main.rs`. An update method needs `&mut self` because it changes the position; a draw method only needs `&self`.

When you have an attempt, show me your code or compiler error. I will give hints and review it before we move to lesson 2.

Next, lesson 2 will keep the player inside the visible window. We will use the circle's radius so it does not disappear halfway past an edge.
