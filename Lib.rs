#![no_std]

use forge::log::prelude::*;

struct EsHitProbe {
    frames: u32,
}

#[forge::plugin]
impl forge::Plugin for EsHitProbe {
    const NAME: &'static str = "Es Hit Probe";

    fn new() -> Self {
        info!("[EsHit] plugin berhasil dimuat");
        Self { frames: 0 }
    }

    fn on_update(&mut self, _dt: f32) {
        self.frames += 1;
        if self.frames == 1 {
            info!("[EsHit] update pertama berjalan");
        }
        // sekitar tiap 60 detik pada 30 FPS
        if self.frames % 1800 == 0 {
            info!("[EsHit] masih berjalan, frame {}", self.frames);
        }
    }
      }
