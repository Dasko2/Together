use mod_api::{self, Hooks};

#[derive(Default)]
struct TogetherMod;

#[mod_api::sunrise_mod]
impl Hooks for TogetherMod {
    // Les hooks vides ou init si existants dans Hooks
}
