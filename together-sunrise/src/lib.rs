use mod_api::{
    self, ClientHost, Hooks, Registrar, RegistrationContext, KeyRegistration, 
    ScreenInitPostEvent, ScreenRenderPostEvent, Button, Text
};

const ID: &str = "together";

#[derive(Default)]
pub struct SunriseMod;

#[mod_api::sunrise_mod]
impl Hooks for SunriseMod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_key_mapping(
            KeyRegistration::new("toggle_overlay", "key.keyboard.g").label("key.together.menu")
        );
    }

    fn screen_init_post(&self, host: &dyn ClientHost, event: &mut ScreenInitPostEvent<'_>) {
        // Menu principale "together"
        if host.mod_screen() == Some(ID) {
            let [px, py, pw, ph] = event.screen.rect;
            let cx = px + pw / 2.0;
            let cy = py + ph / 2.0;

            let buttons = ["Emotes", "Friends", "Worlds", "Cosmetics"];
            for (i, name) in buttons.iter().enumerate() {
                event.widgets.add_button(Button::new(
                    [cx - 75.0, cy - 80.0 + (i as f32 * 30.0), 150.0, 20.0],
                    Text::literal(name),
                    move |_state, host| {
                        host.mod_screen_open(name);
                    },
                ));
            }
        }
        
        // Pagina nera per le sottosezioni
        if matches!(host.mod_screen(), Some("Emotes" | "Friends" | "Worlds" | "Cosmetics")) {
            // Eventuale logica qui
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if host.mod_screen() == Some("Emotes") || host.mod_screen() == Some("Friends") 
           || host.mod_screen() == Some("Worlds") || host.mod_screen() == Some("Cosmetics") {
            // Sfondo tutto nero
            event.draw.native_fill([0.0, 0.0, 1000.0, 1000.0], 0xFF000000);
        }
    }
}
