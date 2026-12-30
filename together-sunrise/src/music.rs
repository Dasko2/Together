//! La musica del menu Together, con dissolvenza, e i suoi crediti.
use mod_api::client::hud_layout::PoseOp;
use mod_api::{ClientHost, DrawContext, SoundPlay, SoundRef, SoundSource, Text};
use std::sync::Mutex;

const CREDIT: &str = "Music by Tomomi Kato from Pixabay";
/// Quanto e' forte la canzone, da 0 a 1.
const VOLUME: f32 = 0.4;
/// La dissolvenza in tick: 60 sono 3 secondi.
const FADE: u32 = 20;

#[derive(Default)]
struct State {
    open: bool,
    /// Da fare: alzare il volume fino a VOLUME.
    raise: bool,
    song: Option<SoundRef>,
    /// Quanto e' abbassata la musica di Minecraft, da 0 a 1.
    duck: f32,
}

#[derive(Default)]
pub struct MenuMusic(Mutex<State>);
impl MenuMusic {
    /// Una volta per tick. `open`: il menu Together e' aperto.
    pub fn tick(&self, host: &dyn ClientHost, open: bool) {
        let Ok(mut s) = self.0.lock() else { return };
        if open != s.open {
            s.open = open;
            s.raise = open;
            if let (false, Some(ref song)) = (open, s.song) {
                song.fade(host, 0.0, FADE);
            }
        }
        if s.raise {
            // Riaperto mentre sfumava: la canzone risale. Altrimenti parte da capo.
            let playing = s.song.as_ref().is_some_and(|song| song.fade(host, VOLUME, FADE));
            if !playing {
                let mut play = SoundPlay::ui("together:menu").with_volume(0.01).looping(0);
                play.source = SoundSource::Master;
                s.song = host.play_local_sound(&play, 0);
                if let Some(ref song) = s.song {
                    song.fade(host, VOLUME, FADE);
                }
            }
            s.raise = false;
        }
        let step = 1.0 / FADE as f32;
        s.duck = (s.duck + if open { step } else { -step }).clamp(0.0, 1.0);
    }

    /// Abbassa la musica di Minecraft mentre suona la nostra.
    pub fn duck(&self, volume: &mut f32) {
        if let Ok(s) = self.0.lock() {
            *volume *= 1.0 - s.duck;
        }
    }
}

/// La scritta piccola in basso a sinistra.
pub fn credit(draw: &mut dyn DrawContext, [x, y, _, h]: [f32; 4]) {
    let ops = [PoseOp::Translate(x + 4.0, y + h - 8.0), PoseOp::Scale(0.5, 0.5)];
    let _ = draw.draw_gui(&mut |c| {
        c.scope(&ops, None, &mut |c| {
            c.text(&Text::literal(CREDIT), [0.0, 0.0], 0xB0FF_FFFF, true)
        })
    });
}

/// Il click dei bottoni di Minecraft.
pub fn click(host: &dyn ClientHost) {
    let _ = host.play_local_sound(&SoundPlay::ui("minecraft:ui.button.click").with_volume(0.25), 0);
}
