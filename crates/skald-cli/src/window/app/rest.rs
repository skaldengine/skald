use super::{App, State};
use anyhow::Result;
use std::time::Duration;

impl App {
    pub fn rest(&mut self) -> Result<()> {
        let (apart, on) = (self.apart(), self.desk.settings.get("display.low_latency").on());
        let (Some(gpu), Some(swap), Some(State::Running(s))) = (&self.gpu, &self.swap, &mut self.state) else {
            return Ok(());
        };
        if apart {
            let card = gpu.safe_card_ms();
            let wait = if on && !gpu.is_low_latency_paused() { s.slack(card) } else { Duration::ZERO };
            gpu.doze(wait);
            if s.e.aside.began_too_late(!wait.is_zero()) {
                gpu.began_too_late();
            }
            return Ok(());
        }
        swap.catch_up();
        if !on {
            gpu.stay_awake();
            return Ok(());
        }
        if gpu.rest(Duration::from_secs_f32(self.work.min(0.1)))? && !self.stale {
            swap.early()?;
        }
        Ok(())
    }
}
