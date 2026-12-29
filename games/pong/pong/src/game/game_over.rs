use super::flow::*;
use super::state::State;
use crawrad_runtime_makepad::game::*;

pub fn game_over_enter(world: &mut World, state: &mut State, ctx: &Ctx) {
    let banner = &mut world.game_over.banner;
    if let Look::Text { text, .. } = &mut banner.look {
        let l = state.left_score;
        let r = state.right_score;
        *text = if l >= r {
            format!("You win {l}-{r}")
        } else {
            format!("The computer wins {r}-{l}")
        };
        // In the middle: a letter of this size is about 26.5 wide.
        banner.x = (ctx.width - text.len() as f64 * 26.5) / 2.0;
    }
}

// crawrad:handlers
