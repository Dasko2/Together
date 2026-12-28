use sunrise_mod_api::prelude::*;

struct TogetherMod;

#[sunrise_mod]
impl Hooks for TogetherMod {
    fn init(&mut self) {
        println!("Together Mod (Sunrise) initialized successfully!");
    }
}
