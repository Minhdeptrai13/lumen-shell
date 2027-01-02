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
    island_in(ui, ui.p.area());
}

fn island_in(ui: &mut Ui, a: smooth_core::Rect) {
    let (st, c) = (ui.st, ui.c);
    let active = st.assistant_busy;
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f32());
    ui.card(a);
    let copy_x = a.x + 16.0;
    ui.text("Lumidedive", rect(copy_x, a.y + 13.0, a.w - (copy_x - a.x) - 112.0, 20.0), 13.0, 650, c.text);
    let status = if active { tr("Thinking") } else { st.assistant_reply.as_deref().filter(|reply| !reply.trim().is_empty()).unwrap_or(tr("Ready")) };
    ui.text(status, rect(copy_x, a.y + 36.0, a.w - (copy_x - a.x) - 112.0, 19.0), 10.5, 400, c.dim);

    // A Siri-like flowing voice waveform, not nested circles.
    let wave_x = a.right() - 100.0;
    let wave_y = a.cy();
    for i in 0..15 {
        let phase = i as f32 * 0.47 - t * if active { 6.0 } else { 0.45 };
        let height = if active { 7.0 + (phase.sin() * 0.5 + 0.5) * 25.0 } else { 6.0 + (phase.sin() * 0.5 + 0.5) * 8.0 };
        ui.p.fill(rect(wave_x + i as f32 * 5.0, wave_y - height * 0.5, 2.5, height), 1.25, c.accent.alpha(if active { 0.86 } else { 0.58 }));
    }
    ui.p.icon(g::MIC, rect(a.right() - 22.0, a.cy() - 10.0, 18.0, 20.0), 10.0, c.dim);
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
    let mut y = (st.assistant_at.1 - h / 2.0).clamp(12.0, (area.1 - h - 12.0).max(12.0));
    let island_x = (area.0 - ISLAND_W) / 2.0;
    let overlaps_island = x < island_x + ISLAND_W && x + w > island_x && y < ISLAND_H;
    if overlaps_island {
        y = (ISLAND_H + 12.0).min((area.1 - h - 12.0).max(12.0));
    }
    rect(x, y, w, h)
}

/// Only the AI chat card intercepts clicks; task shortcuts belong to Dynamic Island.
pub fn hit_regions(st: &State, area: (f32, f32)) -> Vec<smooth_core::Rect> {
    vec![bubble(st, area)]
}

fn siri_wash(ui: &mut Ui, area: smooth_core::Rect, active: bool) {
    let palette = [rgb(0x36e4e4), rgb(0x3988ff), rgb(0x8a5cff), rgb(0xf05fcf), rgb(0xff9870), rgb(0xffd36a)];
    let alpha = if active { 0.22 } else { 0.13 };
    let depth = 48.0_f32.min(area.w.min(area.h) * 0.08);
    let across = 12;
    for i in 0..across {
        let color = palette[i * palette.len() / across].alpha(alpha);
        let clear = color.alpha(0.0);
        let left = area.w * i as f32 / across as f32;
        let right = area.w * (i + 1) as f32 / across as f32;
        let top = area.h * i as f32 / across as f32;
        let bottom = area.h * (i + 1) as f32 / across as f32;
        ui.p.fill_gradient(rect(left, 0.0, right - left + 1.0, depth), depth * 0.55, &[(0.0, color), (1.0, clear)], false);
        ui.p.fill_gradient(rect(left, area.h - depth, right - left + 1.0, depth), depth * 0.55, &[(0.0, clear), (1.0, color)], false);
        ui.p.fill_gradient(rect(0.0, top, depth, bottom - top + 1.0), depth * 0.55, &[(0.0, color), (1.0, clear)], true);
        ui.p.fill_gradient(rect(area.w - depth, top, depth, bottom - top + 1.0), depth * 0.55, &[(0.0, clear), (1.0, color)], true);
    }
}

pub fn draw(ui: &mut Ui) {
    let c = ui.c;
    let area = ui.p.area();

    // Soft, translucent color washes fade inward from the display edges.
    siri_wash(ui, area, ui.st.assistant_busy);

    // Keep the compact Alt+A pill visible while the chat is open.
    island_in(ui, rect((area.w - ISLAND_W) / 2.0, 0.0, ISLAND_W, ISLAND_H));

    let bubble = bubble(ui.st, (area.w, area.h));
    ui.card(bubble);
    let a = bubble.inset(12.0, 10.0);
    let field = rect(a.x, a.y, a.w - 80.0, 44.0);
    ui.field(field, Field::Assistant, tr("Ask Lumidedive…"), Some(g::ASSISTANT), 14.0);
    ui.icon_button(rect(a.right() - 74.0, field.y, 34.0, 44.0), g::CAMERA, if ui.st.assistant_screenshot_confirm { tr("Cancel") } else { tr("Screenshot") }, Act::AssistantObserve);
    ui.icon_button(rect(a.right() - 38.0, field.y, 38.0, 44.0), g::PLAY, tr("Send"), Act::Submit(Field::Assistant));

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

    #[test]
    fn opening_chat_near_the_top_leaves_room_for_the_assistant_island() {
        let mut st = State::new(Default::default(), smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.assistant_at = (960.0, 36.0);
        let r = bubble(&st, (1920.0, 1080.0));
        assert!(r.y >= ISLAND_H + 12.0, "{r:?}");
    }
}
