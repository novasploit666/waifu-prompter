#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use tauri::Manager;
fn config_path(app: &tauri::AppHandle) -> Result<std::path::PathBuf,String> {
 let dir=app.path().app_config_dir().map_err(|e|e.to_string())?;
 std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
 Ok(dir.join("data.json"))
}
#[tauri::command]
fn load_config(app: tauri::AppHandle) -> Result<String,String> {
 let p=config_path(&app)?;
 if !p.exists() { return Ok(include_str!("../../data.json").to_string()); }
 std::fs::read_to_string(p).map_err(|e|e.to_string())
}
#[tauri::command]
fn save_config(app: tauri::AppHandle, content:String) -> Result<(),String> {
 let _:serde_json::Value=serde_json::from_str(&content).map_err(|e|e.to_string())?;
 std::fs::write(config_path(&app)?,content).map_err(|e|e.to_string())
}
fn main(){tauri::Builder::default().invoke_handler(tauri::generate_handler![load_config,save_config]).run(tauri::generate_context!()).expect("error running app");}
