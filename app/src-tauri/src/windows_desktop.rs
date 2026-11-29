use std::ffi::{c_void, OsStr};
use std::os::windows::ffi::OsStrExt;
use tauri::{Manager, Runtime};

pub fn open(target: &OsStr) -> Result<(), String> {
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn ShellExecuteW(
            window: *mut c_void,
            operation: *const u16,
            file: *const u16,
            parameters: *const u16,
            directory: *const u16,
            show: i32,
        ) -> isize;
    }
    let target: Vec<_> = target.encode_wide().chain([0]).collect();
    if target[..target.len() - 1].contains(&0) {
        return Err("Invalid Windows shell target".into());
    }
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            std::ptr::null(),
            target.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
        )
    };
    if result <= 32 {
        Err(format!("Windows could not open the target ({result})"))
    } else {
        Ok(())
    }
}

pub fn setup<R: Runtime>(app: &tauri::App<R>) -> tauri::Result<()> {
    use tauri::menu::{Menu, MenuItem};
    use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

    let show = MenuItem::with_id(app, "show", "Open CodexOrc", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit CodexOrc", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &quit])?;
    let mut tray = TrayIconBuilder::with_id("codexorc")
        .menu(&menu)
        .tooltip("CodexOrc");
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.on_menu_event(|app, event| match event.id().as_ref() {
        "show" => show_window(app),
        "quit" => app.exit(0),
        _ => {}
    })
    .on_tray_icon_event(|tray, event| {
        if matches!(
            event,
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            }
        ) {
            show_window(tray.app_handle());
        }
    })
    .build(app)?;
    Ok(())
}

fn show_window<R: Runtime>(app: &tauri::AppHandle<R>) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

pub async fn pick(kind: &str, title: &str) -> Result<Option<String>, String> {
    let script = r#"
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
Add-Type -AssemblyName System.Windows.Forms
if ($env:CODEXORC_PICK_KIND -eq 'folder') {
    $dialog = [Windows.Forms.FolderBrowserDialog]::new()
    $dialog.Description = $env:CODEXORC_PICK_TITLE
} else {
    $dialog = [Windows.Forms.OpenFileDialog]::new()
    $dialog.Title = $env:CODEXORC_PICK_TITLE
    if ($env:CODEXORC_PICK_KIND -eq 'executable') { $dialog.Filter = 'Executables (*.exe)|*.exe' }
}
try {
    if ($dialog.ShowDialog() -eq 'OK') {
        if ($env:CODEXORC_PICK_KIND -eq 'folder') { $dialog.SelectedPath } else { $dialog.FileName }
    }
} finally { $dialog.Dispose() }
"#;
    let output = crate::new_command("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-STA", "-Command", script])
        .env("CODEXORC_PICK_KIND", kind)
        .env("CODEXORC_PICK_TITLE", title)
        .output()
        .await
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err("Windows could not open the file picker".into());
    }
    let path = String::from_utf8(output.stdout).map_err(|e| e.to_string())?;
    let path = path.trim_end_matches(['\r', '\n']);
    Ok((!path.is_empty()).then(|| path.into()))
}
