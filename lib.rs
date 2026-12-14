#![no_std]

use core::sync::atomic::{AtomicU32, Ordering};
use forge::imgui::{DrawList, color, get_io};
use forge::log::prelude::*;
use forge::sys::imgui::ImVec2;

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
    if n <= 5 || n % 500 == 0 {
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

// Lama efek (detik) dan arah 16 serpihan (cos, sin) tiap 22,5 derajat.
const DURASI: f32 = 0.45;
const ARAH: [(f32, f32); 16] = [
    (1.0, 0.0),
    (0.9239, 0.3827),
    (0.7071, 0.7071),
    (0.3827, 0.9239),
    (0.0, 1.0),
    (-0.3827, 0.9239),
    (-0.7071, 0.7071),
    (-0.9239, 0.3827),
    (-1.0, 0.0),
    (-0.9239, -0.3827),
    (-0.7071, -0.7071),
    (-0.3827, -0.9239),
    (0.0, -1.0),
    (0.3827, -0.9239),
    (0.7071, -0.7071),
    (0.9239, -0.3827),
];
// Jarak lontar dan panjang tiap serpihan (dalam piksel pada layar setinggi 1080).
const LONTAR: [f32; 16] = [
    210.0, 150.0, 240.0, 160.0, 200.0, 150.0, 230.0, 170.0, 215.0, 145.0, 235.0, 165.0, 205.0, 155.0, 245.0, 175.0,
];
const PANJANG: [f32; 16] = [
    70.0, 48.0, 78.0, 52.0, 66.0, 46.0, 74.0, 54.0, 68.0, 44.0, 80.0, 50.0, 64.0, 49.0, 76.0, 56.0,
];

struct EsHitProbe {
    frames: u32,
    seen: u32,
    age: f32,
}

#[forge::plugin]
impl forge::Plugin for EsHitProbe {
    const NAME: &'static str = "Es Hit Probe";

    fn new() -> Self {
        info!("[EsHit] plugin berhasil dimuat");
        Self { frames: 0, seen: 0, age: 10.0 }
    }

    fn on_update(&mut self, dt: f32) {
        self.frames += 1;
        // Dipasang pada update pertama supaya berada di luar hook plugin lain.
        if self.frames == 1 {
            install();
        }
        let dt = if dt > 0.0 && dt < 0.25 { dt } else { 1.0 / 30.0 };
        if self.age < 10.0 {
            self.age += dt;
        }
        let n = HITS.load(Ordering::Relaxed);
        if n != self.seen {
            self.seen = n;
            // Mulai efek baru hanya jika efek sebelumnya sudah hampir selesai.
            if self.age > 0.12 {
                self.age = 0.0;
            }
        }
    }

    fn on_imgui_free_render(&mut self) {
        if self.age >= DURASI {
            return;
        }
        let io = get_io();
        let (w, h) = (io.DisplaySize.x, io.DisplaySize.y);
        if !(w > 0.0 && h > 0.0) {
            return;
        }
        let u = self.age / DURASI;
        let pudar = 1.0 - u;
        let s = h / 1080.0;
        let (cx, cy) = (w * 0.5, h * 0.5);
        let dl = DrawList::foreground();

        dl.add_circle(
            ImVec2::new(cx, cy),
            (30.0 + 170.0 * u) * s,
            color(190, 235, 255, (120.0 * pudar) as u8),
            48,
            3.0 * s,
        );
        dl.add_circle_filled(
            ImVec2::new(cx, cy),
            26.0 * pudar * s,
            color(235, 250, 255, (200.0 * pudar) as u8),
            24,
        );
        for i in 0..16 {
            let (dx, dy) = ARAH[i];
            let r = (24.0 + LONTAR[i] * u) * s;
            let l = PANJANG[i] * s * (1.0 - 0.5 * u);
            let hw = 7.0 * s;
            let (bx, by) = (cx + dx * r, cy + dy * r);
            let (tx, ty) = (cx + dx * (r + l), cy + dy * (r + l));
            let (px, py) = (-dy * hw, dx * hw);
            let a = (235.0 * pudar) as u8;
            let c = if i % 2 == 0 { color(200, 238, 255, a) } else { color(120, 200, 255, a) };
            dl.add_triangle_filled(
                ImVec2::new(tx, ty),
                ImVec2::new(bx + px, by + py),
                ImVec2::new(bx - px, by - py),
                c,
            );
        }
    }
}

