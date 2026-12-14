use serde_json::Value;
use tauri::{Manager, Wry, plugin::{Builder, PluginHandle, TauriPlugin}};

pub fn init() -> TauriPlugin<Wry> {
    Builder::new("waifu-mobile")
        .setup(|app, api| {
            let handle = api.register_android_plugin("com.waifuprompter.app", "WaifuMobilePlugin")?;
            app.manage(handle);
            Ok(())
        })
        .build()
}

pub async fn call(app: &tauri::AppHandle, command: &'static str, payload: Value) -> Result<Value, String> {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<PluginHandle<Wry>>().run_mobile_plugin(command, payload).map_err(|e| e.to_string())
    }).await.map_err(|e| e.to_string())?
}
