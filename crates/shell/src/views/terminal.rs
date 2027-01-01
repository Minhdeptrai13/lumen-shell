//! A small CMD/PowerShell runner hosted inside the Lumen Shell panel.
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::rect;

const W: f32 = 760.0;
const H: f32 = 470.0;

pub fn size(ctx: Ctx) -> (f32, f32) {
    (W.min(ctx.w - 24.0), H.min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    let c = ui.c;
    let a = ui.p.area().inset(18.0, 14.0);
    let mut head = rect(a.x, a.y, a.w, 28.0);
    let close = rect(head.right() - 30.0, head.y, 28.0, 28.0);
    ui.icon_button(close, g::CLOSE, tr("Close"), Act::Close);
    head.w -= 40.0;
    let name = match ui.st.terminal_shell {
        TerminalShell::Cmd => "Command Prompt",
        TerminalShell::PowerShell => "PowerShell",
    };
    let title = if ui.st.terminal_busy { format!("{name} · working…") } else { name.to_string() };
    ui.text(&title, rect(head.x, head.y, 138.0, head.h), 14.0, 600, c.text);
    let switch_x = head.x + 144.0;
    let cmd_kind = if ui.st.terminal_shell == TerminalShell::Cmd { Kind::Primary } else { Kind::Quiet };
    let ps_kind = if ui.st.terminal_shell == TerminalShell::PowerShell { Kind::Primary } else { Kind::Quiet };
    ui.button(rect(switch_x, head.y, 54.0, head.h), None, "CMD", cmd_kind, Act::TerminalShell(TerminalShell::Cmd));
    ui.button(rect(switch_x + 58.0, head.y, 94.0, head.h), None, "PowerShell", ps_kind, Act::TerminalShell(TerminalShell::PowerShell));
    let output = rect(a.x, a.y + 38.0, a.w, a.h - 96.0);
    ui.card(output);
    let lines: Vec<_> = ui.st.terminal_output.lines().collect();
    let first = lines.len().saturating_sub(18);
    let visible = lines[first..].join("\n");
    if visible.is_empty() {
        ui.text("Type a command below. Choose CMD or PowerShell above.", output.inset(14.0, 12.0), 12.0, 400, c.dim);
    } else {
        ui.para(&visible, output.inset(12.0, 10.0), 12.0, c.text);
    }
    let field = rect(a.x, output.bottom() + 10.0, a.w - 50.0, 42.0);
    ui.field(field, Field::Terminal, "Enter command…", Some(g::CODE), 13.0);
    ui.icon_button(rect(a.right() - 42.0, field.y, 42.0, 42.0), g::PLAY, tr("Run"), Act::Submit(Field::Terminal));
}
