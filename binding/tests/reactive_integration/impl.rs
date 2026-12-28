use super::*;

impl GameScene for FreezeProbeGameScene {
    fn fixed_update(&mut self, _dt: f32, _input: &InputState) {
        let Self { ticks, .. } = self;
        ticks.set(ticks.get().saturating_add(1));
    }

    fn render(&mut self, _alpha: f32, ctx: &mut GameRenderContext<'_>) {
        let Self { renders, ticks } = self;
        renders.set(renders.get().saturating_add(1));
        let phase: f32 = ((ticks.get() % 60) as f32) * 2.0;
        ctx.clear(Color::hex(0x0F172A));
        ctx.fill_rounded_rect(
            Rect::new(10.0 + phase, 20.0, 24.0, 24.0),
            Color::hex(0x38BDF8),
            4.0,
        );
    }
}

impl Lifecycle for SubtreePageProbe {
    fn on_appear(&self) {
        let Self { label, log } = self;
        log.borrow_mut().push(format!("lc:{label}:appear"));
    }

    fn on_disappear(&self) {
        let Self { label, log } = self;
        log.borrow_mut().push(format!("lc:{label}:disappear"));
    }
}
