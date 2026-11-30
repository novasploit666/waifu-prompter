#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;
use serde_json::Value;
const APP_ID: &str = "com.waifuprompter.dataset";
fn dir(app: &tauri::AppHandle) -> Result<std::path::PathBuf,String> {
 let p=app.path().app_config_dir().map_err(|e|e.to_string())?;
 std::fs::create_dir_all(&p).map_err(|e|e.to_string())?; Ok(p)
}
fn filename(name:&str)->Result<(),String>{
 if name.len()>100 || !name.ends_with(".json") || name.starts_with('.') || !name.bytes().all(|b|b.is_ascii_alphanumeric()||b"-_.".contains(&b)) {return Err("Use a simple .json filename".into())} Ok(())
}
fn valid(v:&Value)->bool {
 v["appId"]==APP_ID && v["schemaVersion"]==1 && ["prefix","separator","suffix","negativePrompt"].iter().all(|k|v[*k].is_string()) && v["dropdowns"].as_array().map_or(false,|fs|{let mut ids=std::collections::HashSet::new();fs.iter().all(|f| f["id"].as_str().map_or(false,|id|!id.trim().is_empty()&&ids.insert(id)) && f["label"].is_string() && f["template"].is_string() && f["options"].as_array().map_or(false,|os|os.iter().all(|o|o["label"].is_string()&&o["value"].is_string())))})
}
fn read(p:&std::path::Path)->Result<Value,String>{if std::fs::symlink_metadata(p).map_err(|e|e.to_string())?.file_type().is_symlink(){return Err("Symlinks are not supported".into())} serde_json::from_str(&std::fs::read_to_string(p).map_err(|e|e.to_string())?).map_err(|e|e.to_string())}
fn write(p:&std::path::Path,v:&Value)->Result<(),String>{let tmp=p.with_extension("json.tmp");std::fs::write(&tmp,serde_json::to_vec_pretty(v).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;std::fs::rename(tmp,p).map_err(|e|e.to_string())}
fn ensure(app:&tauri::AppHandle)->Result<std::path::PathBuf,String>{let d=dir(app)?;let p=d.join("data.json");if !p.exists(){let v:Value=serde_json::from_str(include_str!("../../data.json")).map_err(|e|e.to_string())?;write(&p,&v)?;}else if let Ok(mut v)=read(&p){if v.get("appId").is_none() && v["project"]=="Waifu Prompter" {v["appId"]=APP_ID.into();v["schemaVersion"]=1.into();if valid(&v){write(&p,&v)?;}}}Ok(d)}
#[tauri::command]
fn list_datasets(app:tauri::AppHandle)->Result<Vec<String>,String>{let d=ensure(&app)?;let mut names=Vec::new();for e in std::fs::read_dir(d).map_err(|e|e.to_string())?.flatten(){let n=e.file_name().to_string_lossy().into_owned();if filename(&n).is_ok()&&read(&e.path()).map_or(false,|v|valid(&v)){names.push(n)}}names.sort();Ok(names)}
#[tauri::command]
fn load_config(app:tauri::AppHandle,name:String)->Result<String,String>{filename(&name)?;let v=read(&ensure(&app)?.join(name))?;if !valid(&v){return Err("Not a valid Waifu Prompter dataset".into())}Ok(v.to_string())}
#[tauri::command]
fn save_config(app:tauri::AppHandle,name:String,content:String,create:bool)->Result<(),String>{filename(&name)?;let v:Value=serde_json::from_str(&content).map_err(|e|e.to_string())?;if !valid(&v){return Err("Invalid dataset".into())}let p=ensure(&app)?.join(name);if p.exists(){if create{return Err("Filename already exists".into())}if !valid(&read(&p)?){return Err("Refusing to overwrite unrelated JSON".into())}}else if !create{return Err("Dataset no longer exists".into())}if !create { backup(&p)?; } write(&p,&v)}
#[tauri::command]
fn dataset_directory(app:tauri::AppHandle)->Result<String,String>{Ok(dir(&app)?.to_string_lossy().into_owned())}
#[tauri::command]
async fn import_dataset(app:tauri::AppHandle)->Result<Option<(String,String)>,String>{
 let selected=app.dialog().file().add_filter("JSON", &["json"]).blocking_pick_file();
 let Some(selected)=selected else{return Ok(None)};
 let p=selected.into_path().map_err(|e|e.to_string())?;
 let name=p.file_name().ok_or("Invalid filename")?.to_string_lossy().into_owned();
 let content=std::fs::read_to_string(p).map_err(|e|e.to_string())?;
 Ok(Some((name,content)))
}
#[tauri::command]
async fn export_dataset(app:tauri::AppHandle,name:String,content:String)->Result<Option<String>,String>{
 filename(&name)?;
 let v:Value=serde_json::from_str(&content).map_err(|e|e.to_string())?;
 if !valid(&v){return Err("Invalid dataset".into())}
 let selected=app.dialog().file().add_filter("JSON", &["json"]).set_file_name(&name).blocking_save_file();
 let Some(selected)=selected else{return Ok(None)};
 let p=selected.into_path().map_err(|e|e.to_string())?;
 if p.starts_with(dir(&app)?){return Err("Use Save configuration for managed datasets; export to another directory".into())}
 std::fs::write(&p,content).map_err(|e|e.to_string())?;
 Ok(Some(p.to_string_lossy().into_owned()))
}
fn backup(p:&std::path::Path)->Result<(),String>{
 let v=read(p)?; if !valid(&v){return Err("Invalid dataset".into())}
 let folder=p.parent().ok_or("Missing parent")?.join("backups");
 std::fs::create_dir_all(&folder).map_err(|e|e.to_string())?;
 let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();
 let target=folder.join(format!("{}-{}.json",p.file_stem().ok_or("Missing name")?.to_string_lossy(),stamp));
 use std::io::Write;
 let mut file=std::fs::OpenOptions::new().write(true).create_new(true).open(target).map_err(|e|e.to_string())?;
 file.write_all(&serde_json::to_vec_pretty(&v).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 file.sync_all().map_err(|e|e.to_string())
}
#[tauri::command]
fn rename_dataset(app:tauri::AppHandle,name:String,new_name:String)->Result<(),String>{
 filename(&name)?;filename(&new_name)?;if name=="data.json"||new_name=="data.json"{return Err("Default dataset is protected".into())}
 let d=ensure(&app)?;let p=d.join(name);let dest=d.join(new_name);backup(&p)?;
 std::fs::hard_link(&p,&dest).map_err(|e|e.to_string())?;
 if let Err(e)=std::fs::remove_file(&p){let _=std::fs::remove_file(&dest);return Err(e.to_string())} Ok(())
}
#[tauri::command]
fn delete_dataset(app:tauri::AppHandle,name:String)->Result<(),String>{
 filename(&name)?;if name=="data.json"{return Err("Default dataset is protected".into())}
 let p=ensure(&app)?.join(name);backup(&p)?;std::fs::remove_file(p).map_err(|e|e.to_string())
}
#[tauri::command]
fn set_pin(window: tauri::WebviewWindow, enabled: bool) -> Result<(), String> { window.set_always_on_top(enabled).map_err(|e| e.to_string()) }
fn main(){tauri::Builder::default().plugin(tauri_plugin_dialog::init()).invoke_handler(tauri::generate_handler![set_pin,list_datasets,load_config,save_config,dataset_directory,import_dataset,export_dataset,rename_dataset,delete_dataset]).run(tauri::generate_context!()).expect("error running app");}
