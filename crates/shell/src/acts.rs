//! Doing what was asked for.
use crate::app::{App, Tick};
use crate::jobs;
use crate::overlay::{floats, grows_from, Slot};
use crate::state::*;
use crate::surface::{Poke, STEP};
use crate::views::topic;
use crate::win;
use smooth_core::agents::Maker;
use smooth_core::config::{Island, Several, Tool, Tools};
use smooth_core::edit::TextBox;
use smooth_core::i18n::tr;
use smooth_core::layout::Seat;
use smooth_core::removal::Remove;
use smooth_core::start::{StartPins, Tile};
use smooth_core::stash::StashKind;
use smooth_core::store::{OwnEvent, Todo};
use smooth_core::toast::Click;
use smooth_core::{feeds, quickadd, rect, Rect};
use smooth_platform::{apps, audio, clipboard, desks, media, net, notify, power, stats, taskbar, tray, util, vault, wallpaper, wins};
use std::time::{Duration, Instant};
use windows::Win32::UI::Input::KeyboardAndMouse::VK_SHIFT;

fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for part in bytes.chunks(3) {
        let a = part[0] as u32;
        let b = part.get(1).copied().unwrap_or(0) as u32;
        let c = part.get(2).copied().unwrap_or(0) as u32;
        let n = (a << 16) | (b << 8) | c;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if part.len() > 1 { TABLE[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if part.len() > 2 { TABLE[(n & 63) as usize] as char } else { '=' });
    }
    out
}

fn assistant_error(error: impl ToString) -> String {
    let error = error.to_string();
    let lower = error.to_ascii_lowercase();
    if lower.contains("<!doctype html") || lower.contains("<html") || lower.contains("<head") {
        return tr("The provider returned an unreadable response").into();
    }
    if let Some(start) = error.find('{') {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&error[start..]) {
            let message = value
                .get("message")
                .and_then(serde_json::Value::as_str)
                .or_else(|| value.get("error").and_then(serde_json::Value::as_str))
                .or_else(|| value.get("error").and_then(|error| error.get("message")).and_then(serde_json::Value::as_str));
            if let Some(message) = message.filter(|message| !message.trim().is_empty()) {
                return message.chars().take(480).collect();
            }
            return tr("The provider returned an unreadable response").into();
        }
    }
    error.chars().take(480).collect()
}

/// Try the configured no-key gateway first, then a public OpenAI-compatible
/// endpoint when that exact default gateway is unavailable.
fn free_assistant_answer(endpoint: &str, model: &str, messages: &[(String, String)]) -> Result<String, String> {
    let endpoint = endpoint.trim_end_matches('/');
    let mut candidates = vec![(format!("{endpoint}/chat/completions"), model.to_string())];
    if endpoint == "https://api.kilo.ai/api/gateway/v1" {
        candidates.push(("https://text.pollinations.ai/openai".into(), "openai".into()));
    }
    let mut last_error = tr("The provider returned an unreadable response").to_string();
    for (url, model) in candidates {
        let body = smooth_core::assistant::openai_messages_body(&model, messages).map_err(|e| e.to_string())?;
        let headers = [("Content-Type", "application/json")];
        match smooth_platform::web::post(&url, &headers, body.as_bytes()) {
            Ok(bytes) => {
                let response = String::from_utf8_lossy(&bytes);
                if let Some(answer) = smooth_core::assistant::parse_response(smooth_core::assistant::Provider::LumidediveFree, &response).filter(|answer| !answer.trim().is_empty()) {
                    return Ok(answer);
                }
                last_error = tr("The provider returned an unreadable response").into();
            }
            Err(error) => last_error = assistant_error(error),
        }
    }
    Err(last_error)
}

#[cfg(test)]
fn run_terminal(cwd: &str, command: &str) -> (String, String) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let escaped_cwd = cwd.replace('\'', "''");
    let script = format!(
        "$OutputEncoding=[Console]::OutputEncoding=[System.Text.UTF8Encoding]::new($false)\nSet-Location -LiteralPath '{escaped_cwd}'\n{command}\nWrite-Output \"`n__LUMEN_CWD__=$((Get-Location).Path)\"\n"
    );
    let encoded = base64(&script.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<_>>());
    let result = std::process::Command::new(util::system(r"WindowsPowerShell\v1.0\powershell.exe"))
        .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-EncodedCommand", &encoded])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match result {
        Ok(output) => {
            let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
            text.push_str(&String::from_utf8_lossy(&output.stderr));
            let marker = "\n__LUMEN_CWD__=";
            let new_cwd = text.rfind(marker).map_or_else(
                || cwd.to_string(),
                |at| {
                    let path = text[at + marker.len()..].lines().next().unwrap_or("").trim().to_string();
                    if path.is_empty() {
                        cwd.to_string()
                    } else {
                        path
                    }
                },
            );
            if let Some(at) = text.rfind(marker) {
                text.truncate(at);
            }
            if text.len() > 16_000 {
                let cut = text.len() - 16_000;
                let mut boundary = cut;
                while !text.is_char_boundary(boundary) {
                    boundary += 1;
                }
                text.drain(..boundary);
            }
            (new_cwd, text)
        }
        Err(error) => (cwd.to_string(), format!("Could not start PowerShell: {error}\n")),
    }
}

fn run_terminal_stream(cwd: &str, command: &str, shell: TerminalShell, link: jobs::Link) -> String {
    use std::io::{BufRead, BufReader};
    use std::os::windows::process::CommandExt;
    use std::process::Stdio;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let (program, args) = match shell {
        TerminalShell::PowerShell => {
            let escaped_cwd = cwd.replace('\'', "''");
            let script = format!(
                "$OutputEncoding=[Console]::OutputEncoding=[System.Text.UTF8Encoding]::new($false)\nSet-Location -LiteralPath '{escaped_cwd}'\n{command}\nWrite-Output \"`n__LUMEN_CWD__=$((Get-Location).Path)\"\n"
            );
            let encoded = base64(&script.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<_>>());
            (util::system(r"WindowsPowerShell\v1.0\powershell.exe"), vec!["-NoLogo".to_string(), "-NoProfile".into(), "-NonInteractive".into(), "-EncodedCommand".into(), encoded])
        }
        TerminalShell::Cmd => {
            let script = format!("chcp 65001 >nul & cd /d \"{cwd}\" & {command} & echo __LUMEN_CWD__=%CD%");
            (util::system("cmd.exe"), vec!["/D".into(), "/S".into(), "/C".into(), script])
        }
    };
    let child = std::process::Command::new(program).args(args).creation_flags(CREATE_NO_WINDOW).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn();
    let mut child = match child {
        Ok(child) => child,
        Err(error) => {
            link.send(jobs::Msg::TerminalChunk(format!("Could not start {shell:?}: {error}\n")));
            return cwd.to_string();
        }
    };

    let err_link = link.clone();
    let stderr = child.stderr.take().map(|stderr| {
        std::thread::spawn(move || {
            for line in BufReader::new(stderr).lines() {
                match line {
                    Ok(line) => err_link.send(jobs::Msg::TerminalChunk(format!("{line}\n"))),
                    Err(error) => err_link.send(jobs::Msg::TerminalChunk(format!("Shell stderr: {error}\n"))),
                }
            }
        })
    });

    let mut next_cwd = cwd.to_string();
    if let Some(stdout) = child.stdout.take() {
        for line in BufReader::new(stdout).lines() {
            match line {
                Ok(line) if line.starts_with("__LUMEN_CWD__=") => {
                    let path = line["__LUMEN_CWD__=".len()..].trim();
                    if !path.is_empty() {
                        next_cwd = path.to_string();
                    }
                }
                Ok(line) => link.send(jobs::Msg::TerminalChunk(format!("{line}\n"))),
                Err(error) => link.send(jobs::Msg::TerminalChunk(format!("Shell stdout: {error}\n"))),
            }
        }
    }
    if let Err(error) = child.wait() {
        link.send(jobs::Msg::TerminalChunk(format!("Could not wait for shell: {error}\n")));
    }
    if let Some(stderr) = stderr {
        let _ = stderr.join();
    }
    next_cwd
}

/// Where an action was started.
#[derive(Clone, Copy)]
pub struct At {
    pub monitor: isize,
    pub slot: Slot,
    pub from: Rect,
    pub x: f32,
    pub y: f32,
}

/// Open an address, a file or a program, or what stands in for it. Takes a while, so call it on its own thread.
pub fn launch(tools: &Tools, target: &str) {
    vault::lend(target);
    if let Some((t, words)) = Tool::of(target, std::path::Path::new(target).is_dir()) {
        // One that is gone leaves the work to Windows again.
        if let Some(p) = tools.chosen(t).filter(|p| std::path::Path::new(p).is_file()) {
            util::run(p, &words, false);
            return;
        }
    }
    util::open(target);
}

/// Whether an entry of a menu is done at once, without a window or a panel that would want the keyboard.
fn brings_nothing(a: &Act) -> bool {
    matches!(
        a,
        Act::None
            | Act::Pin(_)
            | Act::Unpin(_)
            | Act::StartPin(..)
            | Act::ResetIcon(_)
            | Act::HideApp(_)
            | Act::CloseApp(_)
            | Act::EndTask(_)
            | Act::EndProcess(_)
            | Act::EndProgram(_)
            | Act::Set(_)
            | Act::Hush(..)
            | Act::Only(_)
            | Act::RestartExplorer
            | Act::Keyboard(_)
    )
}

impl App {
    fn send_assistant(&mut self, mut text: String, observe: bool) {
        if self.st.assistant_busy {
            return;
        }
        if observe && text.trim().is_empty() {
            text = "Describe what is visible on my screen and help with the task.".into();
        }
        if text.trim().is_empty() {
            return;
        }
        let cfg = self.st.cfg.assistant.clone();
        let provider = cfg.provider;
        if provider == smooth_core::assistant::Provider::Off {
            self.say(tr("Choose a provider in Settings"), "");
            return;
        }
        let key = if provider.needs_key() {
            match smooth_platform::cred::read(&format!("{provider:?}").to_lowercase()) {
                Ok(key) if !key.is_empty() => key,
                _ => {
                    self.say(tr("API key is missing from Credential Manager"), "");
                    return;
                }
            }
        } else {
            String::new()
        };
        self.st.assistant_messages.push(format!("Bạn: {text}"));
        self.st.drafts.insert(Field::Assistant, TextBox::default());
        self.st.assistant_busy = true;
        self.st.assistant_reply = None;
        let messages: Vec<(String, String)> = self
            .st
            .assistant_messages
            .iter()
            .filter_map(|message| {
                message
                    .strip_prefix("Bạn: ")
                    .map(|content| ("user".to_string(), content.to_string()))
                    .or_else(|| message.strip_prefix("Lumidedive: ").map(|content| ("assistant".to_string(), content.to_string())))
            })
            .collect();
        self.set_field(Some(Field::Assistant));
        self.dirty |= topic::VIEW | topic::EDIT;
        let link = self.link.clone();
        std::thread::spawn(move || {
            let result = (|| {
                let endpoint = cfg.endpoint.trim_end_matches('/');
                if endpoint.is_empty() || cfg.model.trim().is_empty() {
                    return Err(tr("Choose a model and endpoint in Settings").to_string());
                }
                let image_url = if observe {
                    let png = smooth_platform::image::screenshot_png(1440).map_err(|e| e.to_string())?;
                    Some(format!("data:image/png;base64,{}", base64(&png)))
                } else {
                    None
                };
                if provider == smooth_core::assistant::Provider::LumidediveFree && image_url.is_none() {
                    return free_assistant_answer(endpoint, &cfg.model, &messages);
                }
                let (url, headers, body) = if provider == smooth_core::assistant::Provider::Anthropic {
                    let mut headers = vec![("Content-Type", "application/json".to_string()), ("anthropic-version", "2023-06-01".to_string())];
                    if !key.is_empty() {
                        headers.push(("x-api-key", key));
                    }
                    (format!("{endpoint}/messages"), headers, smooth_core::assistant::anthropic_messages_body_with_image(&cfg.model, &messages, image_url.as_deref()).map_err(|e| e.to_string())?)
                } else {
                    let mut headers = vec![("Content-Type", "application/json".to_string())];
                    if !key.is_empty() {
                        headers.push(("Authorization", format!("Bearer {key}")));
                    }
                    let url = format!("{endpoint}/chat/completions");
                    let body = smooth_core::assistant::openai_stream_body_with_image(&cfg.model, &messages, image_url.as_deref()).map_err(|e| e.to_string())?;
                    let refs: Vec<(&str, &str)> = headers.iter().map(|(name, value)| (*name, value.as_str())).collect();
                    let mut decoder = smooth_core::assistant::SseDecoder::default();
                    let mut answer = String::new();
                    let stream_link = link.clone();
                    smooth_platform::web::post_stream(&url, &refs, body.as_bytes(), |chunk| {
                        for payload in decoder.push(chunk) {
                            if let Some(delta) = smooth_core::assistant::openai_delta(&payload) {
                                answer.push_str(&delta);
                                stream_link.send(crate::jobs::Msg::AssistantChunk(delta));
                            }
                        }
                    })
                    .map_err(assistant_error)?;
                    for payload in decoder.finish() {
                        if let Some(delta) = smooth_core::assistant::openai_delta(&payload) {
                            answer.push_str(&delta);
                            stream_link.send(crate::jobs::Msg::AssistantChunk(delta));
                        }
                    }
                    if answer.trim().is_empty() {
                        return Err(tr("The provider returned an unreadable response").to_string());
                    }
                    return Ok(answer);
                };
                let refs: Vec<(&str, &str)> = headers.iter().map(|(name, value)| (*name, value.as_str())).collect();
                let answer = smooth_platform::web::post(&url, &refs, body.as_bytes()).map_err(assistant_error)?;
                let answer = String::from_utf8(answer).map_err(|e| e.to_string())?;
                smooth_core::assistant::parse_response(provider, &answer).filter(|reply| !reply.trim().is_empty()).ok_or_else(|| tr("The provider returned an unreadable response").to_string())
            })();
            link.send(crate::jobs::Msg::AssistantAnswer(result));
        });
    }

    fn check_assistant(&mut self) {
        let cfg = self.st.cfg.assistant.clone();
        let provider = cfg.provider;
        let endpoint = cfg.endpoint.trim_end_matches('/').to_string();
        if endpoint.is_empty() || provider == smooth_core::assistant::Provider::Off {
            self.say(tr("Choose a provider and endpoint first"), "");
            return;
        }
        let key = if provider.needs_key() {
            match smooth_platform::cred::read(&format!("{provider:?}").to_lowercase()) {
                Ok(key) if !key.is_empty() => key,
                _ => {
                    self.say(tr("API key is missing from Credential Manager"), "");
                    return;
                }
            }
        } else {
            String::new()
        };
        self.say(tr("Checking connection…"), "");
        let link = self.link.clone();
        std::thread::spawn(move || {
            let result = (|| {
                let (url, headers, body) = if provider == smooth_core::assistant::Provider::Anthropic {
                    let mut headers = vec![("Content-Type", "application/json".to_string()), ("anthropic-version", "2023-06-01".to_string())];
                    if !key.is_empty() {
                        headers.push(("x-api-key", key));
                    }
                    (format!("{endpoint}/messages"), headers, smooth_core::assistant::anthropic_body(&cfg.model, "Reply with OK.").map_err(|e| e.to_string())?)
                } else {
                    let mut headers = vec![("Content-Type", "application/json".to_string())];
                    if !key.is_empty() {
                        headers.push(("Authorization", format!("Bearer {key}")));
                    }
                    (format!("{endpoint}/chat/completions"), headers, smooth_core::assistant::openai_body(&cfg.model, "Reply with OK.").map_err(|e| e.to_string())?)
                };
                if provider == smooth_core::assistant::Provider::LumidediveFree {
                    return free_assistant_answer(&endpoint, &cfg.model, &[("user".into(), "Reply with OK.".into())]).map(|_| ());
                }
                let refs: Vec<(&str, &str)> = headers.iter().map(|(name, value)| (*name, value.as_str())).collect();
                let answer = smooth_platform::web::post(&url, &refs, body.as_bytes()).map_err(assistant_error)?;
                let answer = String::from_utf8(answer).map_err(|e| format!("Invalid UTF-8 response: {e}"))?;
                smooth_core::assistant::parse_response(provider, &answer)
                    .filter(|text| !text.trim().is_empty())
                    .map(|_| ())
                    .ok_or_else(|| tr("The provider returned an unreadable response").to_string())
            })();
            link.send(crate::jobs::Msg::AssistantCheck(result));
        });
    }

    /// Switch something of the network on or off. Answers from before that do not count.
    fn switch(&mut self, c: net::Cmd) {
        self.switched += 1;
        let _ = self.to.net.send(c);
    }
    pub fn run_dialog(&mut self) {
        self.close(false);
        util::thread("run", || {
            taskbar::run_dialog();
        });
    }
    pub fn show_desktop(&mut self) {
        self.close(false);
        if !taskbar::toggle_desktop() {
            self.say(tr("Show desktop"), tr("That did not work"));
        }
    }
    /// Does something with the virtual desktops, or says that Windows did not take it.
    fn at_desks(&mut self, done: impl FnOnce() -> bool) {
        self.close(false);
        if !self.run.hands_off && !done() {
            self.say(tr("Virtual desktops"), tr("That did not work"));
        }
    }
    /// So many desktops further, but not past the last or the first one.
    pub fn next_desk(&mut self, by: isize) {
        let now = self.st.desks.shown as isize;
        let to = (now + by).clamp(0, self.st.desks.all.len() as isize - 1);
        if to != now {
            self.at_desks(|| desks::go(to - now));
        }
    }
    pub fn act(&mut self, a: Act, at: At) {
        // A menu is gone once something was chosen from it.
        let chosen = at.slot == Slot::Menu;
        if chosen {
            self.close_menu();
        }
        let done = chosen && brings_nothing(&a);
        match a {
            Act::None | Act::Slide(_) => {}
            Act::Open(What::Menu(m)) => {
                let mut point = (at.x, at.y);
                // A menu of the bar has nothing to do with the panel that is open next to it.
                if let Slot::Bar(i) = at.slot {
                    if self.panel().is_some_and(|p| grows_from(&self.st, p) != Some(i)) {
                        let was = self.screen(at.monitor).and_then(|s| s.island(i));
                        // The keyboard goes back to the same window, only later.
                        let before = self.before;
                        self.close(false);
                        self.before = before;
                        if let Some((was, is)) = was.zip(self.screen(at.monitor).and_then(|s| s.resting_island(&self.st, i))) {
                            point = crate::layout::follow_island(self.st.cfg.bar.edge, point, was, is);
                        }
                    }
                }
                self.open_menu(What::Menu(m), at.monitor, point.0, point.1)
            }
            // It must not take the keyboard from whatever the screenshot is for.
            Act::Open(What::Shot) => self.open_soft(What::Shot, at.monitor, at.from),
            Act::Open(w) => {
                let from = matches!(w, What::Windows(_)).then_some(at.from);
                self.open(w, Some(at.monitor), from)
            }
            Act::Toggle(What::Start) if self.st.cfg.search.windows_start => {
                self.close(false);
                taskbar::open_start();
            }
            Act::Toggle(w) => {
                if self.is_open(&w, at.monitor) && !self.soft {
                    self.close(true)
                } else {
                    let from = (floats(&self.st, &w) || matches!(w, What::Widget(smooth_core::config::Island::Apps))).then_some(at.from);
                    self.open(w, Some(at.monitor), from)
                }
            }
            Act::Close => self.close(true),
            // The menu has the keyboard at the moment.
            Act::Keyboard(id) => self.type_with(if self.before != 0 { self.before } else { wins::foreground() }, id),

            Act::App(id) if at.slot == Slot::Bar(Island::Apps) && self.st.cfg.bar.several == Several::Show && self.windows_of(&id, at.monitor).len() > 1 => {
                let w = What::Windows(id);
                // Those that pointing has brought stay with the first click.
                if self.is_open(&w, at.monitor) && !self.soft {
                    self.close(true)
                } else {
                    self.open(w, Some(at.monitor), Some(at.from))
                }
            }
            Act::App(id) => self.app(&id, at.monitor),
            Act::Seek(to) => {
                if let Some(t) = self.st.track.as_mut().filter(|t| t.can_seek) {
                    (t.position, t.at) = (to, Instant::now());
                    let _ = self.to.media.send(media::Cmd::Seek(to));
                    self.dirty |= topic::MEDIA;
                }
            }
            Act::Playing(id) => {
                let own: Vec<(isize, &str)> = self.st.wins.iter().filter(|w| self.st.owner.get(&w.hwnd) == Some(&id)).map(|w| (w.hwnd, w.title.as_str())).collect();
                let song = self.st.track.as_ref().map_or("", |t| &t.title);
                self.bring(&id, smooth_core::tasks::playing(song, &own, self.st.active));
            }
            Act::One(id, w) => self.turn_to(&self.st.icon_of(&id, w), &[w]),
            Act::Windows(id) => self.open(What::Windows(id), Some(at.monitor), Some(at.from)),
            Act::Launch(id) => self.launch(id, false),
            Act::Admin(id) => self.launch(id, true),
            Act::Jump(exe, args) => {
                self.expect();
                self.close(false);
                util::thread("launch", move || {
                    util::run(&exe, &args, false);
                });
            }
            Act::Document(id, file) => self.open_files(id, vec![file]),
            Act::NewWindow(id) => self.launch(id, false),
            Act::Pin(id) => {
                let mut v = self.st.pins().to_vec();
                if !v.contains(&id) {
                    v.push(id.clone());
                }
                let profile = self.st.profile(&id).cloned();
                self.set(|c| {
                    c.bar.pins = Some(v);
                    c.bar.hidden_apps.retain(|h| *h != id);
                    c.bar.profiles.extend(profile.map(|p| (id, p)));
                });
            }
            Act::Unpin(id) => {
                let mut v = self.st.pins().to_vec();
                v.retain(|p| *p != id);
                self.set(|c| c.bar.pins = Some(v));
            }
            Act::StartPin(id, on) => {
                self.arrange(|p| p.set_pin(&id, on));
            }
            Act::StartTile(Tile::App(id)) => self.launch(id, false),
            Act::StartTile(Tile::Folder(id)) => self.show_folder(Some(id)),
            Act::EditFolder(id) => {
                self.show_folder(Some(id));
                let Some(f) = self.st.start_folder() else { return };
                let mut name = TextBox::new(&f.name);
                name.select_all();
                self.st.drafts.insert(Field::FolderName, name);
                self.set_field(Some(Field::FolderName));
            }
            Act::TakePins => jobs::start_pins(&self.link),
            Act::AppFolder(name) => {
                if !self.st.open_folders.remove(&name) {
                    self.st.open_folders.insert(name);
                }
                self.dirty |= topic::VIEW;
            }
            Act::Letter(l) => self.go_to_letter(at.monitor, l, false),
            Act::Ungroup(id) => self.arrange(|p| p.ungroup(id)),
            Act::Group(app, with) => self.arrange(|p| {
                p.group(&Tile::App(app), &with, tr("New folder"));
            }),
            Act::MoveOut(id, app) => self.arrange(|p| {
                p.move_out(id, &app);
            }),
            Act::Uninstall(id) => {
                self.expect();
                self.close(false);
                if let Some(a) = self.st.app(&id).cloned() {
                    if matches!(a.remove, Remove::Package(_)) {
                        self.say(&tr("Uninstalling {}").replace("{}", &a.name), "");
                    }
                    jobs::uninstall(&self.link, a);
                }
            }
            Act::HideApp(id) => {
                let profile = self.st.profile(&id).cloned();
                self.set(|c| {
                    c.bar.hidden_apps.push(id.clone());
                    c.bar.profiles.extend(profile.map(|p| (id, p)));
                });
            }
            Act::ChooseIcon(id) => {
                self.close(false);
                jobs::choose_icon(&self.link, id);
            }
            Act::ResetIcon(id) => self.set(|c| {
                c.bar.icons.remove(&id);
            }),
            Act::CloseApp(id) => {
                for h in self.windows_of(&id, at.monitor) {
                    wins::close(h);
                }
            }
            Act::EndTask(id) => {
                let mut pids: Vec<u32> = self.st.wins.iter().filter(|w| self.st.owner.get(&w.hwnd) == Some(&id)).map(|w| w.pid).collect();
                pids.sort_unstable();
                pids.dedup();
                let failed = pids.into_iter().filter(|p| !wins::end_task(*p)).count();
                if failed > 0 {
                    self.say(tr("Windows did not allow it"), &self.st.app_name(&id));
                }
            }
            Act::EndProcess(pid) => {
                if !wins::end_task(pid) {
                    self.say(tr("Windows did not allow it"), "");
                }
            }
            Act::EndProgram(p) => {
                if !stats::end(&p) {
                    self.say(tr("Windows did not allow it"), &self.st.app_name(&p.exe));
                }
                self.later(Tick::Stats, 200);
            }
            Act::Window(h) => {
                self.close(false);
                wins::activate(h);
            }
            Act::ShowDesktop => self.show_desktop(),
            Act::Desktop(n) if n == self.st.desks.shown => self.at_desks(desks::task_view),
            Act::Desktop(n) => self.next_desk(n as isize - self.st.desks.shown as isize),
            Act::NewDesktop => self.at_desks(desks::add),
            Act::CloseDesktop => self.at_desks(desks::close),
            Act::TaskView => self.at_desks(desks::task_view),
            Act::EmptyRecycleBin => {
                self.expect();
                self.close(false);
                util::thread("empty bin", util::empty_recycle_bin);
            }
            Act::Hush(id, flash) => {
                if self.st.toast.as_ref().is_some_and(|t| self.st.sender(&t.note) == id) {
                    self.st.toast = None;
                    self.dirty |= topic::NOTES;
                }
                self.set(|c| {
                    let list = if flash { &mut c.alerts.no_flash } else { &mut c.alerts.muted };
                    if list.contains(&id) {
                        list.retain(|x| *x != id);
                    } else {
                        list.push(id);
                    }
                });
            }
            Act::Eject(n) => {
                if let Some(d) = self.st.drives.iter().find(|d| d.number == n && !self.st.ejecting.contains(&n)).cloned() {
                    self.st.ejecting.push(n);
                    self.dirty |= topic::POWER;
                    jobs::eject(&self.link, d);
                }
            }
            Act::CloseWindow(h) => self.close_window(h),

            Act::Media(c) => {
                if c == media::Cmd::Toggle {
                    // Do not wait for the player to answer.
                    if let Some(t) = &mut self.st.track {
                        (t.position, t.at, t.playing) = (t.now(), Instant::now(), !t.playing);
                        if let Some(k) = &mut self.st.keys {
                            k.hold = true;
                        }
                        self.dirty |= topic::MEDIA;
                    }
                }
                let _ = self.to.media.send(c);
            }
            Act::Timer(s) => self.timer(Timer::new(s, false)),
            Act::Focus => self.timer(Timer::new(self.st.cfg.home.focus_minutes * 60, true)),
            Act::Stopwatch => self.timer(Timer::up(Duration::ZERO)),
            Act::TimerPause => {
                if let Some(t) = &mut self.st.timer {
                    if t.paused.is_some() {
                        t.go_on();
                    } else {
                        t.paused = Some(t.left());
                    }
                }
                self.timer_changed();
            }
            Act::TimerStop => {
                self.st.timer = None;
                self.timer_changed();
            }

            Act::Join(link) => {
                if self.st.toast.as_ref().is_some_and(|t| matches!(t.to, To::Event(_))) {
                    self.dismiss(0);
                }
                self.act(Act::Url(link), at);
            }
            Act::Snooze => {
                if let Some(Toast { to: To::Timer(focus), .. }) = self.st.toast {
                    self.dismiss(0);
                    self.timer(Timer::new(5 * 60, focus));
                }
            }
            Act::Tab(t) => {
                self.set_field(None);
                self.st.tab = t;
                if self.screen(at.monitor).is_some_and(|s| crate::views::crowded_out(&self.st, s.ctx)) {
                    self.st.month = false;
                }
                self.dirty |= topic::VIEW;
            }
            Act::Only(key) => {
                self.st.only = key;
                self.dirty |= topic::VIEW;
            }
            Act::Paste(id) => self.paste(id),
            Act::StashCopy(id) => self.copy_item(id),
            Act::Words(path) => {
                self.close(true);
                jobs::words(&self.link, path);
            }
            Act::Peek => self.peek(),
            Act::Sort(s) => self.sort_clips(s),
            Act::Edit(p) => self.draw_on(p),
            Act::StashPin(id) => {
                if let Some(i) = self.st.stash.items.iter_mut().find(|i| i.id == id) {
                    i.pinned ^= true;
                }
                self.forget_pictures(vec![]);
            }
            Act::StashDelete(id) => {
                let gone = self.st.stash.remove(id);
                self.forget_pictures(gone);
            }
            Act::StashClear => {
                let gone = self.st.stash.clear();
                self.forget_pictures(gone);
            }
            Act::TodoDone(i) => {
                if let Some(t) = self.st.todos.get_mut(i) {
                    t.done ^= true;
                }
                self.todos_changed();
            }
            Act::TodoDelete(i) => {
                if i < self.st.todos.len() {
                    self.st.todos.remove(i);
                }
                self.todos_changed();
            }
            Act::Agent(id) => {
                if self.st.toast.as_ref().is_some_and(|t| t.to == To::Thread(id.clone())) {
                    self.st.toast = None;
                    self.dirty |= topic::NOTES;
                }
                let session = self.st.agents.iter().flatten().find(|a| a.id == id && a.by != Maker::T3);
                let shows = self.st.app_by(Maker::OpenCode).filter(|_| session.is_some_and(|a| a.by == Maker::OpenCode));
                if let Some(app) = shows {
                    self.act(Act::Url(smooth_platform::opencode::link(&app.name, &id)), at);
                } else if let Some(a) = session {
                    let (window, title) = (self.st.window(a).map(|w| w.hwnd), a.title.clone());
                    match window {
                        Some(h) => self.act(Act::Window(h), at),
                        None => self.say(tr("Its window was not found"), &title),
                    }
                } else if let Some(link) = smooth_platform::agents::root().and_then(|r| smooth_platform::agents::link(&r, &id)) {
                    self.act(Act::Url(link), at);
                }
            }
            Act::NoteOpen(id) => {
                let note = self.st.note(id).cloned();
                // After a while of focus: to the break that has begun, and to what came in the meantime.
                let home = self.st.toast.as_ref().is_some_and(|t| t.note.id == id && t.to == To::Timer(true));
                self.dismiss(id);
                match note {
                    _ if home => self.open(What::Home, Some(at.monitor), None),
                    Some(notify::Note { click: Some(Click::Open(l)), .. }) => self.act(Act::Url(l), at),
                    Some(notify::Note { click: Some(c @ Click::Tell(_)), aumid, app, .. }) if !aumid.is_empty() => self.hand_over(aumid, &app, c),
                    Some(n) if n.tray.as_ref().is_some_and(tray::balloon_clicked) => {
                        // Not every program listens. Then its window has to do.
                        let front = wins::foreground();
                        let there = n.tray.as_ref().is_some_and(|i| tray::owner_pid(i) == tray::window_pid(front));
                        if !n.aumid.is_empty() && !there {
                            self.unanswered = Some((self.st.sender(&n), front));
                            self.later(Tick::Answer, 1000);
                        }
                    }
                    Some(notify::Note { click: Some(c), aumid, app, .. }) if !aumid.is_empty() => self.hand_over(aumid, &app, c),
                    Some(n) if !n.aumid.is_empty() => self.show(&self.st.sender(&n)),
                    _ => {}
                }
            }
            Act::NoteDismiss(id) => self.dismiss(id),
            Act::NotesDismiss(ids) => ids.into_iter().for_each(|id| self.dismiss(id)),
            Act::Unfold(from) => {
                self.st.unfolded = Some(from).filter(|f| self.st.unfolded.as_ref() != Some(f));
                self.dirty |= topic::NOTES;
            }
            Act::NotesClear => {
                self.to.notes(notify::Cmd::Clear);
                self.st.notes.clear();
                self.st.toast = None;
                self.dirty |= topic::NOTES;
            }
            Act::CopyCode => {
                if let Some(c) = self.st.code.clone() {
                    if self.copy_code(&c.digits) {
                        self.st.code = Some(Code { copied: true, until: Instant::now() + Duration::from_millis(1800), ..c });
                        self.dirty |= topic::PILL;
                    }
                }
            }

            Act::Day(d) => {
                self.st.day = d;
                self.dirty |= topic::VIEW;
            }
            Act::Forecast(n) => {
                self.st.forecast = n;
                self.dirty |= topic::VIEW;
            }
            Act::Month => {
                // The one for a to-do may have to leave.
                self.set_field(None);
                self.st.month ^= true;
                self.dirty |= topic::VIEW;
            }
            Act::EventDelete(i) => {
                if i < self.st.own.len() {
                    self.st.own.remove(i);
                }
                self.events_changed();
            }
            Act::Field(f) => self.set_field(Some(f)),
            Act::Submit(f) => self.submit(f),
            Act::AssistantCheck => self.check_assistant(),
            Act::TerminalShell(shell) => {
                self.st.terminal_shell = shell;
                self.dirty |= topic::VIEW;
            }
            Act::AssistantObserve => {
                self.st.assistant_screenshot_confirm = !self.st.assistant_screenshot_confirm;
                self.dirty |= topic::VIEW;
            }
            Act::AssistantConfirmObserve => {
                self.st.assistant_screenshot_confirm = false;
                let text = self.st.draft(Field::Assistant).trim().to_string();
                self.send_assistant(text, true);
            }
            Act::Result(i) => {
                if let Some(h) = self.st.results.get(i).cloned() {
                    self.chose(&h);
                    self.act(h.act, at);
                }
            }

            Act::Session(s) => {
                // As in Windows, Shift with Restart leads to the recovery options.
                let shift = win::held(VK_SHIFT);
                self.close(false);
                self.save_now();
                match s {
                    Session::Lock => util::session::lock(),
                    Session::Sleep => util::session::sleep(),
                    Session::Hibernate => util::session::hibernate(),
                    Session::SignOut => util::session::sign_out(),
                    Session::Restart => util::session::restart(shift),
                    Session::ShutDown => util::session::shut_down(),
                }
            }

            Act::Wifi(on) => {
                self.st.net.wifi = Some(on);
                self.switch(net::Cmd::WifiPower(on));
                if on {
                    self.after(Tick::Rescan, 0);
                }
                self.dirty |= topic::NET;
            }
            Act::RefreshWifi => self.after(Tick::Rescan, 0),
            Act::Airplane(on) => {
                self.st.net.airplane = Some(on);
                if on {
                    for x in [&mut self.st.net.wifi, &mut self.st.net.bluetooth] {
                        *x = x.map(|_| false);
                    }
                }
                self.switch(net::Cmd::Airplane(on));
                self.dirty |= topic::NET;
            }
            Act::Hotspot(on) => {
                self.st.net.hotspot = Some(on);
                self.switch(net::Cmd::Hotspot(on));
                self.dirty |= topic::NET;
            }
            Act::Vpn(name, on) => {
                let _ = self.to.net.send(net::Cmd::Vpn(name, on));
            }
            Act::Night(on) => {
                self.st.night = Some(on);
                // Windows may miss one of two changes made at the same time.
                self.later(Tick::Night, 150);
                self.dirty |= topic::POWER;
            }
            Act::AllDark(on) => {
                self.st.all_dark = on;
                util::thread("dark mode", move || util::set_all_dark(on));
                self.dirty |= topic::POWER;
            }
            Act::Bluetooth(on) => {
                self.st.net.bluetooth = Some(on);
                self.switch(net::Cmd::BluetoothPower(on));
                self.dirty |= topic::NET;
            }
            Act::Device(id, connect) => {
                let _ = self.to.net.send(net::Cmd::Ask(id, connect));
            }
            Act::Connect(ssid, ask) => {
                (self.st.wifi_open, self.st.wifi_forget, self.st.wifi_show) = (None, None, false);
                if ask {
                    self.st.drafts.insert(Field::WifiPassword, TextBox::default());
                    self.st.wifi_ask = Some(ssid);
                    self.set_field(Some(Field::WifiPassword));
                    self.dirty |= topic::VIEW;
                } else {
                    self.st.wifi_ask = None;
                    let _ = self.to.net.send(net::Cmd::Connect(ssid, None));
                }
            }
            Act::Network(ssid) => {
                let open = (self.st.wifi_open.as_ref() != Some(&ssid)).then_some(ssid);
                self.set_field(None);
                self.forget_password();
                self.st.wifi_open = open;
                self.dirty |= topic::VIEW;
            }
            Act::Disconnect => {
                self.st.wifi_open = None;
                self.dirty |= topic::VIEW;
                let _ = self.to.net.send(net::Cmd::Disconnect);
            }
            Act::ShowPassword => {
                self.st.wifi_show ^= true;
                self.dirty |= topic::VIEW | topic::EDIT;
            }
            Act::AskForget(ssid) => {
                self.st.wifi_forget = ssid;
                self.dirty |= topic::VIEW;
            }
            Act::Forget(ssid) => {
                (self.st.wifi_open, self.st.wifi_forget) = (None, None);
                self.dirty |= topic::VIEW;
                let _ = self.to.net.send(net::Cmd::Forget(ssid));
            }
            Act::Output(id) => {
                self.st.sound.device.clone_from(&id);
                let _ = self.to.audio.send(audio::Cmd::Device(id));
                self.dirty |= topic::SOUND;
            }
            Act::Mixer => {
                self.st.mixer ^= true;
                self.dirty |= topic::SOUND;
            }
            Act::Mute => {
                self.st.sound.muted ^= true;
                let _ = self.to.audio.send(audio::Cmd::ToggleMute);
                self.dirty |= topic::SOUND;
            }
            // Shown only once it is true: somebody relies on not being heard.
            Act::Quiet(on) => {
                let _ = self.to.audio.send(audio::Cmd::MuteMicrophones(on));
            }
            Act::MuteApp(exe, on) => {
                for s in self.st.sound.sessions.iter_mut().filter(|s| s.exe == exe) {
                    s.muted = on;
                }
                let _ = self.to.audio.send(audio::Cmd::SessionMute(exe, on));
                self.dirty |= topic::SOUND;
            }
            Act::Mode(m) => {
                self.st.mode = Some(m);
                let _ = self.to.power.send(power::Pick::Mode(m));
                self.dirty |= topic::POWER;
            }
            Act::Plan(id) => {
                self.st.plans.iter_mut().for_each(|p| p.active = p.id == id);
                let _ = self.to.power.send(power::Pick::Plan(id));
                self.dirty |= topic::POWER;
            }

            Act::Tray(i) => {
                let again = self.tray_click.take().is_some_and(|(k, t)| k == i && t.elapsed() < tray::double_click_time());
                if !again {
                    self.tray_click = Some((i, Instant::now()));
                    self.later(Tick::TrayClick, tray::double_click_time().as_millis() as u64);
                }
                self.tray_icon(i, at, if again { tray::Click::Double } else { tray::Click::Left });
            }
            Act::TrayMenu(i) => self.tray_icon(i, at, tray::Click::Right),

            Act::Wallpaper(p) => {
                let (x, y) = self.screen(at.monitor).map_or((0, 0), |s| (s.m.x + s.m.w / 2, s.m.y + s.m.h / 2));
                util::thread("set wallpaper", move || {
                    wallpaper::set(&p, x, y);
                })
            }
            Act::ScreenDay(d) => {
                self.st.screen_day = d.clamp(-59, 0);
                self.dirty |= topic::VIEW | topic::SCREEN;
            }
            Act::RunDialog => self.run_dialog(),
            Act::Terminal(admin) => {
                if !admin {
                    self.open(What::Terminal, Some(at.monitor), Some(at.from));
                    return;
                }
                self.expect();
                self.close(false);
                util::thread("terminal", move || {
                    // Where Windows has no terminal of its own, there is PowerShell.
                    let own = std::env::var("LOCALAPPDATA").map(|d| d + r"\Microsoft\WindowsApps\wt.exe").ok().filter(|p| std::fs::symlink_metadata(p).is_ok());
                    util::run(&own.unwrap_or_else(|| util::system(r"WindowsPowerShell\v1.0\powershell.exe")), "", admin);
                });
            }
            Act::Url(u) => {
                self.expect();
                self.close(false);
                let shot = u.starts_with("ms-screenclip:");
                let tools = self.st.cfg.tools.clone();
                util::thread("open", move || {
                    if shot {
                        // Our own panel should not be in the picture.
                        std::thread::sleep(Duration::from_millis(350));
                    }
                    launch(&tools, &u);
                });
            }
            Act::Unlist(p) => {
                self.st.recent.retain(|r| !r.1.eq_ignore_ascii_case(&p));
                self.dirty |= topic::SEARCH;
                jobs::forget_recent(&self.link, p);
            }
            Act::Reveal(p) => {
                self.expect();
                self.close(false);
                let tools = self.st.cfg.tools.clone();
                // How to select a file is different in every program, so another one shows the folder.
                util::thread("open", move || {
                    vault::lend(&p);
                    match std::path::Path::new(&p).parent().and_then(|d| d.to_str()) {
                        Some(d) if tools.chosen(Tool::Files).is_some() => launch(&tools, d),
                        _ => util::reveal(&p),
                    }
                });
            }
            Act::Copy(t) => {
                if self.copy(&t) {
                    self.close(true);
                    self.say(tr("Copied"), &t);
                }
            }
            Act::Town(t) => {
                self.st.drafts.insert(Field::Town, TextBox::default());
                self.set_field(None);
                self.set(|c| c.weather.town = Some(t));
            }
            Act::Here => jobs::here(&self.link),
            Act::Set(f) => self.set(|c| f(c)),
            Act::Autostart(on) => {
                if let Err(e) = crate::install::set_autostart(on) {
                    self.say(tr("That did not work"), &e.message());
                }
                self.st.autostart = crate::install::autostart();
                self.dirty |= topic::VIEW;
            }
            Act::Install => {
                if let Err(e) = crate::install::begin() {
                    self.say(tr("That did not work"), &e.message());
                }
            }
            Act::ChooseTool(t) => {
                self.close(false);
                jobs::choose_tool(&self.link, t);
            }
            Act::KeepSettings => {
                self.close(false);
                jobs::keep_settings(&self.link, self.st.cfg.clone());
            }
            Act::LoadSettings => {
                self.close(false);
                jobs::load_settings(&self.link);
            }
            Act::Claude(to) => {
                let done = if to == Claude::Code { crate::install::claude_setup() } else { crate::install::claude_undo() };
                match &done {
                    Ok(()) if to == Claude::Code => self.say("Claude Code", tr("Connected. The limits appear after its next answer.")),
                    Ok(()) => {}
                    Err(e) => self.say(tr("That did not work"), e),
                }
                if done.is_ok() || to == Claude::Off {
                    self.set(|c| {
                        c.ai.claude = to != Claude::Off;
                        // Off is off: nothing is started either.
                        c.ai.ask_claude &= c.ai.claude;
                    });
                }
                self.after(Tick::Limits, 0);
                self.st.claude_ready = crate::install::claude_ready();
                self.dirty |= topic::VIEW | topic::LIMITS;
            }
            Act::LookForUpdate => self.look_for_update(),
            Act::Update => {
                if let (Some(r), false) = (self.st.update.newer().cloned(), self.st.update.busy()) {
                    self.st.update.stage = Stage::Fetching(0.0);
                    self.dirty |= topic::UPDATE;
                    crate::update::fetch(&self.link, r, self.run.trial);
                }
            }
            Act::ColorPicker => {
                self.close(false);
                crate::pick::colour(&self.link);
            }
            Act::Quit => self.quit(),
            Act::RestartExplorer => util::thread("explorer", || {
                let mut pids: Vec<u32> = taskbar::explorer_bars().into_iter().map(wins::pid).collect();
                pids.dedup();
                for p in pids {
                    wins::end(p);
                }
                // Windows usually starts it again by itself.
                std::thread::sleep(Duration::from_secs(3));
                if taskbar::explorer_bars().is_empty() {
                    util::run(&util::explorer(), "", false);
                }
            }),
        }
        if done {
            self.leave_menu();
        }
    }

    pub fn windows_of(&self, id: &str, monitor: isize) -> Vec<isize> {
        self.st.windows_on(id, monitor).iter().map(|w| w.hwnd).collect()
    }
    /// A click on an app: start it, bring it forward, put it away, or go to its next window.
    fn app(&mut self, id: &str, monitor: isize) {
        let w = self.windows_of(id, monitor);
        if w.is_empty() {
            let own = self.st.cfg.bar.by_tray.iter().any(|x| x == id);
            let icon = self.st.blinking.get(id).cloned().or_else(|| own.then(|| self.icon_behind(id)).flatten());
            return match icon {
                Some(i) if self.windows_behind(id).is_empty() => self.call_back(id, &i),
                _ => self.launch(id.to_string(), false),
            };
        }
        self.turn_to(id, &w);
    }
    /// The same for some windows, front to back, and the picture they share.
    fn turn_to(&mut self, id: &str, w: &[isize]) {
        let front = w.iter().position(|h| *h == self.st.active);
        let away = front.is_some_and(|i| wins::minimized(w[i]));
        match front.filter(|_| !away) {
            Some(i) if w.len() == 1 => {
                self.close(false);
                self.poke(id, Poke::Dip);
                wins::minimize(w[i]);
            }
            Some(_) => {
                self.close(false);
                self.poke(id, Poke::Hop(STEP));
                // The one at the very back comes next, so clicking again goes through all of them.
                wins::activate(*w.last().unwrap());
            }
            None => {
                self.close(false);
                self.poke(id, Poke::Hop(STEP));
                wins::activate(w[0]);
            }
        }
    }
    /// A click on a notification whose program finds the right place by itself, and comes to the front there.
    fn hand_over(&mut self, aumid: String, app: &str, click: Click) {
        let id = self.st.sender_of(&aumid, app);
        let front = wins::foreground();
        self.expect();
        self.close(false);
        // A window that stays where it is has to be brought. A program that is only starting would open two.
        if !self.windows_behind(&id).is_empty() {
            self.unanswered = Some((id.clone(), front));
            self.later(Tick::Answer, 1000);
        }
        let link = self.link.clone();
        util::thread("click", move || {
            if !notify::clicked(&aumid, &click) {
                link.send(crate::jobs::Msg::Unheard(id));
            }
        });
    }
    /// A click on something an app said: bring it forward. Unlike a click on its icon, this never puts it away.
    pub fn show(&mut self, id: &str) {
        match self.st.blinking.get(id).cloned() {
            Some(i) if self.windows_behind(id).is_empty() => self.call_back(id, &i),
            _ => self.bring_any(id),
        }
    }
    /// The window of it that comes first, or a new one.
    pub fn bring_any(&mut self, id: &str) {
        self.bring(id, smooth_core::tasks::to_show(&self.windows_behind(id), self.st.active));
    }
    /// Bring back a program that runs without a window: a click on its icon in the notification area. If nothing comes of
    /// it, it is started like any other.
    fn call_back(&mut self, id: &str, i: &tray::Icon) {
        let front = wins::foreground();
        self.expect();
        self.close(false);
        self.starts(id);
        let (x, y) = self.pointer();
        tray::click(i, tray::Click::Left, x, y, windows::Win32::Foundation::RECT { left: x, top: y, right: x + 1, bottom: y + 1 });
        self.unanswered = Some((id.into(), front));
        self.later(Tick::Answer, 1000);
    }
    /// The windows of whoever said something, on whatever screen they are.
    pub fn windows_behind(&self, id: &str) -> Vec<isize> {
        // A program that is not in the app list goes by its path, but its messages have the name it gives itself.
        let of = |mine: &dyn Fn(&str) -> bool| self.st.wins.iter().filter(|w| mine(&w.aumid) || self.st.owner.get(&w.hwnd).is_some_and(|o| mine(o))).map(|w| w.hwnd).collect::<Vec<_>>();
        let all = of(&|o| o == id);
        if all.is_empty() {
            // A browser does not say which of its profiles it was.
            return of(&|o| smooth_core::tasks::is_profile(o, id));
        }
        all
    }
    fn bring(&mut self, id: &str, window: Option<isize>) {
        let Some(w) = window else {
            return self.launch(id.to_string(), false);
        };
        self.close(false);
        self.poke(&self.st.icon_of(id, w), Poke::Hop(STEP));
        wins::activate(w);
    }
    fn launch(&mut self, id: String, admin: bool) {
        self.expect();
        self.close(false);
        self.starts(&id);
        let profile = self.st.profile(&id).cloned();
        util::thread("launch", move || {
            if let Some(p) = profile {
                let (program, args) = p.start();
                util::run(&program, &args, admin);
            } else {
                apps::launch(&id, admin);
            }
        });
    }
    /// Files were dropped on an app: it opens them.
    pub fn open_files(&mut self, id: String, files: Vec<String>) {
        self.expect();
        self.close(false);
        self.starts(&id);
        let exe = self.st.wins.iter().find(|w| self.st.owner.get(&w.hwnd) == Some(&id)).map(|w| w.exe.clone()).unwrap_or_default();
        let (link, name, profile) = (self.link.clone(), self.st.app_name(&id), self.st.profile(&id).cloned());
        util::thread("open", move || {
            let opened =
                if let Some((program, own)) = profile.map(|p| p.start()) { util::run(&program, &smooth_core::tasks::arguments(&own, &files), false) } else { apps::open_files(&id, &exe, &files) };
            if !opened {
                link.send(crate::jobs::Msg::NotOpened(name));
            }
        });
    }
    fn timer(&mut self, t: Timer) {
        self.st.timer = Some(t);
        self.timer_changed();
        if self.panel() == Some(&What::Start) {
            self.close(true);
        }
    }
    fn dismiss(&mut self, id: u32) {
        // Windows may have filed the message of a tray icon under a number of its own.
        let shown = self.st.toast.as_ref().map(|t| &t.note).filter(|n| n.id == 0 && id == 0);
        if let Some(filed) = shown.and_then(|c| self.st.notes.iter().find(|n| self.st.same_message(c, n))).map(|n| n.id) {
            self.to.notes(notify::Cmd::Remove(filed));
            self.st.notes.retain(|n| n.id != filed);
        }
        if id != 0 {
            self.to.notes(notify::Cmd::Remove(id));
            self.st.notes.retain(|n| n.id != id);
        }
        if let Some(Toast { to: To::Timer(_), .. }) = self.st.toast.take_if(|t| t.note.id == id) {
            audio::ring(false);
        }
        self.dirty |= topic::NOTES;
    }
    fn tray_icon(&mut self, i: usize, at: At, c: tray::Click) {
        // Keyboard users can have their pointer on an entirely different monitor.
        if let (Some(t), Some(screen)) = (self.st.tray.get(i).cloned(), self.screen(at.monitor)) {
            let mut point = (at.x, at.y);
            if screen.edge.upright() && matches!(at.slot, Slot::Bar(_)) {
                // Programs open their menus at that point, above or below it. This way it is beside the bar.
                let s = Seat { off: crate::layout::strip(&self.st), ..screen.seat(rect(at.x, at.y, 0.0, 0.0)) };
                let r = screen.edge.place((screen.ctx.w, screen.ctx.h), s);
                point = (r.x, r.y);
            }
            let (x, y, place) = screen.on_desktop(point, at.from);
            // Some programs open their menu with the left button too.
            if c == tray::Click::Right || self.shown.panel.is_none() {
                self.begin_tray_menu(screen.input, t.hwnd, tray::owner_pid(&t));
            }
            tray::click(&t, c, x, y, place);
        }
    }
    pub fn copy(&self, t: &str) -> bool {
        // Automatic checks leave the user's clipboard alone.
        if self.run.hands_off {
            return true;
        }
        clipboard::write(self.link_host(), &clipboard::Clip::Text(t.into()))
    }
    fn copy_code(&self, t: &str) -> bool {
        self.run.hands_off || clipboard::write_secret(self.link_host(), t)
    }
    /// Remember what was picked for what was typed.
    pub fn chose(&mut self, h: &Hit) {
        if let Some(what) = crate::search::habit(h) {
            let typed = self.st.draft(Field::Search).to_string();
            self.st.habits.learn(&typed, what, util::now());
            self.unsaved.habits = true;
            self.after(Tick::Save, 500);
        }
    }
    fn todos_changed(&mut self) {
        self.unsaved.todos = true;
        self.after(Tick::Save, 500);
        self.dirty |= topic::LISTS;
    }
    fn events_changed(&mut self) {
        self.unsaved.own = true;
        self.after(Tick::Save, 500);
        self.dirty |= topic::AGENDA;
    }

    /// Change what is pinned in Start. From the first change on it has pins of its own.
    pub fn arrange(&mut self, f: impl FnOnce(&mut StartPins)) {
        let mut pins = self.st.start_pins();
        f(&mut pins);
        self.set(|c| c.bar.start_pins = Some(pins));
        if self.st.start_folder.is_some() && self.st.start_folder().is_none() {
            self.show_folder(None);
        }
    }
    pub fn show_folder(&mut self, id: Option<u32>) {
        self.show_focus(None);
        self.set_field(id.is_none().then_some(Field::Search));
        self.st.start_folder = id;
        self.shown.tip = None;
        self.cancel(Tick::Tip);
        self.dirty |= topic::VIEW;
    }

    /// Enter in a field, or the button next to it.
    pub fn submit(&mut self, f: Field) {
        let text = self.st.draft(f).trim().to_string();
        let clear = |a: &mut App| {
            a.st.drafts.insert(f, TextBox::default());
            a.dirty |= topic::EDIT;
        };
        match f {
            Field::Search | Field::Filter | Field::Clips | Field::Find => {}
            Field::Assistant => {
                self.send_assistant(text, false);
            }
            Field::Terminal => {
                if text.is_empty() || self.st.terminal_busy {
                    return;
                }
                self.st.drafts.insert(Field::Terminal, TextBox::default());
                self.st.terminal_output.push_str(&format!("\n{}> {text}\n", self.st.terminal_cwd));
                self.st.terminal_busy = true;
                self.dirty |= topic::EDIT | topic::VIEW;
                let cwd = self.st.terminal_cwd.clone();
                let shell = self.st.terminal_shell;
                let link = self.link.clone();
                std::thread::spawn(move || {
                    let next_cwd = run_terminal_stream(&cwd, &text, shell, link.clone());
                    link.send(crate::jobs::Msg::TerminalOutput(next_cwd, String::new()));
                });
            }
            Field::AssistantKey => {
                let provider = format!("{:?}", self.st.cfg.assistant.provider).to_lowercase();
                let result = if text.is_empty() { smooth_platform::cred::delete(&provider) } else { smooth_platform::cred::write(&provider, &text) };
                if result.is_ok() {
                    clear(self);
                    self.set_field(None);
                    self.say(tr("API key saved securely"), "");
                } else if let Err(error) = result {
                    self.say(tr("Could not save API key"), &error.to_string());
                }
            }
            Field::FolderName => self.set_field(None),
            Field::Todo | Field::Agenda => {
                let today = self.st.today();
                // On another day's page a day has to be named only to mean a different one.
                let page = if f == Field::Agenda { self.st.day } else { today };
                let Some(e) = quickadd::parse(&text, today, page) else { return };
                let day = e.day;
                match (f, e.minutes) {
                    (Field::Todo, None) => {
                        self.st.todos.push(Todo { text: e.title, done: false, day });
                        self.todos_changed();
                    }
                    (_, m) => {
                        self.st.own.push(OwnEvent { title: e.title, start: day.at(m.unwrap_or(0)) });
                        self.events_changed();
                        if f == Field::Todo {
                            self.st.day = day;
                        }
                        self.written = Some(self.st.own.len() - 1);
                    }
                }
                clear(self);
            }
            Field::Timer => {
                if let Some(s) = quickadd::duration(&text) {
                    clear(self);
                    self.set_field(None);
                    self.timer(Timer::new(s, false));
                }
            }
            Field::WifiPassword => {
                if let Some(ssid) = self.st.wifi_ask.take() {
                    let _ = self.to.net.send(net::Cmd::Connect(ssid, Some(self.st.draft(f).to_string())));
                }
                clear(self);
                self.st.wifi_show = false;
                self.set_field(None);
                self.dirty |= topic::VIEW;
            }
            Field::Town => {
                if let Some(t) = self.st.towns.first().cloned() {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| c.weather.town = Some(t));
                }
            }
            Field::Calendar => {
                let from = text.trim().trim_matches('"').to_string();
                if let Some(url) = smooth_core::feeds::calendar(&from).or_else(|| smooth_core::feeds::calendar_file(&from)) {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| {
                        if !c.feeds.calendars.contains(&url) {
                            c.feeds.calendars.push(url)
                        }
                    });
                } else if !from.is_empty() {
                    let path = from.contains('\\') || from.starts_with("file://") || (!from.contains("://") && from.contains('/'));
                    self.say(tr(if path { "There is no such file" } else { "Only addresses that start with https:// work" }), "");
                }
            }
            Field::Limits => {
                // Explorer copies paths in quotes.
                let from = text.trim().trim_matches('"').to_string();
                if from.starts_with("http://") {
                    self.say(tr("Only addresses that start with https:// work"), "");
                } else if from.starts_with("https://") || std::path::Path::new(&from).is_file() {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| {
                        if !c.ai.sources.contains(&from) {
                            c.ai.sources.push(from)
                        }
                    });
                } else if !from.is_empty() {
                    self.say(tr("There is no such file"), &from);
                }
            }
            Field::Name | Field::Words | Field::Engine | Field::Github | Field::AssistantModel | Field::AssistantEndpoint | Field::AssistantFind => self.set_field(None),
        }
    }
    /// Fields that hold a setting take effect when they are left.
    pub fn commit_field(&mut self) {
        let Some(f) = self.st.field else { return };
        let t = self.st.draft(f).trim().to_string();
        match f {
            Field::FolderName => {
                if let Some(id) = self.st.start_folder().map(|f| f.id) {
                    self.arrange(|p| p.rename(id, &t));
                }
            }
            Field::Name => self.set(|c| c.general.name = t),
            Field::Words => self.set(|c| c.pill.words = t),
            Field::Engine => {
                let own = if t.is_empty() || t.contains("://") { t } else { format!("https://{t}") };
                self.set(|c| c.search.own = own)
            }
            Field::Github => {
                let name = feeds::github_user(&t).to_string();
                self.set(|c| c.feeds.github = name)
            }
            Field::AssistantModel => self.set(|c| c.assistant.model = t),
            Field::AssistantEndpoint => self.set(|c| c.assistant.endpoint = t),
            Field::AssistantKey if !t.is_empty() => {
                let provider = format!("{:?}", self.st.cfg.assistant.provider).to_lowercase();
                match smooth_platform::cred::write(&provider, &t) {
                    Ok(()) => {
                        self.st.drafts.insert(f, TextBox::default());
                        self.say(tr("API key saved securely"), "");
                    }
                    Err(error) => self.say(tr("Could not save API key"), &error.to_string()),
                }
            }
            _ => {}
        }
    }

    /// The colour under the pointer, and the click that takes it.
    pub fn picked(&mut self, p: Option<(smooth_core::color::Color, i32, i32, bool)>) {
        self.shown.picker = None;
        self.dirty |= topic::VIEW;
        let Some((c, x, y, taken)) = p else { return };
        let hex = c.hex();
        if taken {
            self.copy(&hex);
            // Our own copies do not come by like those of others.
            if self.st.cfg.feeds.clipboard {
                self.keep(StashKind::Text(hex.clone()));
            }
            self.say(tr("Copied"), &hex);
        } else {
            self.cursor_tip(hex, x, y);
        }
    }

    /// To-dos ticked off before today have done their duty.
    pub fn tidy(&mut self) {
        let today = self.st.today();
        self.st.todos.retain(|t| !(t.done && t.day < today));
        let old = self.st.now - 90 * 86400;
        self.st.own.retain(|e| e.start > old);
    }
}

#[cfg(test)]
mod terminal_tests {
    use super::{assistant_error, run_terminal, run_terminal_stream};
    use crate::state::TerminalShell;

    #[test]
    fn assistant_errors_do_not_show_html_documents() {
        let message = assistant_error("HTTP 404: <!DOCTYPE html><html><head>private page</head></html>");
        assert!(!message.to_ascii_lowercase().contains("<html"));
        assert!(!message.to_ascii_lowercase().contains("private page"));
    }

    #[test]
    fn assistant_errors_extract_provider_json_messages() {
        assert_eq!(assistant_error(r#"HTTP 503: {"error":"Service Unavailable","message":"Try again later"}"#), "Try again later");
    }

    #[test]
    fn embedded_terminal_runs_a_command_and_keeps_its_directory() {
        let cwd = std::env::current_dir().unwrap().to_string_lossy().into_owned();
        let (next, output) = run_terminal(&cwd, "Write-Output 'embedded terminal works'; Set-Location ..");
        assert!(output.contains("embedded terminal works"), "{output:?}");
        assert_eq!(std::path::Path::new(&next), std::path::Path::new(&cwd).parent().unwrap());
    }

    #[test]
    fn embedded_terminal_streams_output_before_the_command_finishes() {
        let cwd = std::env::current_dir().unwrap().to_string_lossy().into_owned();
        let (link, rx) = crate::jobs::Link::new(0);
        let worker =
            std::thread::spawn(move || run_terminal_stream(&cwd, "Write-Output 'first log line'; Start-Sleep -Milliseconds 350; Write-Output 'second log line'", TerminalShell::PowerShell, link));
        let mut received = String::new();
        while !received.contains("first log line") {
            if let crate::jobs::Msg::TerminalChunk(line) = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap() {
                received.push_str(&line);
            }
        }
        assert!(!worker.is_finished(), "the first line should arrive before the command finishes");
        while !received.contains("second log line") {
            if let crate::jobs::Msg::TerminalChunk(line) = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap() {
                received.push_str(&line);
            }
        }
        worker.join().unwrap();
    }

    #[test]
    fn embedded_terminal_can_run_cmd() {
        let cwd = std::env::current_dir().unwrap().to_string_lossy().into_owned();
        let (link, rx) = crate::jobs::Link::new(0);
        let worker = std::thread::spawn(move || run_terminal_stream(&cwd, "echo CMD runner works", TerminalShell::Cmd, link));
        let mut output = String::new();
        while !output.contains("CMD runner works") {
            if let crate::jobs::Msg::TerminalChunk(line) = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap() {
                output.push_str(&line);
            }
        }
        worker.join().unwrap();
    }
}
