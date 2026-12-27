use super::*;

impl GuestApp for StorageAbiProbeGuest {
    fn init(_init: GuestHostInit) -> Self {
        Self { results_seen: 0 }
    }

    fn handle_event(&mut self, event: GuestHostEvent) {
        if matches!(event, GuestHostEvent::StorageResult { .. }) {
            let Self { results_seen } = self;
            *results_seen = results_seen.saturating_add(1);
        }
    }

    fn tick(&mut self, _dt_secs: f32, _now_ms: f64) -> GuestTickOutcome {
        GuestTickOutcome::default()
    }

    fn render(
        &mut self,
        _width: f32,
        _height: f32,
        _scale_factor: f32,
        out: &mut DisplayList,
    ) -> bool {
        out.reset(Size::default(), 1.0);
        false
    }

    fn snapshot_state(&self) -> GuestSwapEnvelope {
        GuestSwapEnvelope::default()
    }

    fn restore_state(&mut self, _envelope: GuestSwapEnvelope) -> Result<(), GuestAbiError> {
        Ok(())
    }
}
