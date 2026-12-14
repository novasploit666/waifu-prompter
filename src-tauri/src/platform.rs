// Window decoration is desktop-only; mobile uses launcher icons.
pub fn setup(app: &tauri::App) {
    #[cfg(desktop)]
    {
        use tauri::Manager;
        if let (Some(window), Some(icon)) = (app.get_webview_window("main"), app.default_window_icon()) {
            if let Err(error) = window.set_icon(icon.clone()) {
                eprintln!("Window icon: {error}");
            }
        }
    }
    #[cfg(not(desktop))]
    let _ = app;
}
