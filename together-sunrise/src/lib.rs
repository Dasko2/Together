use mod_api::client::hud_layout::{Blend, PoseOp};
use mod_api::client::widgets::ScreenWidget;
use mod_api::{
    ClientHost, ClientTickPostEvent, DrawContext, Flow, GuiCanvas, GuiDrawError, Hooks,
    KeyRegistration, Registrar, RegistrationContext, ScreenInitPostEvent,
    ScreenKeyPressedPreEvent, ScreenRenderPostEvent,
};
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use std::time::Instant;

mod nametag;
mod skin;
mod sky;
mod music;
mod popup;

const ID: &str = "together";
const KEY: &str = "toggle_overlay";
/// Larghezza del logo, in parti della finestra (0.167 = un sesto).
const LOGO: f32 = 0.167;
/// I cartelli: immagine e posizione da fermi.
const SIGNS: [(&str, [f32; 4]); 4] = [
    ("together:emotes", [100.0, 196.0, 50.0, 20.0]),
    ("together:friends", [159.0, 198.0, 52.0, 20.0]),
    ("together:worlds", [216.0, 198.0, 52.0, 20.0]),
    ("together:cosmetics", [275.0, 196.0, 52.0, 20.0]),
];

/// Da 0 a 1 tra `start` e `start + len` secondi.
fn step(t: f32, start: f32, len: f32) -> f32 {
    ((t - start) / len).clamp(0.0, 1.0)
}

/// Caduta con un rimbalzo: 0 in alto, 1 al suo posto.
fn bounce(p: f32) -> f32 {
    if p < 0.7 { (p / 0.7).powi(2) } else { 1.0 - 0.6 * (p - 0.7) * (1.0 - p) / 0.15 }
}

fn white(alpha: f32) -> u32 {
    ((alpha * 255.0) as u32) << 24 | 0x00FF_FFFF
}

fn sprite(c: &mut dyn GuiCanvas, n: &str, r: [f32; 4], argb: u32) -> Result<(), GuiDrawError> {
    c.blit_sprite(n, r, None, argb, Blend::Textured)
}

/// Il menu intero. `page` 0 e' il menu, da 1 a 4 la pagina del cartello.
struct Menu {
    rect: [f32; 4],
    page: Arc<AtomicU8>,
    start: Instant,
    last: Instant,
    mouse_x: f32,
    angle: [f32; 4],
    speed: [f32; 4],
    failed: bool,
}
impl Menu {
    /// Angolo in alto a sinistra e scala del disegno 427x240.
    fn place(&self) -> (f32, f32, f32) {
        let [x, y, w, h] = self.rect;
        let s = (w / 427.0).min(h / 240.0);
        (x + (w - 427.0 * s) / 2.0, y + (h - 240.0 * s) / 2.0, s)
    }

    fn sign_at(&self, mouse: [f32; 2]) -> Option<usize> {
        let (ox, oy, s) = self.place();
        let (mx, my) = ((mouse[0] - ox) / s, (mouse[1] - oy) / s);
        SIGNS.iter().position(|(_, [x, y, w, h])| {
            mx >= *x && mx < x + w && my >= *y && my < y + h
        })
    }

    fn swing(&mut self, t: f32, mouse: [f32; 2], over: Option<usize>) {
        let dt = self.last.elapsed().as_secs_f32().min(0.05);
        self.last = Instant::now();
        let push = (mouse[0] - self.mouse_x).clamp(-20.0, 20.0) * 0.06;
        self.mouse_x = mouse[0];
        for i in 0..4 {
            if t < 0.65 + i as f32 * 0.08 {
                continue;
            }
            if over == Some(i) {
                self.speed[i] -= push;
            }
            self.speed[i] -= (60.0 * self.angle[i] + 3.0 * self.speed[i]) * dt;
            self.angle[i] = (self.angle[i] + self.speed[i] * dt).clamp(-0.14, 0.14);
        }
    }
}

impl ScreenWidget for Menu {
    fn bounds(&self) -> [f32; 4] {
        self.rect
    }
    fn render(
        &mut self, host: &dyn ClientHost, draw: &mut dyn DrawContext, mouse: [f32; 2],
        _: bool, _: bool, _: f32,
    ) {
        let page = self.page.load(Relaxed);
        if page == skin::FROM_PAUSE {
            popup::draw(draw, self.rect, self.place(), page, mouse);
            return;
        }
        let t = self.start.elapsed().as_secs_f32();
        let over = if page == 0 { self.sign_at(mouse) } else { None };
        self.swing(t, mouse, over);
        let (ox, oy, s) = self.place();
        let angle = self.angle;
        let fade = step(t, 0.0, 0.15);
        let sunset = sky::is_sunset(host);
        sky::fill(draw, self.rect, fade, sunset);
        let result = draw.draw_gui(&mut |c| {
            c.scope(&[PoseOp::Translate(ox, oy), PoseOp::Scale(s, s)], None, &mut |c| {
                if sunset {
                    sky::draw(c, t, fade)?;
                } else {
                    sprite(c, "together:scena", [0.0, 0.0, 427.0, 240.0], white(fade))?;
                }
                sprite(c, "together:corda", [94.0, 186.0, 240.0, 13.0], white(fade))?;
                let y = 29.0 - 60.0 * (1.0 - bounce(step(t, 0.2, 0.35)));
                sprite(c, "together:titolo", [153.0, y, 124.0, 26.0], u32::MAX)?;
                for (i, (name, [x, y, w, h])) in SIGNS.into_iter().enumerate() {
                    let p = step(t, 0.35 + i as f32 * 0.08, 0.3);
                    let color = match over {
                        Some(o) if o == i => u32::MAX,
                        _ => white(p) & 0xFFDD_DDDD,
                    };
                    let hook = [x + w / 2.0, y - 2.0 - 30.0 * (1.0 - bounce(p))];
                    let ops = [PoseOp::Translate(hook[0], hook[1]), PoseOp::Rotate(angle[i])];
                    c.scope(&ops, None, &mut |c| sprite(c, name, [-w / 2.0, 2.0, w, h], color))?;
                }
                let g = step(t, 0.1, 0.35);
                let fire = [214.0 - 16.0 * g, 147.0 - 75.0 * g, 32.0 * g, 75.0 * g];
                sprite(c, "together:fire", fire, u32::MAX)
            })
        });
        if let (Err(e), false) = (result, self.failed) {
            self.failed = true;
            eprintln!("[Together] il menu non si disegna: {e}");
        }
        music::credit(draw, self.rect);
        if page != 0 {
            popup::draw(draw, self.rect, self.place(), page, mouse);
        }
    }

    fn mouse_clicked(
        &mut self, host: &mut dyn ClientHost, mouse: [f32; 2], button: i32, _: u32, _: bool,
    ) -> bool {
        if button == 0 && self.page.load(Relaxed) == 0 {
            if let Some(i) = self.sign_at(mouse) {
                self.page.store(i as u8 + 1, Relaxed);
                            }
        } else if button == 0 && popup::on_button(self.place(), mouse) {
                        if self.page.load(Relaxed) == skin::FROM_PAUSE {
                host.mod_screen_close(ID);
            } else {
                self.page.store(0, Relaxed);
            }
        }
        true
    }
}

#[derive(Default)]
pub struct SunriseMod {
    page: Arc<AtomicU8>,
    music: music::MenuMusic,
}

#[mod_api::sunrise_mod]
impl Hooks for SunriseMod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_key_mapping(
            KeyRegistration::new(KEY, "key.keyboard.g").label("key.together.menu"),
        );
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        let open = host.mod_screen() == Some(ID) && self.page.load(Relaxed) != skin::FROM_PAUSE;
        self.music.tick(host, open);
        
        let Ok(key) = host.mod_key_mapping(ID, KEY) else { return };
        if key.consume_click(host).unwrap_or(false) && host.playing() {
            self.page.store(0, Relaxed);
            host.mod_screen_open(ID);
        }
    }

    fn screen_init_post(&self, host: &dyn ClientHost, event: &mut ScreenInitPostEvent<'_>) {
        if matches!(event.screen.id, "pause" | "paused") {
            let page = Arc::clone(&self.page);
            event.widgets.add_widget(Box::new(skin::Skin::new(event.screen.rect, page)));
            return;
        }
        if host.mod_screen() != Some(ID) {
            return;
        }
        event.widgets.add_widget(Box::new(Menu {
            rect: event.screen.rect,
            page: Arc::clone(&self.page),
            start: Instant::now(),
            last: Instant::now(),
            mouse_x: 0.0,
            angle: [0.12, -0.12, 0.12, -0.12],
            speed: [0.0; 4],
            failed: false,
        }));
    }

    fn screen_key_pressed_pre(
        &self, host: &mut dyn ClientHost, event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() == Some(ID)
            && event.key == "key.keyboard.escape"
            && self.page.load(Relaxed) != skin::FROM_PAUSE
            && self.page.swap(0, Relaxed) != 0
        {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn screen_render_post(&self, _: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if matches!(event.screen.id, "inventory" | "creative" | "pause" | "paused") {
            let [w, h] = event.draw.size();
            let (lw, lh) = (w * LOGO, w * LOGO * 72.0 / 448.0);
            let at = [w - lw - w * 0.01, h - lh - w * 0.01, lw, lh];
            event.draw.sprite_whole("together:logo_full", at, None);
        }
    }

    fn music(&self, _: &dyn ClientHost, event: &mut mod_api::MusicEvent<'_>) {
        self.music.duck(&mut event.volume);
    }

    fn submit_custom_geometry(
        &self, host: &dyn ClientHost, event: &mut mod_api::SubmitCustomGeometryEvent<'_>,
    ) {
        nametag::draw(host, event);
    }
}

// Together Relay Connection
pub fn connect_to_relay() {
    let url = "ws://151.240.30.16:10075";
    // Logica di connessione WebSocket (usando le librerie Sunrise)
    // ...
}
