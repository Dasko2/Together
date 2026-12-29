use mod_api::prelude::*;
use mod_api::client::gui::{Screen, DrawContext, ScreenContext};
use mod_api::client::input::{Key, KeyAction, Registrar, Bind};

struct TogetherMenu;

impl Screen for TogetherMenu {
    fn draw(&mut self, ctx: &mut DrawContext, _mx: f32, _my: f32, _d: f32) {
        ctx.fill(0, 0, ctx.width(), ctx.height(), 0xAA000000);
        let (w, h) = (240.0, 180.0);
        let x = (ctx.width() - w) / 2.0;
        let y = (ctx.height() - h) / 2.0;
        
        // Pannello Pixel Art
        ctx.fill(x, y, x + w, y + h, 0xFF2A2A2A);
        ctx.fill(x + 2.0, y + 2.0, x + w - 2.0, y + h - 2.0, 0xFF4D4D4D);
        
        ctx.draw_centered_text("TOGETHER MOD", ctx.width() / 2.0, y + 10.0, 0xFF00FFFF);
        ctx.draw_centered_text("--- Emote Wheel (G) ---", ctx.width() / 2.0, y + 40.0, 0xFFFFFFFF);
        ctx.draw_centered_text("[ Friends | Emotes | Settings ]", ctx.width() / 2.0, y + 80.0, 0xFFE0E0E0);
    }
}

#[derive(Default)]
struct TogetherMod;

#[sunrise_mod]
impl Hooks for TogetherMod {
    fn init(&mut self) {
        println!("[Together] Mod Fully Loaded with HUD & Keybinds");
    }

    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        // Registrazione ufficiale del tasto nelle impostazioni di Sunrise
        registrar.key_binds().register(Key::G, "Open Together Menu");
    }

    fn draw_screen(&mut self, ctx: &mut DrawContext, screen: &dyn ScreenContext) {
        // Overlay Logo in basso a destra per Esc/Inventario
        // Controlliamo se lo schermo corrente è un menu o inventario
        if screen.is_menu() || screen.is_inventory() {
            let logo_size = 32.0;
            let padding = 10.0;
            let lx = ctx.width() - logo_size - padding;
            let ly = ctx.height() - logo_size - padding;
            
            // Disegniamo il logo piccolo (G celeste)
            ctx.draw_texture("together:textures/gui/logo_small.png", lx, ly, logo_size, logo_size);
        }
    }

    fn key_event(&mut self, key: Key, action: KeyAction, _mods: Modifiers) {
        // Usa il bind configurato (default G)
        if key == Key::G && action == KeyAction::Press {
            println!("[Together] Opening UI...");
            // mod_api::client::open_screen(TogetherMenu);
        }
    }
}
