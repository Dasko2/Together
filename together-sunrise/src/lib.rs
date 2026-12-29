use mod_api::prelude::*;

struct TogetherMod;

#[mod_api::sunrise_mod]
impl Hooks for TogetherMod {
    fn init(&mut self) {
        println!("[Together] Mod caricata!");
    }

    fn register(&self, r: &mut dyn Registrar) {
        r.key_binds().register(Key::G, "Together Menu");
    }
}
