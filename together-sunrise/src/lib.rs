use mod_api::prelude::*;

// Struttura per il menu (GUI)
struct TogetherMenu;

impl mod_api::Hooks for TogetherMenu {} // Interfaccia minima per la GUI

#[derive(Default)]
struct TogetherMod;

#[mod_api::sunrise_mod]
impl Hooks for TogetherMod {
    fn init(&mut self) {
        println!("[Together] Mod caricata con successo sulla Dev 02/12/26!");
    }

    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        // Registrazione del tasto G nelle impostazioni ufficiali di Sunrise
        r.key_binds().register(Key::G, "Together Menu");
    }

    fn draw_screen(&mut self, ctx: &mut DrawContext, screen: &dyn ScreenContext) {
        // Logo HUD in basso a destra (Stile Lunar)
        // Visibile in Inventario, Chest, Menu ESC, ecc.
        if screen.is_menu() || screen.is_inventory() {
            let size = 32.0;
            let pad = 8.0;
            ctx.draw_texture(
                "together:textures/gui/logo_small.png",
                ctx.width() - size - pad,
                ctx.height() - size - pad,
                size,
                size
            );
        }
    }

    fn key_event(&mut self, key: Key, action: KeyAction, _mods: Modifiers) {
        // Rilevamento pressione tasto G
        if key == Key::G && action == KeyAction::Press {
            println!("[Together] Apertura menu...");
            // Logica per mostrare la ruota delle emote o il menu principale
        }
    }
}
