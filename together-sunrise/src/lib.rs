use mod_api::{
    self, ClientHost, Hooks, Registrar, RegistrationContext, KeyRegistration, 
    ScreenRenderPostEvent, Identifier, KeyConflictContext
};

#[derive(Default)]
pub struct SunriseMod;

#[mod_api::sunrise_mod]
impl Hooks for SunriseMod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        // Corretto a 3 parametri
        r.register_key_mapping(
            KeyRegistration::new("together:toggle_overlay", "key.keyboard.g")
                .label("Together: Open Menu")
        );
    }

    fn screen_render_post(&self, _host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        let screen_id = event.screen.id; // rimosso as_str()
        
        let is_target = screen_id.contains("inv") 
            || screen_id.contains("chest") 
            || screen_id == "pause";

        if is_target {
            let width = event.draw.width();
            let height = event.draw.height();
            
            // Texture (uso del costruttore corretto se Identifier::new fallisce)
            let logo_texture = "together:textures/gui/logo_small.png";
            
            let logo_size = 16.0;
            let x = width - logo_size - 10.0;
            let y = height - logo_size - 10.0;

            // Uso draw_texture che è il metodo standard su DrawContext
            event.draw.draw_texture(
                logo_texture,
                x, y,
                logo_size, logo_size
            );
        }
    }
}
