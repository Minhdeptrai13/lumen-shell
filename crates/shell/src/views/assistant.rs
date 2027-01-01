//! The Lumidedive assistant panel.
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::rect;

pub const W: f32 = 440.0;

pub fn size(_st: &State, ctx: Ctx) -> (f32, f32) {
    let h = if ctx.h > 700.0 { 520.0 } else { (ctx.h - 40.0).max(320.0) };
    (W.min(ctx.w - 24.0), h)
}

pub fn draw(ui: &mut Ui) {
    let c = ui.c;
    let mut a = ui.p.area().inset(16.0, 16.0);
    let mut head = a.cut_top(42.0);
    ui.p.icon(g::ASSISTANT, head.cut_left(28.0).center(20.0, 20.0), 18.0, c.accent);
    head.cut_left(8.0);
    let close = head.cut_right(34.0);
    ui.icon_button(close.center(32.0, 32.0), g::CLOSE, tr("Close"), Act::Close);
    head.cut_right(8.0);
    ui.text(tr("Lumidedive"), head, 18.0, 600, c.text);

    let status = match ui.st.cfg.assistant.voice {
        true => tr("Ready · voice opt-in"),
        false => tr("Ready"),
    };
    ui.text(status, rect(a.x, a.bottom() - 76.0, a.w, 18.0), 11.5, 400, c.dim);

    let field = rect(a.x, a.bottom() - 48.0, a.w - 46.0, 36.0);
    ui.field(field, Field::Assistant, tr("Ask Lumidedive…"), Some(g::ASSISTANT), 13.0);
    ui.icon_button(rect(a.right() - 40.0, field.y, 36.0, 36.0), g::PLAY, tr("Send"), Act::Submit(Field::Assistant));

    let chat = rect(a.x, a.y + 50.0, a.w, a.h - 126.0);
    if ui.st.assistant_messages.is_empty() {
        ui.empty(chat, g::ASSISTANT, tr("Lumidedive"), tr("Choose a provider in Settings. Nothing is sent until you ask."));
    } else {
        for (n, text) in ui.st.assistant_messages.iter().enumerate() {
            let y = chat.y + n as f32 * 52.0;
            ui.para(text, rect(chat.x, y, chat.w, 48.0), 13.0, c.text);
        }
    }
}
