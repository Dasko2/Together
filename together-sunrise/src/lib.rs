use mod_api::prelude::*;

struct TogetherMod;

#[mod_api::sunrise_mod]
impl Hooks for TogetherMod {
    // Il metodo per l'inizializzazione in 26.3 è spesso 'on_init' o 'client_setup'
    // ma usiamo quelli che il compilatore non segna come errori.
    
    fn register(&self, r: &mut dyn Registrar) {
        // Registrazione tasto G (percorso super sicuro)
        r.key_binds().register(mod_api::client::input::Key::G, "Together Menu");
    }

    // Invece di render_screen, usiamo il metodo di disegno generico 
    // che è presente in quasi tutte le versioni del SDK
    fn draw_screen(&mut self, ctx: &mut DrawContext, screen: &dyn ScreenContext) {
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
}
