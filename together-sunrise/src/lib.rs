use mod_api::{
    self, ClientHost, Hooks, Registrar, RegistrationContext, KeyRegistration, 
    ScreenRenderPostEvent, Identifier
};

#[derive(Default)]
pub struct SunriseMod;

#[mod_api::sunrise_mod]
impl Hooks for SunriseMod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        // Registrazione diretta senza key_binds()
        r.register_key_mapping(
            KeyRegistration::new("together:toggle_overlay", "key.keyboard.g")
                .label("Together: Open Menu")
        );
    }

    fn screen_render_post(&self, _host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        let screen_id = event.screen.id;
        
        let is_target = screen_id.contains("inv") 
            || screen_id.contains("chest") 
            || screen_id == "pause";

        if is_target {
            let rect = event.screen.rect;
            let width = rect[2] - rect[0];
            let height = rect[3] - rect[1];
            
            // Costruttore Identifier(namespace, id)
            let logo_id = Identifier("together", "logo_small");
            
            let size = 16.0;
            let x = width - size - 10.0;
            let y = height - size - 10.0;

            // Chiamata a 4 argomenti: id, rect, z, color
            event.draw.sprite(
                logo_id,
                [x, y, x + size, y + size],
                0.0, // Z-level (profondità)
                0xFFFFFFFF
            );
        }
    }
}
