use mod_api::{
    Hooks, Registrar, RegistrationContext, ClientHost, DrawContext, ScreenContext,
    Key, KeyAction, Modifiers, KeyRegistration, KeyConflictContext
};

#[derive(Default)]
struct TogetherMod {
    // Salviamo il riferimento al mapping del tasto per usarlo in seguito
    menu_key: Option<mod_api::ModKeyMappingRef>,
}

#[mod_api::sunrise_mod]
impl Hooks for TogetherMod {
    fn init(&mut self) {
        println!("[Together] Mod caricata! Versione Parità 26.3");
    }

    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        // Registrazione ufficiale del tasto come da documentazione (NeoForge style)
        r.register_key_mapping(
            KeyRegistration::new("open_menu", "key.keyboard.g")
                .label("Together: Open Menu")
                .category("key.categories.together")
                .context(KeyConflictContext::InGame)
        );
    }

    fn client_setup(&mut self, host: &mut dyn ClientHost) {
        // Risolviamo il mapping del tasto all'avvio del client
        self.menu_key = host.mod_key_mapping("together", "open_menu");
    }

    fn draw_screen(&mut self, ctx: &mut DrawContext, screen: &dyn ScreenContext) {
        // Logo HUD (Stile Lunar) in basso a destra
        if screen.is_menu() || screen.is_inventory() {
            let size = 32.0;
            let pad = 10.0;
            ctx.draw_texture(
                "together:textures/gui/logo_small.png",
                ctx.width() - size - pad,
                ctx.height() - size - pad,
                size,
                size
            );
        }
    }

    fn input_key(&mut self, key: Key, _layout_key: Key, _raw: i32, action: KeyAction, _mods: Modifiers) {
        // Gestione dell'input tramite il sistema ufficiale (input_key v2)
        if action == KeyAction::Press {
            // Se abbiamo il riferimento al tasto, potremmo controllare il bind corrente
            // Per ora semplifichiamo controllando se è il tasto G fisico come fallback o il bind risolto
            if key == Key::G {
                 println!("[Together] Apertura menu...");
                 // Qui andrà l'apertura della UI nativa
            }
        }
    }
}
