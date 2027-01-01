//! A floating Lumidedive input bubble with a Siri-inspired moving edge glow.
use crate::state::*;
use crate::ui::*;
use smooth_core::color::rgb;
use smooth_core::i18n::tr;
use smooth_core::rect;

const ISLAND_W: f32 = 390.0;
const ISLAND_H: f32 = 72.0;

pub fn island_size(ctx: Ctx) -> (f32, f32) {
    (ISLAND_W.min(ctx.w - 24.0), ISLAND_H.min(ctx.h - 24.0))
}

/// The small AI-only status pill shown by Alt+A; the regular Dynamic Island
/// remains its own, separate panel.
pub fn island_draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let a = ui.p.area();
    let active = st.assistant_busy;
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f32());
    let orb = rect(a.x + 12.0, a.cy() - 23.0, 46.0, 46.0);
    ui.card(a);

    let pulse = if active { 1.0 + (t * 4.2).sin() * 0.08 } else { 1.0 };
    for i in (0..4).rev() {
        let phase = t * if active { 2.4 } else { 0.25 } + i as f32 * 0.9;
        let radius = (7.0 + i as f32 * 4.5) * pulse;
        ui.p.circle(orb.cx() + phase.cos() * i as f32 * 1.2, orb.cy() + phase.sin() * i as f32 * 1.2, radius, c.accent.alpha(0.06 + (3 - i) as f32 * 0.045));
    }
    ui.p.circle(orb.cx(), orb.cy(), 5.0, c.text.alpha(0.92));

    let copy_x = orb.right() + 12.0;
    ui.text("Lumidedive", rect(copy_x, a.y + 13.0, a.w - (copy_x - a.x) - 42.0, 20.0), 13.0, 650, c.text);
    let status = if active { tr("Thinking") } else { st.assistant_reply.as_deref().filter(|reply| !reply.trim().is_empty()).unwrap_or(tr("Ready")) };
    ui.text(status, rect(copy_x, a.y + 36.0, a.w - (copy_x - a.x) - 42.0, 19.0), 10.5, 400, c.dim);

    let wave_x = a.right() - 92.0;
    let wave_y = a.cy();
    for i in 0..11 {
        let phase = t * if active { 7.0 } else { 0.0 } + i as f32 * 0.78;
        let height = if active { 5.0 + phase.sin().abs() * 16.0 } else { [5.0, 8.0, 5.0, 11.0, 6.0, 9.0, 4.0, 10.0, 6.0, 8.0, 5.0][i] };
        ui.p.fill(rect(wave_x + i as f32 * 7.0, wave_y - height / 2.0, 3.0, height), 1.5, c.accent.alpha(if active { 0.82 } else { 0.48 }));
    }
    ui.p.icon(g::MIC, rect(a.right() - 26.0, a.cy() - 11.0, 20.0, 22.0), 11.0, c.dim);
}

pub fn size(_: &State, ctx: Ctx) -> (f32, f32) {
    (ctx.w, ctx.h)
}

/// The input/reply glass inside the transparent, screen-sized edge-light layer.
pub fn bubble(st: &State, area: (f32, f32)) -> smooth_core::Rect {
    let h = if st.assistant_screenshot_confirm {
        158.0
    } else if st.assistant_reply.is_some() || st.assistant_busy {
        226.0
    } else {
        66.0
    };
    let w = 400.0_f32.min(area.0 - 24.0);
    let x = (st.assistant_at.0 - w / 2.0).clamp(12.0, (area.0 - w - 12.0).max(12.0));
    let feature_top = features(area).0.y;
    let y = (st.assistant_at.1 - h / 2.0).clamp(12.0, (feature_top - h - 18.0).max(12.0));
    rect(x, y, w, h)
}

/// Bottom quick-action dock shown only after the user opens the chat.
pub fn features(area: (f32, f32)) -> (smooth_core::Rect, Vec<smooth_core::Rect>) {
    let w = 680.0_f32.min(area.0 - 32.0).max(0.0);
    let h = 132.0_f32.min(area.1 - 24.0).max(0.0);
    let panel = rect((area.0 - w) / 2.0, (area.1 - h - 18.0).max(8.0), w, h);
    let gap = 8.0;
    let cell_w = ((w - 24.0 - gap * 3.0) / 4.0).max(0.0);
    let cell_h = 42.0_f32.min((h - 47.0) / 2.0).max(0.0);
    let buttons = (0..8).map(|i| rect(panel.x + 12.0 + (i % 4) as f32 * (cell_w + gap), panel.y + 32.0 + (i / 4) as f32 * (cell_h + 6.0), cell_w, cell_h)).collect();
    (panel, buttons)
}

/// Only the input card and the actual quick-action buttons intercept clicks.
pub fn hit_regions(st: &State, area: (f32, f32)) -> Vec<smooth_core::Rect> {
    let mut regions = vec![bubble(st, area)];
    regions.extend(features(area).1);
    regions
}

fn flow(phase: f32, alpha: f32) -> Vec<(f32, smooth_core::color::Color)> {
    let colours = [rgb(0x36e4e4), rgb(0x3988ff), rgb(0x8a5cff), rgb(0xf05fcf), rgb(0xff9870)];
    let mut stops: Vec<_> = colours.iter().enumerate().map(|(i, colour)| (((i as f32 / colours.len() as f32) + phase).fract(), colour.alpha(alpha))).collect();
    stops.sort_by(|a, b| a.0.total_cmp(&b.0));
    stops
}

pub fn draw(ui: &mut Ui) {
    let c = ui.c;
    let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |t| t.as_secs_f32());
    let phase = (time * if ui.st.assistant_busy { 0.24 } else { 0.07 }).fract();
    let area = ui.p.area();
    let colors = flow(phase, if ui.st.assistant_busy { 0.62 } else { 0.36 });

    // Siri's edge light frames the display, not the chat bubble.
    let edge = if ui.st.assistant_busy { 26.0 } else { 17.0 };
    ui.p.fill_gradient(rect(0.0, 0.0, area.w, edge), edge, &colors, true);
    ui.p.fill_gradient(rect(0.0, area.h - edge, area.w, edge), edge, &colors, true);
    ui.p.fill_gradient(rect(0.0, 0.0, edge, area.h), edge, &colors, false);
    ui.p.fill_gradient(rect(area.w - edge, 0.0, edge, area.h), edge, &colors, false);

    let bubble = bubble(ui.st, (area.w, area.h));
    ui.card(bubble);
    let a = bubble.inset(12.0, 10.0);
    let field = rect(a.x, a.y, a.w - 80.0, 44.0);
    ui.field(field, Field::Assistant, tr("Ask Lumidedive…"), Some(g::ASSISTANT), 14.0);
    ui.icon_button(rect(a.right() - 74.0, field.y, 34.0, 44.0), g::CAMERA, if ui.st.assistant_screenshot_confirm { tr("Cancel") } else { tr("Screenshot") }, Act::AssistantObserve);
    ui.icon_button(rect(a.right() - 38.0, field.y, 38.0, 44.0), g::PLAY, tr("Send"), Act::Submit(Field::Assistant));

    let (dock, buttons) = features((area.w, area.h));
    ui.card(dock);
    ui.text(tr("Quick settings"), rect(dock.x + 14.0, dock.y + 8.0, dock.w - 28.0, 18.0), 10.0, 600, c.dim);
    let actions = [
        (g::QR, tr("QR code"), What::Clips),
        (g::COPY, tr("Clipboard"), What::Clips),
        (g::PLAY, tr("Music"), What::Player),
        (g::CALENDAR, tr("Calendar"), What::Calendar),
        (g::TODO, tr("To do"), What::Home),
        (g::CODE, tr("Terminal"), What::Terminal),
        (g::SETTINGS, tr("Quick settings"), What::Quick(Quick::Main)),
        (g::CAMERA, tr("Screenshot"), What::Shot),
    ];
    for (r, (icon, label, what)) in buttons.into_iter().zip(actions) {
        ui.button(r, Some(icon), label, Kind::Quiet, Act::Open(what));
    }

    if ui.st.assistant_screenshot_confirm {
        ui.text("A screenshot will be sent to the selected AI provider. It may be logged or used to improve services.", rect(a.x, field.bottom() + 8.0, a.w - 8.0, 44.0), 11.0, 400, c.dim);
        ui.button(rect(a.right() - 108.0, field.bottom() + 52.0, 108.0, 32.0), None, tr("Send"), Kind::Primary, Act::AssistantConfirmObserve);
    } else if let Some(reply) = &ui.st.assistant_reply {
        let answer = rect(a.x + 2.0, field.bottom() + 10.0, a.w - 4.0, (a.bottom() - field.bottom() - 12.0).max(36.0));
        ui.para(reply, answer, 13.0, c.text);
    } else if ui.st.assistant_busy {
        ui.text(tr("Thinking"), rect(a.x + 4.0, field.bottom() + 8.0, a.w - 8.0, 20.0), 11.0, 500, c.dim);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_input_glass_follows_the_invocation_point_and_stays_on_screen() {
        let mut st = State::new(Default::default(), smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.assistant_at = (900.0, 400.0);
        assert_eq!(bubble(&st, (1920.0, 1080.0)), rect(700.0, 367.0, 400.0, 66.0));

        st.assistant_at = (0.0, 0.0);
        let r = bubble(&st, (1920.0, 1080.0));
        assert_eq!((r.x, r.y), (12.0, 12.0));
    }
}
