use mod_api::{
    self, ClientHost, Hooks, Registrar, RegistrationContext, KeyRegistration, 
    ScreenRenderPostEvent, Identifier
};

#[derive(Default)]
pub struct SunriseMod;

#[mod_api::sunrise_mod]
impl Hooks for SunriseMod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.key_binds().register(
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
            // Usiamo il rettangolo dello schermo per le dimensioni
            let rect = event.screen.rect;
            let width = rect[2] - rect[0];
            let height = rect[3] - rect[1];
            
            // L'ID dello sprite nell'atlas (senza estensione e percorso gui/sprites)
            let logo_id = Identifier::new("together", "logo_small");
            
            let size = 16.0;
            let x = width - size - 10.0;
            let y = height - size - 10.0;

            // Tentativo con 'sprite'. Assumiamo firma: sprite(id, [x1, y1, x2, y2], color)
            event.draw.sprite(
                logo_id,
                [x, y, x + size, y + size],
                0xFFFFFFFF
            );
        }
    }
}
