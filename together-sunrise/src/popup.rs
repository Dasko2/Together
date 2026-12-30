use mod_api::client::hud_layout::PoseOp;
use mod_api::{DrawContext, Text};
use crate::skin::FROM_PAUSE;

type Place = (f32, f32, f32);

const BOARD: [f32; 4] = [106.0, 81.0, 214.0, 78.0];
const BUTTON: [f32; 4] = [163.0, 131.0, 100.0, 18.0];
const NAMES: [&str; 4] = ["EMOTES", "FRIENDS", "WORLDS", "COSMETICS"];

fn inside([x, y, w, h]: [f32; 4]) -> [f32; 4] {
    [x + 1.0, y + 1.0, w - 2.0, h - 2.0]
}

pub fn on_button((ox, oy, s): Place, [mx, my]: [f32; 2]) -> bool {
    let (tx, ty) = ((mx - ox) / s, (my - oy) / s);
    let [x, y, w, h] = BUTTON;
    tx >= x && tx < x + w && ty >= y && ty < y + h
}

pub fn draw(draw: &mut dyn DrawContext, screen: [f32; 4], at: Place, page: u8, mouse: [f32; 2]) {
    draw.fill(screen, 0xD014_121F);
    let index = if page == FROM_PAUSE { 3 } else { usize::from(page - 1).min(3) };
    let wood = if on_button(at, mouse) { 0xFF8A_5A3C } else { 0xFF5A_3A2A };
    let back = if page == FROM_PAUSE { "together.popup.back" } else { "together.popup.menu" };
    let line = |key: &str| Text::translate(key, vec![]);
    let result = draw.draw_gui(&mut |c| {
        c.scope(&[PoseOp::Translate(at.0, at.1), PoseOp::Scale(at.2, at.2)], None, &mut |c| {
            c.fill(BOARD, 0xFF8A_5A3C)?;
            c.fill(inside(BOARD), 0xFF2B_2438)?;
            c.text(&Text::literal(NAMES[index]), [213.0, 91.0], 0xFFFF_D27A, true)?;
            c.text(&line("together.popup.line1"), [213.0, 105.0], 0xFFEF_E3CF, true)?;
            c.text(&line("together.popup.line2"), [213.0, 115.0], 0xFFEF_E3CF, true)?;
            c.fill(BUTTON, 0xFF8A_5A3C)?;
            c.fill(inside(BUTTON), wood)?;
            c.text(&line(back), [213.0, 136.0], 0xFFEF_E3CF, true)
        })
    });
    if let Err(e) = result {
        eprintln!("[Together] il cartello non si disegna: {e}");
    }
}
