//! A text-first Lumidedive notch with a flowing Siri-like colour band.
use crate::state::*;
use crate::ui::*;
use smooth_core::color::rgb;
use smooth_core::i18n::tr;
use smooth_core::rect;

const W: f32 = 520.0;

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let h: f32 = if st.assistant_reply.is_some() { 290.0 } else { 190.0 };
    (W.min(ctx.w - 24.0), h.min(ctx.h - 12.0))
}

fn flow(phase: f32) -> Vec<(f32, smooth_core::color::Color)> {
    let colours = [rgb(0x36e4e4), rgb(0x3988ff), rgb(0x8a5cff), rgb(0xf05fcf), rgb(0xff9870)];
    let mut stops: Vec<_> = colours.iter().enumerate().map(|(i, colour)| (((i as f32 / colours.len() as f32) + phase).fract(), colour.alpha(0.96))).collect();
    stops.sort_by(|a, b| a.0.total_cmp(&b.0));
    stops
}

pub fn draw(ui: &mut Ui) {
    let c = ui.c;
    let mut a = ui.p.area().inset(16.0, 10.0);
    let top = a.cut_top(42.0);
    let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |t| t.as_secs_f32());
    let phase = (time * if ui.st.assistant_busy { 0.30 } else { 0.12 }).fract();

    // A wide, horizontal notch replaces the round orb. Its colour band flows
    // continuously; it speeds up while the provider is working.
    let notch = rect(top.x, top.y + 1.0, top.w, 38.0);
    ui.p.fill(notch, 18.0, rgb(0x111219).alpha(0.98));
    let band = rect(notch.x + 14.0, notch.y + 4.0, 78.0, 30.0);
    let colours = flow(phase);
    ui.p.fill_gradient(rect(band.x, band.y + 9.0, band.w, 12.0), 6.0, &colours, true);
    // A small, soft waveform makes the notch feel alive without pretending
    // that text streaming is microphone or speech activity.
    let bars = 13;
    for i in 0..bars {
        let x = band.x + 5.0 + i as f32 * 5.6;
        let wave = (time * if ui.st.assistant_busy { 7.0 } else { 1.3 } + i as f32 * 0.73).sin().abs();
        let height = if ui.st.assistant_busy { 5.0 + wave * 17.0 } else { 4.0 + wave * 5.0 };
        let y = band.cy() - height / 2.0;
        let color = colours[i * colours.len() / bars].1;
        ui.p.fill(rect(x, y, 2.8, height), 1.4, color);
    }
    let close = rect(a.right() - 32.0, top.y + 5.0, 28.0, 28.0);
    ui.icon_button(close, g::CLOSE, tr("Close"), Act::Close);
    ui.text(tr("Lumidedive"), rect(notch.x + 102.0, top.y - 1.0, a.w - 154.0, 23.0), 15.0, 650, c.text);
    let status = if ui.st.assistant_busy { tr("Thinking") } else { tr("Ready") };
    ui.text(status, rect(notch.x + 102.0, top.y + 19.0, a.w - 154.0, 17.0), 11.0, 400, c.dim);

    let field_y = top.bottom() + 4.0;
    let field = rect(a.x, field_y, a.w - 90.0, 42.0);
    ui.field(field, Field::Assistant, tr("Ask Lumidedive…"), Some(g::ASSISTANT), 14.0);
    ui.icon_button(rect(a.right() - 82.0, field.y, 36.0, 42.0), g::CAMERA, if ui.st.assistant_screenshot_confirm { tr("Cancel") } else { tr("Screenshot") }, Act::AssistantObserve);
    ui.icon_button(rect(a.right() - 42.0, field.y, 42.0, 42.0), g::PLAY, tr("Send"), Act::Submit(Field::Assistant));

    let chip_y = field.bottom() + 8.0;
    ui.button(rect(a.x, chip_y, 112.0, 28.0), None, tr("Translate"), Kind::Quiet, Act::AssistantPrompt("Dịch: ".into()));
    ui.button(rect(a.x + 120.0, chip_y, 96.0, 28.0), None, tr("Search"), Kind::Quiet, Act::AssistantPrompt("Tìm kiếm: ".into()));

    if ui.st.assistant_screenshot_confirm {
        ui.text("A screenshot will be sent to the selected AI provider. It may be logged or used to improve services.", rect(a.x, chip_y + 34.0, a.w - 150.0, 52.0), 11.0, 400, c.dim);
        ui.button(rect(a.right() - 140.0, chip_y + 40.0, 140.0, 34.0), None, tr("Send"), Kind::Primary, Act::AssistantConfirmObserve);
    } else if let Some(reply) = &ui.st.assistant_reply {
        let answer = rect(a.x, chip_y + 36.0, a.w, (a.bottom() - chip_y - 36.0).max(36.0));
        ui.para(reply, answer, 13.0, c.text);
    }
}
