//! Il menu al tramonto, basato sul tempo del mondo.
use crate::{sprite, white};
use mod_api::{ClientHost, DrawContext, GuiCanvas, GuiDrawError};

/// Dalle 7 (tick 1000) alle 19 (tick 13000) del mondo.
const TICKS: std::ops::Range<i64> = 1000..13000;

pub fn is_sunset(host: &dyn ClientHost) -> bool {
    host.clock().is_some_and(|c| TICKS.contains(&c.day_time.rem_euclid(24000)))
}

/// Lo sfondo dietro al disegno: riempie anche gli schermi piu' alti o piu' larghi.
pub fn fill(draw: &mut dyn DrawContext, [x, y, w, h]: [f32; 4], fade: f32, sunset: bool) {
    let alpha = ((fade * 255.0) as u32) << 24;
    let top = if sunset { 0x0026_1846 } else { 0x0014_121F };
    draw.fill([x, y, w, h / 2.0], alpha | top);
    draw.fill([x, y + h / 2.0, w, h / 2.0], alpha | 0x0014_121F);
}

/// Cielo, sole, montagne, nuvole e uccelli che si muovono piano, poi la scena.
pub fn draw(c: &mut dyn GuiCanvas, t: f32, fade: f32) -> Result<(), GuiDrawError> {
    let color = white(fade);
    let clouds = 14.0 + 8.0 * (t * 0.10).sin();
    let birds = [67.0 + 12.0 * (t * 0.15).sin(), 41.0 + 2.0 * (t * 0.6).sin()];
    sprite(c, "together:sunset_cielo", [-106.0, 0.0, 640.0, 240.0], color)?;
    sprite(c, "together:sunset_sole", [136.0, 60.0, 157.0, 110.0], color)?;
    sprite(c, "together:sunset_montagne", [-106.0, 0.0, 640.0, 240.0], color)?;
    sprite(c, "together:sunset_nuvole", [clouds, 44.0, 403.0, 66.0], color)?;
    sprite(c, "together:sunset_uccelli", [birds[0], birds[1], 271.0, 34.0], color)?;
    sprite(c, "together:sunset_scena", [0.0, 0.0, 427.0, 240.0], color)
}
