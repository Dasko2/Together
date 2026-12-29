use mod_api::prelude::*;

struct TogetherMod;

#[mod_api::sunrise_mod]
impl Hooks for TogetherMod {
    fn init(&mut self) {
        println!("[Together] Mod caricata!");
    }

    // In questa versione di Sunrise, register potrebbe non avere RegistrationContext
    // o gli import del prelude sono sufficienti.
    fn register(&self, r: &mut dyn Registrar) {
        // Registrazione semplice del tasto G
        r.key_binds().register(Key::G, "Together Menu");
    }
}
