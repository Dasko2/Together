use sunrise_mod_api::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Default)]
struct TogetherMod;

#[sunrise_mod]
impl Hooks for TogetherMod {
    fn init(&mut self) {
        println!("Together Mod (Sunrise) initialized successfully!");
    }
}
