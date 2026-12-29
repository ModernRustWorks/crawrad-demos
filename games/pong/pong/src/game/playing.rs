use super::flow::*;
use super::state::State;
use crawrad_runtime_makepad::game::*;

const PADDLE_SPEED: f64 = 380.0;
const COMPUTER_SPEED: f64 = PADDLE_SPEED * 0.75;
const BALL_SPEED_X: f64 = 320.0;
const BALL_SPEED_Y: f64 = 220.0;
const WIN_SCORE: u32 = 5;

fn reset_ball(world: &mut World, state: &mut State, dir_x: f64) {
    world.playing.ball.x = 392.0;
    world.playing.ball.y = 292.0;
    state.ball_vx = BALL_SPEED_X * dir_x;
    state.ball_vy = BALL_SPEED_Y;
}

fn update_score_text(world: &mut World, state: &State) {
    if let Look::Text { text, .. } = &mut world.playing.score.look {
        *text = format!("{} - {}", state.left_score, state.right_score);
    }
}

fn computer_paddle(world: &mut World, state: &State, ctx: &Ctx) {
    // Follow the ball while it travels toward the right paddle; otherwise ease back to center.
    let target_y = if state.ball_vx > 0.0 {
        let (_, ball_cy) = world.playing.ball.center();
        ball_cy - world.playing.right.h * 0.5
    } else {
        (ctx.height - world.playing.right.h) * 0.5
    };
    let diff = target_y - world.playing.right.y;
    let step = COMPUTER_SPEED * ctx.dt;
    let max_y = ctx.height - world.playing.right.h;
    world.playing.right.y = (world.playing.right.y + diff.clamp(-step, step)).clamp(0.0, max_y);
}

pub fn playing_enter(world: &mut World, state: &mut State, _ctx: &Ctx) {
    state.left_score = 0;
    state.right_score = 0;
    world.playing.left.y = 250.0;
    world.playing.right.y = 250.0;
    reset_ball(world, state, 1.0);
    update_score_text(world, state);
}

pub fn playing_update(world: &mut World, state: &mut State, ctx: &Ctx) {
    // Keys read every frame: W/S or Up/Down move the left paddle.
    let move_left = if ctx.down(Key::W) || ctx.down(Key::Up) {
        -1.0
    } else if ctx.down(Key::S) || ctx.down(Key::Down) {
        1.0
    } else {
        0.0
    };

    // Clamp paddles to the field height so they never leave the screen.
    let max_y = ctx.height - world.playing.left.h;
    world.playing.left.y =
        (world.playing.left.y + move_left * PADDLE_SPEED * ctx.dt).clamp(0.0, max_y);
    computer_paddle(world, state, ctx);

    world.playing.ball.x += state.ball_vx * ctx.dt;
    world.playing.ball.y += state.ball_vy * ctx.dt;

    // Bounce on the top and bottom walls by flipping vertical velocity.
    if world.playing.ball.y <= 0.0 {
        world.playing.ball.y = 0.0;
        state.ball_vy = state.ball_vy.abs();
    } else if world.playing.ball.y + world.playing.ball.h >= ctx.height {
        world.playing.ball.y = ctx.height - world.playing.ball.h;
        state.ball_vy = -state.ball_vy.abs();
    }

    // Award a point when the ball leaves the left or right edge of the field.
    if world.playing.ball.x + world.playing.ball.w < 0.0 {
        state.right_score += 1;
        update_score_text(world, state);
        reset_ball(world, state, 1.0);
    } else if world.playing.ball.x > ctx.width {
        state.left_score += 1;
        update_score_text(world, state);
        reset_ball(world, state, -1.0);
    }
}

pub fn ball_hits_paddle(world: &mut World, state: &mut State, _ctx: &Ctx) {
    let (bx, _) = world.playing.ball.center();
    if bx < 400.0 && state.ball_vx < 0.0 {
        world.playing.ball.x = world.playing.left.x + world.playing.left.w;
        state.ball_vx = state.ball_vx.abs() * 1.05;
    } else if bx >= 400.0 && state.ball_vx > 0.0 {
        world.playing.ball.x = world.playing.right.x - world.playing.ball.w;
        state.ball_vx = -state.ball_vx.abs() * 1.05;
    }
}

pub fn someone_won(_world: &World, state: &State, _ctx: &Ctx) -> bool {
    state.left_score >= WIN_SCORE || state.right_score >= WIN_SCORE
}

// crawrad:handlers
