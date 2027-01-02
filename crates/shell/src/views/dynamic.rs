//! A compact expanded view of the Dynamic Island, separate from the home dashboard.
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::rect;
use smooth_platform::media::Cmd;

const W: f32 = 700.0;
const H: f32 = 390.0;

pub fn size(_st: &State, ctx: Ctx) -> (f32, f32) {
    (W.min(ctx.w - 24.0), H.min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(18.0, 14.0);

    let mut head = a.cut_top(28.0);
    let close = head.cut_right(30.0);
    ui.icon_button(close.center(28.0, 28.0), g::CLOSE, tr("Close"), Act::Close);
    head.cut_right(8.0);
    let calendar = head.cut_right(34.0);
    ui.icon_button(calendar.center(30.0, 28.0), g::CALENDAR, tr("Calendar"), Act::Open(What::Calendar));
    let siri = head.cut_right(48.0);
    // Keep the assistant and greeting together in the Dynamic Island instead
    // of opening a second, detached AI pill.
    let greeting = super::bar::greeting(st);
    ui.text(&format!("Lumidedive  ·  {greeting}"), head, 13.0, 600, c.text);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f32());
    let palette = [0x36e4e4, 0x3988ff, 0x8a5cff, 0xf05fcf, 0xff9870, 0xffd36a];
    let spin = now * if st.assistant_busy { 3.8 } else { 0.45 };
    for i in 0..palette.len() {
        let angle = i as f32 * std::f32::consts::TAU / palette.len() as f32 + spin;
        let radius = if st.assistant_busy { 8.0 } else { 6.0 };
        let dot = rect(siri.cx() + angle.cos() * radius - 2.0, siri.cy() + angle.sin() * radius - 2.0, 4.0, 4.0);
        ui.p.fill(dot, 2.0, smooth_core::color::rgb(palette[i]).alpha(if st.assistant_busy { 0.95 } else { 0.62 }));
    }
    a.cut_top(10.0);

    let music = a.cut_top(58.0);
    ui.card(music);
    if let Some(track) = &st.track {
        let cover = rect(music.x + 10.0, music.y + 8.0, 42.0, 42.0);
        match &st.cover {
            Some((_, image, _)) => ui.p.image(image, cover, 8.0, 1.0),
            None => ui.picture(&IconRef::App(track.app.clone()), cover),
        }
        let text = rect(cover.right() + 12.0, music.y + 7.0, (music.w - 190.0).max(80.0), 44.0);
        ui.text(&track.title, rect(text.x, text.y, text.w, 23.0), 13.5, 600, c.text);
        ui.text(&track.artist, rect(text.x, text.y + 22.0, text.w, 18.0), 11.5, 400, c.dim);
        let x = music.right() - 130.0;
        if track.can_prev {
            ui.icon_button(rect(x, music.y + 12.0, 34.0, 34.0), g::PREV, tr("Previous"), Act::Media(Cmd::Prev));
        }
        ui.icon_button(rect(x + 40.0, music.y + 12.0, 38.0, 34.0), if track.playing { g::PAUSE } else { g::PLAY }, if track.playing { tr("Pause") } else { tr("Play") }, Act::Media(Cmd::Toggle));
        if track.can_next {
            ui.icon_button(rect(x + 84.0, music.y + 12.0, 34.0, 34.0), g::NEXT, tr("Next"), Act::Media(Cmd::Next));
        }
    } else {
        ui.p.icon(g::PLAY, rect(music.x + 12.0, music.y + 12.0, 34.0, 34.0), 16.0, c.dim);
        ui.text(tr("Music"), rect(music.x + 56.0, music.y + 5.0, music.w - 70.0, 24.0), 13.0, 600, c.text);
        ui.text(tr("Ready"), rect(music.x + 56.0, music.y + 27.0, music.w - 70.0, 20.0), 11.5, 400, c.dim);
    }
    a.cut_top(10.0);

    let controls = a.cut_top(52.0);
    let timer = rect(controls.x, controls.y, (controls.w - 10.0) * 0.48, controls.h);
    let todo = rect(timer.right() + 10.0, controls.y, controls.w - timer.w - 10.0, controls.h);
    ui.card(timer);
    ui.p.icon(g::TIMER, rect(timer.x + 10.0, timer.y + 8.0, 28.0, 30.0), 16.0, c.accent);
    if let Some(active) = &st.timer {
        ui.text(&active.shown().0, rect(timer.x + 42.0, timer.y + 7.0, 112.0, 34.0), 14.0, 600, c.text);
        let label = if active.paused.is_some() { tr("Resume") } else { tr("Pause") };
        let glyph = if active.paused.is_some() { g::PLAY } else { g::PAUSE };
        ui.icon_button(rect(timer.right() - 74.0, timer.y + 8.0, 30.0, 32.0), glyph, label, Act::TimerPause);
        ui.icon_button(rect(timer.right() - 38.0, timer.y + 8.0, 30.0, 32.0), g::CLOSE, tr("Stop"), Act::TimerStop);
    } else {
        ui.text(tr("Timer"), rect(timer.x + 42.0, timer.y + 7.0, 48.0, 34.0), 12.5, 600, c.text);
        ui.button(rect(timer.right() - 218.0, timer.y + 9.0, 62.0, 32.0), None, &format!("5 {}", tr("min")), Kind::Quiet, Act::Timer(5 * 60));
        ui.button(rect(timer.right() - 151.0, timer.y + 9.0, 62.0, 32.0), None, &format!("15 {}", tr("min")), Kind::Quiet, Act::Timer(15 * 60));
        ui.button(rect(timer.right() - 84.0, timer.y + 9.0, 76.0, 32.0), None, tr("Focus"), Kind::Primary, Act::Focus);
    }
    ui.card(todo);
    ui.field(rect(todo.x + 8.0, todo.y + 7.0, todo.w - 54.0, 38.0), Field::Todo, tr("Add to do"), Some(g::ADD), 12.0);
    ui.icon_button(rect(todo.right() - 42.0, todo.y + 8.0, 34.0, 34.0), g::PLAY, tr("Add"), Act::Submit(Field::Todo));
    a.cut_top(10.0);

    let mut notes = a.cut_top(22.0);
    let notifications = st.notes.len() + usize::from(st.toast.is_some());
    ui.text(&format!("{}  ·  {notifications}", tr("Notifications")), notes.cut_left(230.0), 12.0, 600, c.dim);
    let todo_count = st.todos.iter().filter(|item| !item.done).count();
    ui.right(&format!("{}  ·  {todo_count}", tr("To do")), notes, 12.0, 400, c.dim);
    a.cut_top(3.0);
    for note in st.toast.iter().map(|toast| &toast.note).chain(st.notes.iter()).take(2) {
        let row = a.cut_top(30.0);
        let title = if note.title.trim().is_empty() { &note.app } else { &note.title };
        ui.text(title, rect(row.x + 2.0, row.y, row.w - 48.0, row.h), 12.5, 400, c.text);
        ui.icon_button(rect(row.right() - 34.0, row.y, 30.0, 28.0), g::CLOSE, tr("Dismiss"), Act::NoteDismiss(note.id));
    }
    if notifications == 0 {
        ui.text(tr("No notifications"), a.cut_top(24.0), 11.5, 400, c.faint);
    }

    a.cut_top(7.0);
    let tools = a.cut_top(78.0);
    let gap = 7.0;
    let item_w = (tools.w - gap * 3.0) / 4.0;
    let row_h = 35.0;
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
    for (i, (icon, label, what)) in actions.into_iter().enumerate() {
        let r = rect(tools.x + (i % 4) as f32 * (item_w + gap), tools.y + (i / 4) as f32 * (row_h + 6.0), item_w, row_h);
        ui.button(r, Some(icon), label, Kind::Quiet, Act::Open(what));
    }
}
