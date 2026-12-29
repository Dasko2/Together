use mod_api::{
    self, ClientHost, Hooks, Registrar, KeyRegistration, 
    ScreenRenderPostEvent, Identifier
};

#[derive(Default)]
pub struct SunriseMod;

#[mod_api::sunrise_mod]
impl Hooks for SunriseMod {
    /// Fase di registrazione ufficiale per keybind e componenti.
    fn register(&self, r: &mut dyn Registrar) {
        // Registra il tasto G come da richiesta.
        r.register_key_mapping(
            KeyRegistration::new("together:toggle_overlay", "key.keyboard.g")
                .label("Together: Open Menu")
        );
    }

    /// Hook di rendering UI dopo che lo schermo è stato disegnato (Inventory/ESC).
    fn screen_render_post(&self, _host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        let screen_id = event.screen.id.as_str();
        
        // Verifica se siamo in un inventario o nel menu di pausa (Lunar-style HUD).
        let is_target_screen = screen_id.contains("inv") 
            || screen_id.contains("chest") 
            || screen_id == "pause" 
            || screen_id == "inventory";

        if is_target_screen {
            let [width, height] = event.draw.size();
            
            // Texture logo celeste (G).
            let logo_texture = Identifier::new("together", "textures/gui/logo_small.png");
            
            // Offset 10px in basso a destra.
            let logo_size = 16.0;
            let x = width - logo_size - 10.0;
            let y = height - logo_size - 10.0;

            // Disegna lo sprite nativo.
            event.draw.native_sprite(
                logo_texture,
                [x, y, x + logo_size, y + logo_size],
                0xFFFFFFFF
            );
        }
    }
}
