//! Il mio nome in F5, con il logo di Together a sinistra.
use mod_api::text::TextStyle;
use mod_api::{ClientHost, EntityRef, NameTagOptions, SubmitCustomGeometryEvent, Text};

/// Il logo e' una lettera del font `together:logo`.
fn with_logo(name: String) -> Text {
    let mut style = TextStyle::default();
    style.font = Some("together:logo".into());
    Text::literal("")
        .append(Text::literal("\u{E000}").with_style(style))
        .append(Text::literal(format!(" {name}")))
}

pub fn draw(host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
    if host.camera_type().is_first_person() {
        return;
    }
    let Some(player) = host.local_player() else { return };
    if player.is_spectator(host).unwrap_or(false) {
        return;
    }
    let me = EntityRef::from(player);
    let Some(name) = me.name(host) else { return };
    let Some([x, y, z]) = me.position_at(host, event.view.partial_tick) else { return };
    let crouching = me.is_crouching(host).unwrap_or(false);
    let height = if crouching { 1.5 } else { 1.8 };
    // Da accovacciato non si vede attraverso i muri, come in Minecraft.
    let options = NameTagOptions::new(!crouching, true, 0xFF);
    let _ = event.draw.name_tag([x, y + height, z], &with_logo(name), options);
}
