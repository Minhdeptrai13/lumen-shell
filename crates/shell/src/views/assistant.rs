//! The Lumidedive assistant panel - horizontal Dynamic Island style.
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::rect;

pub const W_COLLAPSED: f32 = 200.0;
pub const W_EXPANDED: f32 = 680.0;

pub fn size(_st: &State, ctx: Ctx) -> (f32, f32) {
    let (w, h) = if ctx.collapsed {
        (W_COLLAPSED, 36.0)
    } else {
        (W_EXPANDED, 290.0)
    };
    (w, h)
}

pub fn draw(ui: &mut Ui) {
    let c = ui.c;
    let is_collapsed = ui.st.collapsed;
    let (w, h) = size(ui.st, ui.ctx);

    // Background rounded rectangle - dark with curved corners
    let radius = if is_collapsed { 12.0 } else { 20.0 };
    let bg_rect = rect((ui.p.area().w - w) / 2.0, (ui.p.area().h - h) / 2.0, w, h);
    ui.p.rounded_rect(bg_rect, radius, c.background);

    if is_collapsed {
        // Collapsed mode: just a ball in the middle
        let ball_size = 24.0;
        let ball_x = bg_rect.x + bg_rect.w / 2.0;
        let ball_y = bg_rect.y + bg_rect.h / 2.0;
        
        // Glowing ball with gradient effect - multiple circles
        let colors = [c.accent, c.text, c.dim];
        for (i, &color) in colors.iter().enumerate() {
            let alpha = 1.0 - (i as f32) * 0.2;
            let r = (ball_size / 2.0) * (1.0 - (i as f32) * 0.1);
            let cx = ball_x;
            let cy = ball_y;
            ui.p.circle(cx, cy, r, color);
            if i == 0 {
                // Inner highlight
                ui.p.circle(cx - 3.0, cy - 3.0, r * 0.5, c.text);
            }
        }
        
        // Bottom indicator dots
        let dot_count = 3;
        let dot_spacing = 8.0;
        let start_x = bg_rect.x + (bg_rect.w - (dot_count as f32 * dot_spacing + dot_spacing)) / 2.0;
        for i in 0..dot_count {
            let dot_x = start_x + i as f32 * (dot_spacing + 6.0);
            let dot_y = bg_rect.bottom() - 8.0;
            if i == 0 {
                ui.p.filled_circle(dot_x, dot_y, 4.0, c.accent);
            } else {
                ui.p.circle(dot_x, dot_y, 4.0, c.dim);
            }
        }
        
        // Top label
        let label_y = bg_rect.y + 12.0;
        ui.text(tr("Lumidedive"), rect(bg_rect.x + 8.0, label_y, w - 16.0, 24.0), 11.0, 400, c.text);
        
    } else {
        // Expanded mode: horizontal panel with pages
        let top_h = 36.0;
        let bottom_h = h - top_h - 8.0;
        
        // Top section: clock and title
        let top_rect = rect(bg_rect.x, bg_rect.y, w, top_h);
        ui.p.rounded_rect(top_rect, 12.0, c.background);
        
        // Clock on top-right
        let clock_y = top_rect.y + (top_h - 20.0) / 2.0;
        let clock_x = bg_rect.right() - 80.0;
        let clock_rect = rect(clock_x, clock_y, 60.0, 20.0);
        ui.text(tr("14:30"), clock_rect, 11.0, 400, c.text);
        
        // Title
        let title_y = top_rect.y + 8.0;
        ui.text(tr("Lumidedive"), rect(bg_rect.x + 8.0, title_y, w - 88.0, 24.0), 14.0, 600, c.text);
        
        // Page indicator dots at bottom
        let page_count = 3; // Music, Widgets, Todo
        let dot_h = 6.0;
        let dot_w = 6.0;
        let dot_spacing = 8.0;
        let start_x = bg_rect.x + (bg_rect.w - (page_count as f32 * dot_spacing + (page_count - 1) as f32 * dot_w)) / 2.0;
        
        let song_page = ui.st.song_page;
        for i in 0..page_count {
            let dot_x = start_x + i as f32 * dot_spacing;
            let dot_y = bg_rect.bottom() - 20.0;
            if i == song_page {
                ui.p.filled_circle(dot_x, dot_y, dot_w + 2.0, c.accent);
            } else {
                ui.p.circle(dot_x, dot_y, dot_w, c.dim);
            }
        }
        
        // Bottom section with page content
        let bottom_rect = rect(bg_rect.x, bg_rect.y + top_h, w, bottom_h);
        
        // Draw current page content based on song_page
        match song_page {
            0 => draw_music_page(ui, bottom_rect, w, c),
            1 => draw_widgets_page(ui, bottom_rect, w, c),
            2 => draw_todo_page(ui, bottom_rect, w, c),
            _ => draw_music_page(ui, bottom_rect, w, c),
        }
        
        // Expand/collapse toggle area (click on ball region)
        let toggle_y = bg_rect.y + top_h - 4.0;
        let toggle_rect = rect(bg_rect.x, toggle_y, w, 8.0);
        // Would be handled by mouse input in the UI framework
    }
}

// Music page: album art, song name, artist, progress bar, lyric buttons
fn draw_music_page(ui: &mut Ui, rect: Rect, w: f32, c: smooth_core::color::Color) {
    // Album art - square, top-left, rounded corners
    let art_size = 120.0;
    let art_x = rect.x + 16.0;
    let art_y = rect.y + 16.0;
    let art_rect = rect(art_x, art_y, art_size, art_size);
    ui.p.rounded_rect(art_rect, 8.0, c.background);
    // Simulated album art with color blocks
    let center_x = art_rect.x + art_rect.w / 2.0;
    let center_y = art_rect.y + art_rect.h / 2.0;
    for i in 0..4 {
        let offset = i as f32 * 20.0;
        let sub_rect = rect(center_x - 25.0 + offset, center_y - 25.0 + offset, 50.0, 50.0);
        let color = match i {
            0 => c.accent,
            1 => c.dim,
            2 => c.text,
            3 => smooth_core::color::Rgb(0x1f2a44).into(),
            _ => c.background,
        };
        ui.p.filled_rect(sub_rect, color);
    }
    
    // Song name - large, white, below art
    let song_y = art_rect.bottom() + 16.0;
    let song_x = rect.x + 16.0;
    let song_w = w - 32.0;
    ui.text(tr("Boys Lie"), rect(song_x, song_y, song_w, 40.0), 24.0, 600, c.text);
    
    // Artist name - gray, below song name
    let artist_y = song_y + 44.0;
    let artist_x = rect.x + 16.0;
    ui.text(tr("The Weeknd"), rect(artist_x, artist_y, song_w, 20.0), 14.0, 400, smooth_core::color::Rgb(0x7f8c8d).into());
    
    // Progress bar - long, below artist
    let progress_y = artist_y + 28.0;
    let progress_x = rect.x + 16.0;
    let progress_w = w - 32.0;
    let progress_h = 8.0;
    let progress_rect = rect(progress_x, progress_y, progress_w, progress_h);
    ui.p.rect(progress_rect, c.dim);
    // Filled portion (simulated 73%)
    let filled_w = (progress_w as f32 * 0.73).round();
    if filled_w > 0.0 {
        let filled_rect = rect(progress_x, progress_y, filled_w, progress_h);
        ui.p.filled_rect(filled_rect, c.accent);
    }
    
    // Lyric buttons row - below progress
    let buttons_y = progress_y + 16.0;
    let button_h = 28.0;
    let button_w = (w - 32.0 - 4.0 * 8.0) / 5.0; // 5 buttons with spacing
    let buttons = [
        tr("L"),
        tr("H"),
        tr("D"),
        tr("S"),
        tr("V"),
    ];
    for (i, label) in buttons.iter().enumerate() {
        let btn_x = rect.x + 16.0 + i as f32 * (button_w + 8.0);
        let btn_y = buttons_y;
        let btn_rect = rect(btn_x, btn_y, button_w, button_h);
        ui.p.rounded_rect(btn_rect, 4.0, c.background);
        ui.text(label, btn_rect.center().0 - 20.0, btn_rect.center().1, 11.0, 400, c.text);
    }
    
    // Lyrics mode toggle note
    let lyrics_y = buttons_y + button_h + 8.0;
    ui.text(tr("Bật lời: chia đôi, trái trình phát, phải lời chạy"), rect(rect.x + 16.0, lyrics_y, w - 32.0, 20.0), 11.0, 400, c.dim);
    
    // Background gradient from dark at top to dark blue at bottom
    let grad_rect = rect(rect.x, rect.y, w, rect.h);
    // Simple simulation - draw a rect with darkening towards bottom
    ui.p.rect(grad_rect, c.background);
}

// Widgets page: two cards side by side - date + weather, weekly schedule + today's tasks
fn draw_widgets_page(ui: &mut Ui, rect: Rect, w: f32, c: smooth_core::color::Color) {
    let card_h = (rect.h - 24.0) / 2.0;
    let card_w = (rect.w - 16.0) / 2.0;
    
    // Left card: date + weather
    let left_rect = rect(rect.x + 8.0, rect.y + 8.0, card_w, card_h);
    ui.p.rounded_rect(left_rect, 12.0, c.background);
    // Date
    let date_y = left_rect.y + 12.0;
    ui.text(tr("Thứ Hai, 26/1/2027"), rect(left_rect.x + 12.0, date_y, card_w - 24.0, 24.0), 12.0, 400, c.text);
    // Weather icon simulation
    let weather_x = left_rect.x + 12.0;
    let weather_y = date_y + 30.0;
    ui.p.filled_rect(rect(weather_x, weather_y, 20.0, 20.0), c.accent);
    let weather_text = rect(weather_x + 28.0, weather_y, card_w - 36.0, 20.0);
    ui.text(tr("28°"), weather_text, 12.0, 400, c.text);
    
    // Right card: weekly schedule + today's tasks
    let right_rect = rect(rect.x + 8.0 + card_w + 8.0, rect.y + 8.0, card_w, card_h);
    ui.p.rounded_rect(right_rect, 12.0, c.background);
    // Weekly schedule header
    let sched_y = right_rect.y + 12.0;
    ui.text(tr("Lịch tuần"), rect(right_rect.x + 12.0, sched_y, card_w - 24.0, 20.0), 12.0, 400, c.text);
    // Today's tasks
    let tasks_y = sched_y + 24.0;
    let tasks_x = right_rect.x + 12.0;
    // Simulated task items
    let tasks = [tr("Cuối dự án"), tr("Gỡ lỗi"), tr("Họp dự án")];
    for (i, task) in tasks.iter().enumerate() {
        let task_y = tasks_y + i as f32 * 20.0;
        let task_rect = rect(tasks_x, task_y, card_w - 24.0, 18.0);
        // Checkbox simulation
        let check_x = task_x;
        let check_y = task_y + 2.0;
        // Simulated checked box
        ui.p.rect(rect(check_x, check_y, 6.0, 6.0), c.dim);
        let task_label = rect(check_x + 10.0, task_y, card_w - 32.0, 16.0);
        ui.text(task, task_label, 11.0, 400, c.text);
    }
}

// Todo page: wider (1000x340), completed tasks count + Add/Edit button, list with circular tick, monthly calendar
fn draw_todo_page(ui: &mut Ui, rect: Rect, w: f32, c: smooth_core::color::Color) {
    // Completed tasks count + Add/Edit button area
    let top_h = 40.0;
    let top_rect = rect(rect.x, rect.y, w, top_h);
    ui.p.rounded_rect(top_rect, 12.0, c.background);
    
    // Completed count
    let count_y = top_rect.y + 12.0;
    ui.text(tr("34 việc đã hoàn thành"), rect(top_rect.x + 16.0, count_y, 150.0, 24.0), 14.0, 600, c.text);
    
    // Add/Edit button
    let add_btn_y = top_rect.y + 8.0;
    let add_btn_w = 80.0;
    let add_btn_h = 24.0;
    let add_btn_x = top_rect.right() - add_btn_w - 16.0;
    ui.p.rounded_rect(rect(add_btn_x, add_btn_y, add_btn_w, add_btn_h), 6.0, c.accent);
    ui.text(tr("Thêm/Sửa"), rect(add_btn_x, add_btn_y, add_btn_w, add_btn_h), 11.0, 400, c.text);
    
    // Task list area below
    let list_y = top_rect.bottom() + 8.0;
    let list_h = rect.h - top_h - 16.0;
    let list_rect = rect(rect.x, list_y, w, list_h);
    ui.p.rounded_rect(list_rect, 12.0, c.background);
    
    // Task list with circular ticks
    let task_items = [
        (tr("Viết code LumenShell", true), tr("Backend improvements")),
        (tr("Thiết kế giao diện", false), tr("Horizontal island")),
        (tr("Sửa lỗi font", true), tr("UTF-8 encoding")),
        (tr("Cập nhật provider", false), tr("New models")),
    ];
    
    let item_h = 36.0;
    let start_y = list_rect.y + 12.0;
    
    for (i, (task, desc)) in task_items.iter().enumerate() {
        let item_y = start_y + i as f32 * item_h;
        let item_rect = rect(list_rect.x + 12.0, item_y, w - 24.0, item_h - 4.0);
        
        // Background
        ui.p.rounded_rect(item_rect, 8.0, c.background);
        
        // Checkbox with circular tick
        let checkbox_x = item_rect.x + 8.0;
        let checkbox_y = item_rect.y + item_rect.h / 2.0 - 12.0;
        let checkbox_size = 24.0;
        ui.p.circle(checkbox_x + 12.0, checkbox_y, 12.0, c.background);
        ui.p.circle(checkbox_x + 12.0, checkbox_y, 8.0, c.accent); // tick
        
        // Task text
        let task_text_x = checkbox_x + 28.0;
        let task_text_y = item_rect.y + 12.0;
        let task_w = item_rect.w - 40.0;
        ui.text(task, rect(task_text_x, task_text_y, task_w, 20.0), 12.0, 600, c.text);
        
        // Description
        let desc_y = task_text_y + 20.0;
        let desc_w = item_rect.w - 40.0;
        ui.text(desc, rect(task_text_x, desc_y, desc_w, 16.0), 10.0, 400, c.dim);
    }
}