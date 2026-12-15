#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, ViewportCommand};
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

const BG: Color32 = Color32::from_rgba_unmultiplied_const(255, 251, 237, 220);
const TEXT: Color32 = Color32::from_rgb(20, 15, 15);
const TITLEBAR_HEIGHT: f32 = 28.0;
const SAVE_DELAY: Duration = Duration::from_millis(800);

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Gosunote")
            .with_inner_size([320.0, 400.0])
            .with_min_inner_size([200.0, 150.0])
            .with_transparent(true)
            .with_decorations(false)
            .with_always_on_top(),
        ..Default::default()
    };
    eframe::run_native("Gosunote", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

struct App {
    text: String,
    path: PathBuf,
    dirty_since: Option<Instant>,
    shown: Arc<AtomicBool>,
    _hotkeys: Option<GlobalHotKeyManager>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        load_cjk_font(&cc.egui_ctx);

        let path = note_path();
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let shown = Arc::new(AtomicBool::new(true));
        let hotkeys = register_hotkey(cc.egui_ctx.clone(), shown.clone());

        Self { text, path, dirty_since: None, shown, _hotkeys: hotkeys }
    }

    fn save(&mut self) {
        if let Some(dir) = self.path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        match std::fs::write(&self.path, &self.text) {
            Ok(()) => self.dirty_since = None,
            Err(e) => eprintln!("failed to save {}: {e}", self.path.display()),
        }
    }

    fn titlebar(&mut self, ui: &mut egui::Ui) {
        let rect = ui.max_rect();
        let drag = ui.interact(rect, ui.scope_id().with("drag"), egui::Sense::click_and_drag());
        if drag.drag_started() {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            if title_button(ui, "✕").on_hover_text("Close").clicked() {
                self.save();
                ui.ctx().send_viewport_cmd(ViewportCommand::Close);
            }
            if title_button(ui, "—").on_hover_text("Minimize (Ctrl+Shift+G)").clicked() {
                self.shown.store(false, Ordering::SeqCst);
                ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
            }
            if self.dirty_since.is_some() {
                ui.add_space(6.0);
                ui.weak("•");
            }
        });
    }
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        if ctx.input(|i| i.viewport().close_requested()) {
            self.save();
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S)) {
            self.save();
        }

        let frame = egui::Frame::new()
            .fill(BG)
            .corner_radius(CornerRadius::same(8));

        frame.show(ui, |ui| {
            ui.set_min_size(ui.available_size());

            egui::Panel::top("titlebar")
                .exact_size(TITLEBAR_HEIGHT)
                .frame(egui::Frame::new())
                .show_separator_line(false)
                .show(ui, |ui| self.titlebar(ui));

            egui::CentralPanel::default()
                .frame(egui::Frame::new().inner_margin(egui::Margin { left: 12, right: 12, top: 0, bottom: 12 }))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                        let edit = egui::TextEdit::multiline(&mut self.text)
                            .frame(egui::Frame::NONE)
                            .text_color(TEXT)
                            .desired_width(f32::INFINITY)
                            .desired_rows(1)
                            .min_size(ui.available_size())
                            .lock_focus(true);
                        if ui.add(edit).changed() {
                            self.dirty_since = Some(Instant::now());
                        }
                    });
                });

            // Bottom-right resize grip (the window has no OS border to resize from).
            let rect = ui.max_rect();
            let grip = egui::Rect::from_min_max(rect.max - egui::vec2(14.0, 14.0), rect.max);
            let resp = ui.interact(grip, ui.scope_id().with("resize"), egui::Sense::drag());
            if resp.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::ResizeSouthEast);
            }
            if resp.drag_started() {
                ctx.send_viewport_cmd(ViewportCommand::BeginResize(egui::ResizeDirection::SouthEast));
            }
        });

        if let Some(t) = self.dirty_since {
            let elapsed = t.elapsed();
            if elapsed >= SAVE_DELAY {
                self.save();
            } else {
                ctx.request_repaint_after(SAVE_DELAY - elapsed);
            }
        }
    }
}

fn title_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add_sized(
        [TITLEBAR_HEIGHT, TITLEBAR_HEIGHT],
        egui::Button::new(egui::RichText::new(label).color(TEXT)).frame(false),
    )
}

fn note_path() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("gosunote")
        .join("note.txt")
}

/// Ctrl+Shift+G shows or hides the note from anywhere.
fn register_hotkey(ctx: egui::Context, shown: Arc<AtomicBool>) -> Option<GlobalHotKeyManager> {
    let manager = match GlobalHotKeyManager::new() {
        Ok(m) => m,
        Err(e) => {
            eprintln!("global hotkey unavailable: {e}");
            return None;
        }
    };
    let hotkey = HotKey::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyG);
    if let Err(e) = manager.register(hotkey) {
        eprintln!("failed to register Ctrl+Shift+G: {e}");
        return None;
    }

    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        if event.id != hotkey.id() || event.state != HotKeyState::Pressed {
            return;
        }
        let show = !shown.fetch_xor(true, Ordering::SeqCst);
        if show {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
        } else {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        }
        ctx.request_repaint();
    }));

    Some(manager)
}

/// egui's built-in fonts have no CJK glyphs, so add a system font as a fallback.
fn load_cjk_font(ctx: &egui::Context) {
    const CANDIDATES: &[&str] = &[
        "C:\\Windows\\Fonts\\msjh.ttc",
        "C:\\Windows\\Fonts\\msyh.ttc",
        "/System/Library/Fonts/PingFang.ttc",
        "/System/Library/Fonts/STHeiti Medium.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
    ];
    let Some(bytes) = CANDIDATES.iter().find_map(|p| std::fs::read(p).ok()) else {
        return;
    };

    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert("cjk".into(), Arc::new(FontData::from_owned(bytes)));
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts.families.entry(family).or_default().push("cjk".into());
    }
    ctx.set_fonts(fonts);
}
