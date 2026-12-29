use mod_api::{Hooks, Registrar, ScreenContext, DrawContext, Key};

struct TogetherMod;

#[mod_api::sunrise_mod]
impl Hooks for TogetherMod {
    fn init(&mut self) {
        println!("[Together] Mod Init!");
    }

    fn register(&self, r: &mut dyn Registrar) {
        r.key_binds().register(Key::G, "Together Menu");
    }

    fn render_screen(&mut self, ctx: &mut DrawContext, screen: &dyn ScreenContext) {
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
