//! Timing of the gear animation. Every animation in gear.svg shares one cycle
//! of `total_ms`, so they never drift apart.

pub const STEP_MS: f64 = 80.0;
pub const MAX_MOVE_MS: f64 = 36_000.0;
/// Pause with everything ground, after the gear leaves.
pub const PAUSE_MS: f64 = 2_000.0;
/// Pause + regrowth wave + fade = time after the gear leaves.
pub const TAIL_MS: f64 = 3_000.0;
/// The flash ramps in over this long, right before the gear arrives.
pub const RAMP_MS: f64 = 40.0;
/// How long the flash lasts before the cell goes empty.
pub const FLASH_MS: f64 = 120.0;
/// Left-to-right spread of the regrowth wave.
pub const WAVE_MS: f64 = 700.0;
/// How long each cell takes to regrow.
pub const FADE_MS: f64 = 300.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Timeline {
    pub step_ms: f64,
    pub move_ms: f64,
    pub total_ms: f64,
}

impl Timeline {
    /// `moves` = number of unit steps (`route.steps.len() - 1`).
    pub fn new(moves: usize) -> Timeline {
        let natural = moves as f64 * STEP_MS;
        let step_ms = if natural > MAX_MOVE_MS { MAX_MOVE_MS / moves as f64 } else { STEP_MS };
        let move_ms = moves as f64 * step_ms;
        Timeline { step_ms, move_ms, total_ms: move_ms + TAIL_MS }
    }

    /// Time when the gear reaches step `k`.
    pub fn at_step(&self, k: usize) -> f64 {
        k as f64 * self.step_ms
    }

    /// When the cell in column `col` (of `cols`) starts to regrow.
    pub fn regrow_ms(&self, col: usize, cols: usize) -> f64 {
        let spread = if cols > 1 { col as f64 / (cols - 1) as f64 } else { 0.0 };
        self.move_ms + PAUSE_MS + spread * WAVE_MS
    }

    /// Keyframe offsets (percent of the cycle) for a cell ground at step `k`:
    /// [hold level, flash, empty, start regrow, back to level].
    pub fn cell_keyframes(&self, k: usize, col: usize, cols: usize) -> [f64; 5] {
        let t = self.at_step(k);
        let regrow = self.regrow_ms(col, cols);
        [t - RAMP_MS, t, t + FLASH_MS, regrow, regrow + FADE_MS].map(|ms| self.pct(ms))
    }

    pub fn pct(&self, ms: f64) -> f64 {
        ms / self.total_ms * 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_routes_use_80ms_steps() {
        let t = Timeline::new(100);
        assert_eq!(t.step_ms, 80.0);
        assert_eq!(t.move_ms, 8_000.0);
        assert_eq!(t.total_ms, 11_000.0);
    }

    #[test]
    fn long_routes_are_capped_at_36s() {
        let t = Timeline::new(900);
        assert_eq!(t.step_ms, 40.0);
        assert_eq!(t.move_ms, 36_000.0);
        assert_eq!(t.total_ms, 39_000.0);
    }

    #[test]
    fn cell_keyframes_strictly_increase_and_stay_in_the_cycle() {
        let t = Timeline::new(400);
        for (k, col) in [(4, 0), (200, 26), (400, 52)] {
            let f = t.cell_keyframes(k, col, 53);
            assert!(f[0] > 0.0, "{f:?}");
            assert!(f.windows(2).all(|w| w[0] < w[1]), "{f:?}");
            assert!(f[4] <= 100.0 + 1e-9, "{f:?}");
        }
    }

    #[test]
    fn regrowth_wave_goes_left_to_right() {
        let t = Timeline::new(100);
        assert_eq!(t.regrow_ms(0, 53), 10_000.0);
        assert_eq!(t.regrow_ms(52, 53), 10_700.0);
    }
}
