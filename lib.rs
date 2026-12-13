#![no_std]

use core::sync::atomic::{AtomicU32, Ordering};
use forge::log::prelude::*;

// Offset fungsi tabrakan (collision) pada MHGU 1.4.0, relatif terhadap awal main.
const OFS_COLLISION: usize = 0x170968;
// Catatan build ID (GNU note) MHGU 1.4.0.
const OFS_BUILD_NOTE: usize = 0x172e52c;
const BUILD_NOTE: [u8; 32] = [
    0x04, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0x47, 0x4e, 0x55, 0x00,
    0xfb, 0x08, 0xf1, 0xd2, 0x0f, 0xd1, 0x20, 0x4f, 0xe7, 0x07, 0x06, 0x72, 0x77, 0x7f, 0x86, 0x9b,
];
// 8 byte asli di awal fungsi: push {r4-r8, lr}; sub sp, sp, #16
const SITE_ORIGINAL: [u8; 8] = [0xf0, 0x41, 0x2d, 0xe9, 0x10, 0xd0, 0x4d, 0xe2];
// Hook plugin lain di tempat yang sama diawali kata ini (ldr pc, [pc, #-4]).
const FORGE_BRANCH: [u8; 4] = [0x04, 0xf0, 0x1f, 0xe5];

static HITS: AtomicU32 = AtomicU32::new(0);

// Fungsi tabrakan memakai minimal 7 argumen bilangan bulat (4 di register, sisanya di stack).
// Semua diteruskan apa adanya ke fungsi asli.
#[forge::hook(offset = 0x170968)]
fn hit_probe(
    a0: u32,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,
    a8: u32,
    a9: u32,
) -> u32 {
    let n = HITS.fetch_add(1, Ordering::Relaxed) + 1;
    if n <= 20 || n % 200 == 0 {
        info!("[EsHit] tabrakan #{} hit={:#x} monster={:#x} pos={:#x}", n, a1, a2, a3);
    }
    original!(a0, a1, a2, a3, a4, a5, a6, a7, a8, a9)
}

fn bytes_at(addr: usize, len: usize) -> &'static [u8] {
    unsafe { core::slice::from_raw_parts(addr as *const u8, len) }
}

fn install() {
    let base = forge::mem::text_addr();
    if base == 0 {
        info!("[EsHit] alamat main tidak ditemukan, hook tidak dipasang");
        return;
    }
    if bytes_at(base as usize + OFS_BUILD_NOTE, 32) != BUILD_NOTE {
        info!("[EsHit] bukan MHGU 1.4.0, hook tidak dipasang");
        return;
    }
    let site = bytes_at(base as usize + OFS_COLLISION, 8);
    if site != SITE_ORIGINAL && site[..4] != FORGE_BRANCH {
        info!("[EsHit] byte di lokasi hook tidak dikenal, hook tidak dipasang");
        return;
    }
    forge::install_hook!(base, hit_probe);
    info!("[EsHit] hook tabrakan dipasang");
}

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
        // Dipasang pada update pertama supaya berada di luar hook plugin lain.
        if self.frames == 1 {
            install();
        }
    }
}

