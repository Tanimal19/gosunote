/// `$key` with Cmd on macOS and Ctrl elsewhere.
macro_rules! shortcut {
    ($key:literal) => {
        if cfg!(target_os = "macos") {
            concat!("cmd-", $key)
        } else {
            concat!("ctrl-", $key)
        }
    };
}

mod autosave;
mod history;
mod input;
mod layout;
mod markdown;
mod note_list;
mod notes;
mod opacity;

use std::path::PathBuf;

use autosave::Autosave;
use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
    hotkey::{Code, HotKey, Modifiers},
};
use gpui::{
    App, AppContext, Bounds, Context, Entity, Focusable, Hsla, KeyBinding, MouseButton, Pixels,
    QuitMode, TitlebarOptions, Window, WindowBackgroundAppearance, WindowBounds, WindowHandle,
    WindowKind, WindowOptions, actions, div, hsla, point, prelude::*, px, size,
};
use gpui_platform::application;
use input::TextInput;
use note_list::{NoteList, NoteListEvent};
use opacity::Opacity;

actions!(
    gosunote,
    [
        NewNote,
        ToggleNoteList,
        IncreaseOpacity,
        DecreaseOpacity,
        Quit
    ]
);

#[cfg(target_os = "macos")]
const HOTKEY_MODS: Modifiers = Modifiers::META.union(Modifiers::SHIFT);
#[cfg(not(target_os = "macos"))]
const HOTKEY_MODS: Modifiers = Modifiers::CONTROL.union(Modifiers::SHIFT);

// Tall enough for the native close / minimize buttons, which only macOS shows.
const TITLEBAR_HEIGHT: Pixels = if cfg!(target_os = "macos") {
    px(38.)
} else {
    px(20.)
};

// The size of the native buttons on macOS 26.
const MENU_ICON_SIZE: Pixels = px(14.);

/// Between the titlebar icons and the window's edges.
const TITLEBAR_MARGIN: Pixels = px(12.);

struct Note {
    input: Entity<TextInput>,
    autosave: Entity<Autosave>,
    /// Shown over the editor while open.
    list: Option<Entity<NoteList>>,
    transparent: bool,
    opacity: Opacity,
    directory: PathBuf,
}

impl Note {
    fn new(directory: PathBuf, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| TextInput::new("Write something…", cx));
        window.focus(&input.focus_handle(cx), cx);
        let autosave = Autosave::start(directory.clone(), input.clone(), cx);
        cx.observe(&autosave, |_, _, cx| cx.notify()).detach();
        // The PopUp panel takes keyboard focus without activating the app, and macOS binds the
        // input method to the active app, so IME composition and input source switching break.
        cx.observe_window_activation(window, |_, window, cx| {
            if window.is_window_active() {
                cx.activate(true);
            }
        })
        .detach();
        Self {
            input,
            autosave,
            list: None,
            transparent: true,
            opacity: Opacity::load(&directory),
            directory,
        }
    }

    fn new_note(&mut self, _: &NewNote, window: &mut Window, cx: &mut Context<Self>) {
        self.autosave
            .update(cx, |autosave, cx| autosave.open_new(cx));
        self.close_list(window, cx);
    }

    fn toggle_list(&mut self, _: &ToggleNoteList, window: &mut Window, cx: &mut Context<Self>) {
        if self.list.is_some() {
            self.close_list(window, cx);
            return;
        }
        let entries = self.autosave.update(cx, |autosave, cx| autosave.list(cx));
        let list = cx.new(|cx| NoteList::new(entries, cx));
        cx.subscribe_in(&list, window, |this, list, event, window, cx| match event {
            NoteListEvent::Open(path) => {
                this.autosave
                    .update(cx, |autosave, cx| autosave.open(path.clone(), cx));
                this.close_list(window, cx);
            }
            NoteListEvent::Delete(path) => {
                let entries = this.autosave.update(cx, |autosave, cx| {
                    autosave.delete(path, cx);
                    autosave.list(cx)
                });
                list.update(cx, |list, cx| list.set_entries(entries, cx));
            }
            NoteListEvent::Dismiss => this.close_list(window, cx),
        })
        .detach();
        self.list = Some(list);
        self.focus(window, cx);
        cx.notify();
    }

    fn close_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.list = None;
        self.focus(window, cx);
        cx.notify();
    }

    fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        let focus_handle = match &self.list {
            Some(list) => list.focus_handle(cx),
            None => self.input.focus_handle(cx),
        };
        window.focus(&focus_handle, cx);
    }

    fn toggle_visible(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if window.is_window_active() {
            set_visible(window, cx, false);
        } else {
            set_visible(window, cx, true);
            window.activate_window();
            self.focus(window, cx);
        }
    }

    fn toggle_transparent(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.transparent = !self.transparent;
        window.set_background_appearance(background(self.transparent));
        cx.notify();
    }

    fn increase_opacity(&mut self, _: &IncreaseOpacity, _: &mut Window, cx: &mut Context<Self>) {
        self.set_opacity(self.opacity.increased(), cx);
    }

    fn decrease_opacity(&mut self, _: &DecreaseOpacity, _: &mut Window, cx: &mut Context<Self>) {
        self.set_opacity(self.opacity.decreased(), cx);
    }

    fn set_opacity(&mut self, opacity: Opacity, cx: &mut Context<Self>) {
        // On the solid background the change would not be visible.
        if !self.transparent || opacity == self.opacity {
            return;
        }
        self.opacity = opacity;
        if let Err(error) = opacity.save(&self.directory) {
            eprintln!("failed to save the opacity: {error}");
        }
        cx.notify();
    }
}

impl Render for Note {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let alpha = if self.transparent {
            self.opacity.alpha()
        } else {
            1.
        };
        let background = hsla(54. / 360., 0.98, 0.8, alpha);
        let text = hsla(0., 0., 0., 1.);
        div()
            .on_action(cx.listener(Self::new_note))
            .on_action(cx.listener(Self::toggle_list))
            .on_action(cx.listener(Self::increase_opacity))
            .on_action(cx.listener(Self::decrease_opacity))
            .size_full()
            .flex()
            .flex_col()
            .bg(background)
            .text_color(text)
            .child(
                div()
                    .flex_none()
                    .h(TITLEBAR_HEIGHT)
                    .w_full()
                    .flex()
                    .justify_end()
                    .items_center()
                    .on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move())
                    .child(
                        div()
                            .h_full()
                            .px(TITLEBAR_MARGIN)
                            .flex()
                            .items_center()
                            .cursor_pointer()
                            .child(menu_icon(text))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, window, cx| {
                                    cx.stop_propagation();
                                    this.toggle_list(&ToggleNoteList, window, cx);
                                }),
                            ),
                    ),
            )
            .child(div().flex_1().min_h_0().map(|content| match &self.list {
                Some(list) => content.child(list.clone()),
                None => content.child(self.input.clone()),
            }))
            .children(self.autosave.read(cx).error().map(|error| {
                div()
                    .flex_none()
                    .px(px(12.))
                    .py(px(4.))
                    .text_size(px(12.))
                    .bg(hsla(0., 0.7, 0.4, 1.))
                    .text_color(hsla(0., 0., 1., 1.))
                    .child(error)
            }))
    }
}

/// Drawn rather than typed as "☰", whose size depends on the font.
fn menu_icon(color: Hsla) -> impl IntoElement {
    div()
        .size(MENU_ICON_SIZE)
        .flex()
        .flex_col()
        .justify_between()
        .children((0..3).map(|_| div().w_full().h(px(2.)).rounded_full().bg(color)))
}

fn background(transparent: bool) -> WindowBackgroundAppearance {
    if transparent {
        WindowBackgroundAppearance::Transparent
    } else {
        WindowBackgroundAppearance::Opaque
    }
}

#[cfg(not(windows))]
fn set_visible(_window: &mut Window, cx: &mut App, visible: bool) {
    if visible {
        cx.activate(true);
    } else {
        cx.hide();
    }
}

/// Makes the yellow button hide the app, like the global hotkey, instead of moving the note to the
/// Dock.
#[cfg(target_os = "macos")]
fn hide_on_minimize(window: &Window) {
    use objc2::{MainThreadMarker, sel};
    use objc2_app_kit::{NSApplication, NSView, NSWindowButton};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let (RawWindowHandle::AppKit(handle), Some(main_thread)) =
        (handle.as_raw(), MainThreadMarker::new())
    else {
        return;
    };
    // SAFETY: the handle holds the window's live NSView, and this is the main thread.
    let view = unsafe { handle.ns_view.cast::<NSView>().as_ref() };
    let button = view
        .window()
        .and_then(|window| window.standardWindowButton(NSWindowButton::MiniaturizeButton));
    if let Some(button) = button {
        // SAFETY: `hide:` is an NSApplication action, and the shared application is never freed.
        unsafe {
            button.setTarget(Some(&NSApplication::sharedApplication(main_thread)));
            button.setAction(Some(sel!(hide:)));
        }
    }
}

// gpui's Windows platform leaves `App::hide` unimplemented, so toggle the HWND directly.
#[cfg(windows)]
fn set_visible(window: &mut Window, _cx: &mut App, visible: bool) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::{
        Foundation::HWND,
        UI::WindowsAndMessaging::{SW_HIDE, SW_SHOW, ShowWindow},
    };
    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    if let RawWindowHandle::Win32(handle) = handle.as_raw() {
        let cmd = if visible { SW_SHOW } else { SW_HIDE };
        unsafe {
            let _ = ShowWindow(HWND(handle.hwnd.get() as _), cmd);
        }
    }
}

fn listen_hotkeys(window: WindowHandle<Note>, cx: &mut App) -> anyhow::Result<()> {
    let manager = GlobalHotKeyManager::new()?;
    let toggle_visible = HotKey::new(Some(HOTKEY_MODS), Code::Space);
    let toggle_transparent = HotKey::new(Some(HOTKEY_MODS), Code::KeyO);
    manager.register_all(&[toggle_visible, toggle_transparent])?;

    let (tx, rx) = async_channel::unbounded();
    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        if event.state() == HotKeyState::Pressed {
            let _ = tx.send_blocking(event.id());
        }
    }));

    cx.spawn(async move |cx| {
        let _manager = manager;
        while let Ok(id) = rx.recv().await {
            let _ = window.update(cx, |note, window, cx| {
                if id == toggle_visible.id() {
                    note.toggle_visible(window, cx);
                } else if id == toggle_transparent.id() {
                    note.toggle_transparent(window, cx);
                }
            });
        }
    })
    .detach();
    Ok(())
}

fn bind_keys(cx: &mut App) {
    input::bind_keys(cx);
    note_list::bind_keys(cx);
    cx.bind_keys([
        KeyBinding::new(shortcut!("n"), NewNote, None),
        KeyBinding::new(shortcut!("p"), ToggleNoteList, None),
        KeyBinding::new(shortcut!("shift-up"), IncreaseOpacity, None),
        KeyBinding::new(shortcut!("shift-down"), DecreaseOpacity, None),
        KeyBinding::new(shortcut!("q"), Quit, None),
    ]);
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_quit_mode(QuitMode::LastWindowClosed);
        cx.on_action(|_: &Quit, cx| cx.quit());
        bind_keys(cx);

        let directory =
            notes::default_directory().expect("the user has no application data directory");
        let bounds = Bounds::centered(None, size(px(400.), px(400.)), cx);
        let opening = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: None,
                    appears_transparent: true,
                    traffic_light_position: Some(point(TITLEBAR_MARGIN, TITLEBAR_MARGIN)),
                }),
                app_owns_titlebar_drag: true,
                window_min_size: Some(size(px(160.), px(120.))),
                kind: WindowKind::PopUp,
                window_background: background(true),
                ..Default::default()
            },
            |window, cx| {
                #[cfg(target_os = "macos")]
                hide_on_minimize(window);
                cx.new(|cx| Note::new(directory, window, cx))
            },
        );
        cx.spawn(async move |cx| {
            let window = opening.await?;
            cx.update(|cx| listen_hotkeys(window, cx))
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
