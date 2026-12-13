use std::time::{Duration, Instant};

use crate::settings::{PerfMode, Settings};

pub struct PerfState {
    pub cores: usize,
    pub fps: f32,
    pub frame_ms: f32,
    pub effective: PerfMode,
    pub degraded_until: Option<Instant>,
    slow_ticks: u32,
    pub peak_ms: f32,
}

impl Default for PerfState {
    fn default() -> Self {
        let cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4);
        Self {
            cores,
            fps: 0.0,
            frame_ms: 0.0,
            effective: PerfMode::Marea,
            degraded_until: None,
            slow_ticks: 0,
            peak_ms: 0.0,
        }
    }
}

impl PerfState {
    pub fn update(&mut self, ctx: &egui::Context, settings: &Settings) {
        let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.5);
        self.frame_ms = dt * 1000.0;
        self.fps = if self.fps <= 0.1 {
            1.0 / dt
        } else {
            self.fps * 0.93 + (1.0 / dt) * 0.07
        };
        self.peak_ms = self.peak_ms.max(self.frame_ms);

        let auto = match self.cores {
            0..=4 => PerfMode::Brisa,
            5..=8 => PerfMode::Marea,
            _ => PerfMode::Tormenta,
        };

        if settings.perf_mode == PerfMode::Auto {
            if self.fps < 26.0 && self.frame_ms > 36.0 {
                self.slow_ticks += 1;
            } else {
                self.slow_ticks = 0;
            }
            if self.slow_ticks > 120 {
                self.degraded_until = Some(Instant::now() + Duration::from_secs(20));
                self.slow_ticks = 0;
            }
            let degraded = self
                .degraded_until
                .map(|t| Instant::now() < t)
                .unwrap_or(false);
            self.effective = if degraded { PerfMode::Brisa } else { auto };
        } else {
            self.effective = settings.perf_mode;
        }
    }

    pub fn budget_bytes(&self) -> usize {
        match self.effective {
            PerfMode::Brisa => 180_000,
            PerfMode::Marea => 700_000,
            PerfMode::Tormenta => 3_000_000,
            PerfMode::Auto => 700_000,
        }
    }

    pub fn max_search(&self) -> usize {
        match self.effective {
            PerfMode::Brisa => 120,
            PerfMode::Marea => 300,
            PerfMode::Tormenta => 800,
            PerfMode::Auto => 300,
        }
    }

    pub fn max_nodes(&self) -> usize {
        match self.effective {
            PerfMode::Brisa => 140,
            PerfMode::Marea => 300,
            PerfMode::Tormenta => 520,
            PerfMode::Auto => 300,
        }
    }

    pub fn allow_map(&self) -> bool {
        self.effective != PerfMode::Brisa
    }

    pub fn allow_animations(&self, settings: &Settings) -> bool {
        !settings.reduce_motion && self.effective == PerfMode::Tormenta
    }

    pub fn label(&self) -> &'static str {
        self.effective.label()
    }

    pub fn degraded(&self) -> bool {
        self.degraded_until
            .map(|t| Instant::now() < t)
            .unwrap_or(false)
    }
}
