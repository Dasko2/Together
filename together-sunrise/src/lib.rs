use mod_api::client::widgets::Button;
use mod_api::{
    ClientHost, ClientTickPostEvent, Hooks, KeyRegistration, Registrar, RegistrationContext,
    ScreenInitPostEvent, ScreenRenderPostEvent, Text,
};

const ID: &str = "together";
const MENU_KEY: &str = "toggle_overlay";

#[derive(Default)]
pub struct SunriseMod;

#[mod_api::sunrise_mod]
impl Hooks for SunriseMod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_key_mapping(
            KeyRegistration::new(MENU_KEY, "key.keyboard.g").label("key.together.menu"),
        );
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        let Ok(key) = host.mod_key_mapping(ID, MENU_KEY) else { return };
        if key.consume_click(host).unwrap_or(false) && host.playing() {
            host.mod_screen_open(ID);
        }
    }

    fn screen_init_post(&self, host: &dyn ClientHost, event: &mut ScreenInitPostEvent<'_>) {
        if host.mod_screen() != Some(ID) {
            return;
        }
        let [px, py, pw, ph] = event.screen.rect;
        let x = (px + pw / 2.0 - 75.0).floor();
        let y = (py + ph / 2.0 - 24.0).floor();
        event.widgets.add_button(Button::new(
            [x, y, 150.0, 20.0],
            Text::translate("together.menu.emotes", vec![]),
            |_state, _host| {},
        ));
        event.widgets.add_button(Button::new(
            [x, y + 28.0, 150.0, 20.0],
            Text::translate("gui.done", vec![]),
            |_state, host| {
                host.close_screen();
            },
        ));
    }

    fn screen_render_post(&self, _: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if !matches!(event.screen.id, "inventory" | "creative" | "paused") {
            return;
        }
        let [px, py, pw, ph] = event.screen.rect;
        let size = 16.0;
        let at = [px + pw - size - 4.0, py + ph - size - 4.0, size, size];
        event.draw.sprite_whole("together:logo_small", at, None);
    }
}
