# Pong

A small game to start reading: you against the computer, and five points win. It was
made in CrawRAD with **File › New Project… › Games › Pong**, and it is what that
template writes.

![A match of Pong](pong.png)

## Run it

Open this folder with **File › Open Project…** and press **Run**, or:

```sh
cargo run --release --manifest-path games/pong/Cargo.toml
```

## Play

| Key | What it does |
|---|---|
| Space | Starts the match |
| W and S, or the up and down arrows | Move your paddle |
| Enter | Leaves the result, which also goes away by itself after three seconds |

## Where things are

| File | What is there |
|---|---|
| `pong.crawflow` | The flow: Title, Playing and Game Over, and what leads from one to another. Double-click it to see the scenes on the canvas |
| `src/game/playing.rs` | The handlers of the match. The speeds and the points to win are the constants at the top |
| `src/game/game_over.rs` | Says who won |
| `src/game/state.rs` | What the game remembers from one frame to the next |
| `src/game/flow.rs`, `mod.rs`, `src/main.rs` | Written by CrawRAD from the flow |

## Change it

- Make the ball faster: `BALL_SPEED_X`, in `playing.rs`.
- Play with a friend: make the template again and choose **Two players**.
- Move a paddle, or change a colour: select it in the flow and use the Object Inspector.

The guide [Make a game](https://github.com/ModernRustWorks/crawrad/blob/main/docs/src/how-to/games.md)
explains how a flow and its handlers work.
