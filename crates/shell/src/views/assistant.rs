//! A compact, text-first Lumidedive bubble with a Siri-inspired orb.
use crate::state::*;
use crate::ui::*;
use smooth_core::color::rgb;
use smooth_core::i18n::tr;
use smooth_core::rect;

const W: f32 = 720.0;

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let h: f32 = if st.assistant_reply.is_some() { 310.0 } else { 174.0 };
    (W.min(ctx.w - 32.0), h.min(ctx.h - 32.0))
}

pub fn draw(ui: &mut Ui) {
    let c = ui.c;
    let mut a = ui.p.area().inset(20.0, 16.0);
    let top = a.cut_top(58.0);
    let orb = rect(top.x + 2.0, top.cy() - 20.0, 40.0, 40.0);

    // Soft multicolour glow, kept still while idle.
    ui.p.circle(orb.cx(), orb.cy(), 25.0, rgb(0x8a5cff).alpha(0.18));
    ui.p.circle(orb.cx() - 6.0, orb.cy() + 2.0, 14.0, rgb(0x45d9ff).alpha(0.88));
    ui.p.circle(orb.cx() + 5.0, orb.cy() - 3.0, 14.0, rgb(0xe879ff).alpha(0.84));
    ui.p.circle(orb.cx(), orb.cy() + 5.0, 10.0, rgb(0x6086ff).alpha(0.92));

    let close = rect(a.right() - 32.0, top.y + 6.0, 30.0, 30.0);
    ui.icon_button(close, g::CLOSE, tr("Close"), Act::Close);
    ui.text(tr("Lumidedive"), rect(orb.right() + 12.0, top.y + 1.0, a.w - 100.0, 24.0), 16.0, 650, c.text);
    let status = if ui.st.assistant_busy { tr("Thinking") } else { tr("Ready") };
    ui.text(status, rect(orb.right() + 12.0, top.y + 27.0, a.w - 100.0, 18.0), 11.5, 400, c.dim);

    let field_y = top.bottom() + 2.0;
    let field = rect(a.x, field_y, a.w - 48.0, 42.0);
    ui.field(field, Field::Assistant, tr("Ask Lumidedive…"), Some(g::ASSISTANT), 14.0);
    ui.icon_button(rect(a.right() - 42.0, field.y, 42.0, 42.0), g::PLAY, tr("Send"), Act::Submit(Field::Assistant));

    let chip_y = field.bottom() + 8.0;
    ui.button(rect(a.x, chip_y, 112.0, 28.0), None, tr("Translate"), Kind::Quiet, Act::AssistantPrompt("Dịch: ".into()));
    ui.button(rect(a.x + 120.0, chip_y, 96.0, 28.0), None, tr("Search"), Kind::Quiet, Act::AssistantPrompt("Tìm kiếm: ".into()));

    if let Some(reply) = &ui.st.assistant_reply {
        let answer = rect(a.x, chip_y + 40.0, a.w, (a.bottom() - chip_y - 40.0).max(36.0));
        ui.para(reply, answer, 13.0, c.text);
    }
}
