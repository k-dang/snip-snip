//! Screenshot capture and annotation, available through the native tray/menu bar.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod capture;
mod clipboard;
mod cloud;
mod drag;
mod editor;
mod icon;
mod library;
mod overlay;
mod shell;
mod ui;

use gpui::{App, QuitMode};

fn main() {
    let app = gpui_platform::application().with_quit_mode(QuitMode::Explicit);
    // On macOS, "headless" only means no Dock icon or app menu; windows still
    // work. GPUI otherwise overrides the bundle's LSUIElement at launch. On
    // Windows it would stop windows from drawing.
    #[cfg(target_os = "macos")]
    let app = app.with_windowing(gpui::WindowingRequest::Headless);
    app.run(|cx: &mut App| {
        // The editor and Settings activate the app on macOS; closing its
        // last window gives focus back while leaving the shell running.
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.hide();
            }
        })
        .detach();
        if let Err(error) = shell::start(cx) {
            eprintln!("snip-snip: {error:#}");
            shell::show_startup_error(format!("{error:#}"), cx);
        }
    });
}
