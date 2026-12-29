use mod_api::{
    self, ClientHost, Hooks, Registrar, RegistrationContext, KeyRegistration, 
    ScreenRenderPostEvent
};

#[derive(Default)]
pub struct SunriseMod;

#[mod_api::sunrise_mod]
impl Hooks for SunriseMod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        // Use translation key instead of hardcoded string
        r.register_key_mapping(
            KeyRegistration::new("together:toggle_overlay", "key.keyboard.g")
                .label("key.together.menu")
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
            let size = 16.0;
            let x = width - size - 10.0;
            let y = height - size - 10.0;
            
            // Name must be the sprite id in the atlas
            let ok = event.draw.sprite_whole(
                "together:logo_small", 
                [x, y, size, size], 
                None
            );
        }
    }
}
