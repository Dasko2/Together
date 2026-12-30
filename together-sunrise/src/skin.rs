//! La skin che gira e il pulsante dei cosmetici nel menu di pausa (ESC).
use crate::ID;
use mod_api::client::widgets::ScreenWidget;
use mod_api::{
    ClientHost, DrawContext, EntityRef, GuiEntity, Scene, SceneClock, SceneEntity, SceneView,
};
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

/// La pagina cosmetici aperta dal menu di pausa: ESC torna alla pausa.
pub const FROM_PAUSE: u8 = 5;
/// La maglietta del pulsante, a righe: riga, inizio, larghezza.
const SHIRT: [[f32; 3]; 10] = [
    [0.0, 2.0, 2.0], [0.0, 6.0, 2.0], [1.0, 1.0, 8.0], [2.0, 0.0, 10.0], [3.0, 0.0, 10.0],
    [4.0, 2.0, 6.0], [5.0, 2.0, 6.0], [6.0, 2.0, 6.0], [7.0, 2.0, 6.0], [8.0, 2.0, 6.0],
];

pub struct Skin {
    /// Centro della skin: resta fermo, si gira soltanto.
    center: [f32; 2],
    page: Arc<AtomicU8>,
    /// Giro a destra e sinistra, poi sopra e sotto, in gradi.
    turn: [f32; 2],
    turning: bool,
    failed: bool,
}

impl Skin {
    /// A meta' tra il bordo sinistro e i bottoni della pausa.
    pub fn new([x, y, w, h]: [f32; 4], page: Arc<AtomicU8>) -> Self {
        let center = [x + (w / 2.0 - 102.0) / 2.0, y + h / 4.0 + 51.0];
        Self { center, page, turn: [0.0; 2], turning: false, failed: false }
    }

    fn button(&self) -> [f32; 4] {
        [(self.center[0] - 9.0).floor(), (self.center[1] + 71.0).floor(), 18.0, 18.0]
    }

    fn on_button(&self, [mx, my]: [f32; 2]) -> bool {
        let [x, y, w, h] = self.button();
        mx >= x && mx < x + w && my >= y && my < y + h
    }
}
impl ScreenWidget for Skin {
    fn bounds(&self) -> [f32; 4] {
        [self.center[0] - 50.0, self.center[1] - 70.0, 100.0, 160.0]
    }

    fn render(
        &mut self, host: &dyn ClientHost, draw: &mut dyn DrawContext, mouse: [f32; 2],
        _: bool, _: bool, _: f32,
    ) {
        let [cx, cy] = self.center;
        if let Some(player) = host.local_player() {
            // Rivolto verso chi guarda, con il centro del corpo come perno.
            let me = GuiEntity::existing(EntityRef::from(player));
            let me = SceneEntity::new(me, [0.0; 3]).turned(180.0, 180.0, 0.0);
            let clock = SceneClock::new(1, 0, 1.0).animate_blocks(false);
            let scene = Scene::new(Vec::new()).with_entities(vec![me]).with_clock(clock);
            let view = SceneView::new([0.0, 0.9, 0.0], self.turn[0], self.turn[1], 62.0);
            let area = [cx - 50.0, cy - 70.0, cx + 50.0, cy + 70.0];
            let drawn = draw.draw_scene(area, &scene, view);
            if let (Err(e), false) = (drawn, self.failed) {
                self.failed = true;
                eprintln!("[Together] la skin non si disegna: {e:?}");
            }
        }
        let [x, y, w, h] = self.button();
        let over = self.on_button(mouse);
        draw.fill([x, y, w, h], if over { 0xFFFF_FFFF } else { 0xFF00_0000 });
        let inside = if over { 0xFF5A_5A5A } else { 0xFF33_3333 };
        draw.fill([x + 1.0, y + 1.0, w - 2.0, h - 2.0], inside);
        for [row, start, len] in SHIRT {
            draw.fill([x + 4.0 + start, y + 4.0 + row, len, 1.0], 0xFFFF_FFFF);
        }
    }
    fn mouse_clicked(
        &mut self, host: &mut dyn ClientHost, mouse: [f32; 2], button: i32, _: u32, _: bool,
    ) -> bool {
        if button != 0 {
            return false;
        }
        self.turning = !self.on_button(mouse);
        if !self.turning {
            self.page.store(FROM_PAUSE, Relaxed);
            crate::music::click(host);
                    host.mod_screen_open_child(ID);
        }
        true
    }

    fn mouse_dragged(
        &mut self, _: &mut dyn ClientHost, _: [f32; 2], _: i32, delta: [f32; 2], _: u32,
    ) -> bool {
        if self.turning {
            for i in 0..2 {
                self.turn[i] = (self.turn[i] + delta[i] * 1.5) % 360.0;
            }
        }
        self.turning
    }

    fn mouse_released(&mut self, _: &mut dyn ClientHost, _: [f32; 2], _: i32, _: u32) -> bool {
        std::mem::take(&mut self.turning)
    }
}
