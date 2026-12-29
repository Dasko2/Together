use mod_api::prelude::*;
use mod_api::client::gui::{Screen, ScreenContext, DrawContext, Widget};
use mod_api::client::input::{Key, KeyAction};

struct TogetherMenu;

impl Screen for TogetherMenu {
    fn draw(&mut self, ctx: &mut DrawContext, _mouse_x: f32, _mouse_y: f32, _delta: f32) {
        // Hand-made Pixel UI Style
        // Background overlay
        ctx.fill(0, 0, ctx.width(), ctx.height(), 0x88000000);
        
        // Main Panel (Pixelated borders)
        let panel_w = 200.0;
        let panel_h = 150.0;
        let x = (ctx.width() - panel_w) / 2.0;
        let y = (ctx.height() - panel_h) / 2.0;
        
        // Shadow
        ctx.fill(x + 4.0, y + 4.0, x + panel_w + 4.0, y + panel_h + 4.0, 0xFF111111);
        // Border
        ctx.fill(x, y, x + panel_w, y + panel_h, 0xFF373737);
        // Inner
        ctx.fill(x + 2.0, y + 2.0, x + panel_w - 2.0, y + panel_h - 2.0, 0xFF8B8B8B);
        
        // Title
        ctx.draw_centered_text("TOGETHER", ctx.width() / 2.0, y + 10.0, 0xFFFFFFFF);
        
        // Buttons / Options placeholder
        ctx.fill(x + 10.0, y + 40.0, x + panel_w - 10.0, y + 60.0, 0xFF555555);
        ctx.draw_centered_text("Friends List", ctx.width() / 2.0, y + 45.0, 0xFFE0E0E0);
        
        ctx.fill(x + 10.0, y + 70.0, x + panel_w - 10.0, y + 90.0, 0xFF555555);
        ctx.draw_centered_text("Emotes", ctx.width() / 2.0, y + 75.0, 0xFFE0E0E0);
        
        ctx.fill(x + 10.0, y + 100.0, x + panel_w - 10.0, y + 120.0, 0xFF555555);
        ctx.draw_centered_text("Quick Join", ctx.width() / 2.0, y + 105.0, 0xFFE0E0E0);
    }
}

struct TogetherMod;

#[sunrise_mod]
impl Hooks for TogetherMod {
    fn init(&mut self) {
        println!("Together Mod UI Initialized");
    }

    fn key_event(&mut self, key: Key, action: KeyAction, _mods: Modifiers) {
        // Open menu with 'G' (Key::G)
        if key == Key::G && action == KeyAction::Press {
            // Logic to open the screen
            // client_api::open_screen(TogetherMenu);
        }
    }
}
