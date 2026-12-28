// LightBridge as a desktop app: a window and a tray icon around the page, with LightBridge itself
// (the `lightbridge` crate in ../daemon) running inside this program.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use lightbridge::{app, Config};
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::webview::NewWindowResponse;
use tauri::{image::Image, AppHandle, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder, WindowEvent};

/// The LightBridge running inside this app, or None when another copy already had the port.
struct Running(Option<Arc<app::App>>);

fn browse(url: &tauri::Url) {
    // shortcut: each system's own opener, given the address as one argument (no shell reads it);
    // use tauri-plugin-opener if a third system is ever added.
    if matches!(url.scheme(), "http" | "https") {
        let opener = if cfg!(target_os = "windows") { "explorer" } else { "open" };
        let _ = Command::new(opener).arg(url.as_str()).spawn();
    }
}

fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn main() {
    let window = tauri::Builder::default()
        .setup(|app| {
            // Settings and added sounds live in the person's own data folder
            // (on a Mac: ~/Library/Application Support/LightBridge); the page comes packed inside the app.
            let home = match std::env::var_os("LIGHTBRIDGE_HOME") {
                Some(home) => PathBuf::from(home),
                None => app.path().data_dir()?.join("LightBridge"),
            };
            std::fs::create_dir_all(&home)?;
            let page = app.path().resource_dir()?.join("page");
            // When the port is taken another copy is already running, and this window simply shows that one.
            let running = app::serve(home.clone(), Some(page), None).ok();
            let port = match &running {
                Some(running) => running.port,
                None => Config::load(&home.join("config.json")).map(|cfg| cfg.port).unwrap_or(8765),
            };
            if let Some(running) = running.as_ref().filter(|running| running.login_file.exists()) {
                // The login item remembers where the app was; write it again in case the app has been moved.
                let _ = running.set_autostart(true);
            }
            app.manage(Running(running));

            let url = format!("http://127.0.0.1:{port}/").parse().unwrap();
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title("LightBridge")
                // Started by the login item: stay in the tray and do not put a window in front.
                .visible(std::env::var_os("LIGHTBRIDGE_AT_LOGIN").is_none())
                // Anything that is not the LightBridge page, such as a shop link, opens in the person's browser.
                .on_new_window(|url, _| {
                    browse(&url);
                    NewWindowResponse::Deny
                })
                .on_navigation(|url| {
                    let ours = url.host_str() == Some("127.0.0.1");
                    if !ours {
                        browse(url);
                    }
                    ours
                })
                .inner_size(1280.0, 820.0)
                .min_inner_size(900.0, 600.0)
                .build()?;
            let open = MenuItem::with_id(app, "open", "Open", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            TrayIconBuilder::new()
                .icon_templated(Image::from_bytes(include_bytes!("../icons/tray.png"))?)
                .tooltip("LightBridge")
                .menu(&Menu::with_items(app, &[&open, &quit])?)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;
            Ok(())
        })
        // Closing the window only hides it: the lamp keeps working, and the tray icon brings the window back.
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .build(tauri::generate_context!())
        .expect("LightBridge could not start");

    window.run(|app, event| match event {
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => show(app), // a click on the Dock icon
        RunEvent::Exit => {
            // Quitting while driving the bulb: put it back first, or it stays on our colour.
            if let Some(running) = &app.state::<Running>().0 {
                running.give_back();
            }
        }
        _ => {}
    });
}
