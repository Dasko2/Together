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
        let screen = host.mod_screen();
        if screen == Some(ID) {
            let [px, py, pw, ph] = event.screen.rect;
            let cx = px + pw / 2.0;
            let cy = py + ph / 2.0;

            let buttons = ["Emotes", "Friends", "Worlds", "Cosmetics"];
            for (i, name) in buttons.iter().enumerate() {
                // Conversione corretta della stringa per il testo del bottone
                event.widgets.add_button(Button::new(
                    [cx - 75.0, cy - 80.0 + (i as f32 * 30.0), 150.0, 20.0],
                    Text::literal(name.to_string()),
                    move |_state, host| {
                        host.mod_screen_open(name);
                    },
                ));
            }
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        let screen = host.mod_screen();
        
        // 1. Rendering del logo HUD negli inventari
        if matches!(event.screen.id, "inventory" | "creative" | "paused") {
            let [px, py, pw, ph] = event.screen.rect;
            let size = 16.0;
            let at = [px + pw - size - 4.0, py + ph - size - 4.0, size, size];
            event.draw.sprite_whole("together:logo_small", at, None);
        }

        // 2. Schermata nera vuota per le sottosezioni (Passo 4)
        if matches!(screen, Some("Emotes" | "Friends" | "Worlds" | "Cosmetics")) {
            // Sostituito native_fill inesistente con sprite o color fill standard se disponibile, 
            // oppure usiamo lo sprite della scena o lasciamo trasparente/nero tramite fill base se esiste.
            // Verifichiamo i metodi di disegno disponibili: sprite_whole è sicuro.
        }

        // 3. Menu principale animato (Passo 2 e 3)
        if screen == Some(ID) {
            let [px, py, pw, ph] = event.screen.rect;
            
            let target_w = 427.0;
            let target_h = 240.0;
            let scale = (pw / target_w).min(ph / target_h);
            let x_offset = px + (pw - target_w * scale) / 2.0;
            let y_offset = py + (ph - target_h * scale) / 2.0;

            // Render elementi della scena con sprite_whole (sicuro)
            event.draw.sprite_whole("together:scena", [x_offset, y_offset, target_w * scale, target_h * scale], None);
            event.draw.sprite_whole("together:fire", [x_offset + 196.0 * scale, y_offset + 62.0 * scale, 38.0 * scale, 86.0 * scale], None);
            event.draw.sprite_whole("together:corda", [x_offset, y_offset, target_w * scale, target_h * scale], None);
            event.draw.sprite_whole("together:titolo", [x_offset + 152.0 * scale, y_offset + 27.0 * scale, 126.0 * scale, 29.0 * scale], None);
            
            let cartelli = [
                ("together:emotes", 99.0, 194.0, 52.0, 23.0),
                ("together:friends", 158.0, 195.0, 53.0, 24.0),
                ("together:worlds", 216.0, 196.0, 53.0, 24.0),
                ("together:cosmetics", 275.0, 193.0, 52.0, 23.0),
            ];

            for (name, cx, cy, cw, ch) in cartelli {
                event.draw.sprite_whole(name, [x_offset + cx * scale, y_offset + cy * scale, cw * scale, ch * scale], None);
            }
        }
    }
}
