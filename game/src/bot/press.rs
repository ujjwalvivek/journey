//? Her buttons, held and let go.
use crate::input::JourneyAction as A;
use engine::Context;

#[derive(Default)]
pub struct Keys {
    down: Vec<A>,
    taps: Vec<(A, u64)>,
}

impl Keys {
    pub fn let_go(&mut self, ctx: &mut Context<A>, t: u64) {
        let due: Vec<A> = self.taps.iter().filter(|x| x.1 <= t).map(|x| x.0).collect();
        self.taps.retain(|x| x.1 > t);
        for a in due {
            self.set(ctx, a, false);
        }
    }

    pub fn set(&mut self, ctx: &mut Context<A>, a: A, on: bool) {
        if self.down.contains(&a) == on {
            return;
        }
        if on {
            self.down.push(a);
        } else {
            self.down.retain(|b| *b != a);
        }
        ctx.input.set_virtual_action(a, on);
    }

    pub fn press(&mut self, ctx: &mut Context<A>, t: u64, a: A, long: u64) {
        if !self.down.contains(&a) {
            self.set(ctx, a, true);
            self.taps.push((a, t + long));
        }
    }
}
