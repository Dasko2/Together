use mod_api::{
    self, ClientHost, Hooks, Registrar, RegistrationContext, KeyRegistration, 
    ScreenRenderPostEvent, ScreenInitPostEvent, ClientTickPostEvent
};

#[derive(Default)]
pub struct SunriseMod {
    menu_key: Option<mod_api::ModKeyMappingRef>,
    logo_error_logged: bool,
}

#[mod_api::sunrise_mod]
impl Hooks for SunriseMod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_key_mapping(
            KeyRegistration::new("toggle_overlay", "key.keyboard.g")
                .label("key.together.menu")
        );
    }

    fn client_setup(&mut self, host: &mut dyn ClientHost) {
        self.menu_key = host.mod_key_mapping("together", "toggle_overlay");
    }

    fn client_tick_post(&mut self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        if let Some(mapping) = &self.menu_key {
            // Controlla se il tasto è stato premuto e consuma il click
            if host.playing() && mapping.consume_click(host).unwrap_or(false) {
                host.mod_screen_open("together");
            }
        }
    }

    fn screen_init_post(&mut self, host: &mut dyn ClientHost, event: &mut ScreenInitPostEvent) {
        // Se lo schermo corrente è il nostro mod screen "together"
        if host.mod_screen() == Some("together") {
            let [sw, sh] = event.draw.size();
            let cx = sw / 2.0;
            let cy = sh / 2.0;

            // Bottone Emotes (ID: 0)
            event.widgets.add_button(0, [cx - 50.0, cy - 20.0, 100.0, 20.0], "Emotes");
            // Bottone Done (ID: 1)
            event.widgets.add_button(1, [cx - 50.0, cy + 10.0, 100.0, 20.0], "Done");
        }
    }

    fn widget_click_post(&mut self, host: &mut dyn ClientHost, id: u32) {
        if host.mod_screen() == Some("together") {
            match id {
                0 => { /* Emotes - non fa niente per ora */ },
                1 => host.close_screen(),
                _ => {}
            }
        }
    }

    fn screen_render_post(&mut self, _host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        let screen_id = event.screen.id;
        
        // Match esatto ID schermi richiesti
        let is_target = matches!(screen_id, "inventory" | "creative" | "paused");

        if is_target {
            let [px, py, pw, ph] = event.screen.rect;
            let size = 16.0;
            let x = px + pw - size - 10.0;
            let y = py + ph - size - 10.0;

            let ok = event.draw.sprite_whole(
                "together:logo_small", 
                [x, y, size, size], 
                None
            );
            
            if !ok && !self.logo_error_logged {
                println!("[Together] ERRORE: Logo 'together:logo_small' non trovato nell'atlas!");
                self.logo_error_logged = true;
            }
        }
    }
}
