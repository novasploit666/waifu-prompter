mod platform;
#[cfg(target_os = "android")]
mod android;
use tauri::Manager;
#[cfg(not(target_os = "android"))]
use tauri_plugin_dialog::DialogExt;
use serde_json::Value;
use std::io::Write;
use std::path::Path;
static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
// Hold both locks for the entire read/compare/write operation. The OS releases flock on exit.
struct DatasetGuard { _process: std::sync::MutexGuard<'static, ()>, _file: std::fs::File }
fn guard(app: &tauri::AppHandle) -> Result<DatasetGuard, String> {
 let process=LOCK.lock().map_err(|_| "Dataset lock poisoned".to_string())?;
 let mut options=std::fs::OpenOptions::new(); options.read(true).write(true).create(true);
 #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; options.custom_flags(libc::O_NOFOLLOW); }
 let file=options.open(dir(app)?.join(".dataset.lock")).map_err(|e|e.to_string())?;
 if !file.metadata().map_err(|e|e.to_string())?.is_file(){return Err("Invalid lock file".into())}
 #[cfg(unix)] { use std::os::fd::AsRawFd; loop { if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } == 0 {break} let e=std::io::Error::last_os_error(); if e.kind()!=std::io::ErrorKind::Interrupted{return Err(e.to_string())} } }
 #[cfg(windows)] file.lock().map_err(|e|e.to_string())?;
 Ok(DatasetGuard{_process:process,_file:file})
}
const APP_ID: &str = "com.waifuprompter.dataset";
fn dir(app: &tauri::AppHandle) -> Result<std::path::PathBuf,String> {
 let p=app.path().app_config_dir().map_err(|e|e.to_string())?;
 std::fs::create_dir_all(&p).map_err(|e|e.to_string())?; Ok(p)
}
fn filename(name:&str)->Result<(),String>{
 #[cfg(windows)] { let stem=name.split('.').next().unwrap_or("").to_ascii_uppercase(); if matches!(stem.as_str(), "CON"|"PRN"|"AUX"|"NUL"|"COM1"|"COM2"|"COM3"|"COM4"|"COM5"|"COM6"|"COM7"|"COM8"|"COM9"|"LPT1"|"LPT2"|"LPT3"|"LPT4"|"LPT5"|"LPT6"|"LPT7"|"LPT8"|"LPT9") {return Err("Reserved Windows filename".into())} }
 if name.len()>100 || !name.ends_with(".json") || name.starts_with('.') || !name.bytes().all(|b|b.is_ascii_alphanumeric()||b"-_.".contains(&b)) {return Err("Use a simple .json filename".into())} Ok(())
}
fn valid(v:&Value)->bool {
 v["appId"]==APP_ID && v["schemaVersion"]==1 && ["prefix","separator","suffix","negativePrompt"].iter().all(|k|v[*k].is_string()) && v["dropdowns"].as_array().map_or(false,|fs|{let mut ids=std::collections::HashSet::new();fs.iter().all(|f| f["id"].as_str().map_or(false,|id|!id.trim().is_empty()&&ids.insert(id)) && f["label"].is_string() && f["template"].is_string() && f.get("category").map_or(true, |c| c.is_string()) && f["options"].as_array().map_or(false,|os|os.iter().all(|o|o["label"].is_string()&&o["value"].is_string())))})
}
fn read(p:&std::path::Path)->Result<Value,String>{if !std::fs::symlink_metadata(p).map_err(|e|e.to_string())?.is_file(){return Err("Symlinks are not supported".into())} serde_json::from_str(&std::fs::read_to_string(p).map_err(|e|e.to_string())?).map_err(|e|e.to_string())}
fn stamp()->Result<u128,String>{Ok(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos())}
fn write(p:&Path,v:&Value)->Result<(),String>{
 let parent=p.parent().ok_or("Missing parent")?;
 let tmp=parent.join(format!(".waifu-{}-{}.tmp",std::process::id(),stamp()?));
 let bytes=serde_json::to_vec_pretty(v).map_err(|e|e.to_string())?;
 let mut file=std::fs::OpenOptions::new().write(true).create_new(true).open(&tmp).map_err(|e|e.to_string())?;
 let result=(|| -> std::io::Result<()> {file.write_all(&bytes)?;file.sync_all()?;drop(file);std::fs::rename(&tmp,p)?;#[cfg(unix)] std::fs::File::open(parent)?.sync_all()?;Ok(())})();
 if result.is_err(){let _=std::fs::remove_file(&tmp);}result.map_err(|e|e.to_string())
}
fn ensure(app:&tauri::AppHandle)->Result<std::path::PathBuf,String>{
 let d=dir(app)?;let p=d.join("data.json");
 match std::fs::symlink_metadata(&p){
 Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{let v:Value=serde_json::from_str(include_str!("../../data.json")).map_err(|e|e.to_string())?;if !valid(&v){return Err("Invalid bundled defaults".into())}write(&p,&v)?;},
 Err(e)=>return Err(e.to_string()),
 Ok(m)=>{if !m.is_file()||m.file_type().is_symlink(){return Err("Default dataset is not a regular file".into())}if let Ok(mut v)=read(&p){if v.get("appId").is_none() && v["project"]=="Waifu Prompter" {v["appId"]=APP_ID.into();v["schemaVersion"]=1.into();if valid(&v){preserve(&p)?;write(&p,&v)?;}}}}
 }Ok(d)
}
fn preserve(p:&Path)->Result<(),String>{let folder=p.parent().ok_or("Missing parent")?.join("recovery");std::fs::create_dir_all(&folder).map_err(|e|e.to_string())?;let dest=folder.join(format!("{}-{}.original",p.file_name().ok_or("Missing name")?.to_string_lossy(),stamp()?));let mut f=std::fs::OpenOptions::new().write(true).create_new(true).open(dest).map_err(|e|e.to_string())?;f.write_all(&std::fs::read(p).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;f.sync_all().map_err(|e|e.to_string())}
#[tauri::command]
fn list_datasets(app:tauri::AppHandle)->Result<Vec<String>,String>{let _lock=guard(&app)?;let d=ensure(&app)?;let mut names=Vec::new();for e in std::fs::read_dir(d).map_err(|e|e.to_string())?.flatten(){let n=e.file_name().to_string_lossy().into_owned();if filename(&n).is_ok()&&read(&e.path()).map_or(false,|v|valid(&v)){names.push(n)}}names.sort();Ok(names)}
#[tauri::command]
fn load_config(app:tauri::AppHandle,name:String)->Result<String,String>{let _lock=guard(&app)?;filename(&name)?;let v=read(&ensure(&app)?.join(name))?;if !valid(&v){return Err("Not a valid Waifu Prompter dataset".into())}Ok(v.to_string())}
#[tauri::command]
fn save_config(app:tauri::AppHandle,name:String,content:String,create:bool,expected:Option<String>)->Result<(),String>{let _lock=guard(&app)?;filename(&name)?;let v:Value=serde_json::from_str(&content).map_err(|e|e.to_string())?;if !valid(&v){return Err("Invalid dataset".into())}let p=ensure(&app)?.join(name);let exists=match std::fs::symlink_metadata(&p){Ok(_)=>true,Err(e) if e.kind()==std::io::ErrorKind::NotFound=>false,Err(e)=>return Err(e.to_string())};if exists{if create{return Err("Filename already exists".into())}let current=read(&p)?;if !valid(&current){return Err("Refusing to overwrite unrelated JSON".into())}let previous:Value=serde_json::from_str(&expected.ok_or("Missing original dataset")?).map_err(|e|e.to_string())?;if current!=previous{return Err("Dataset changed elsewhere; reload before saving".into())}}else if !create{return Err("Dataset no longer exists".into())}if !create { backup(&p)?; } write(&p,&v)}
#[tauri::command]
fn dataset_directory(app:tauri::AppHandle)->Result<String,String>{Ok(dir(&app)?.to_string_lossy().into_owned())}
#[cfg(not(target_os = "android"))]
#[tauri::command]
async fn import_dataset(app:tauri::AppHandle)->Result<Option<(String,String)>,String>{
 let selected=app.dialog().file().add_filter("JSON", &["json"]).blocking_pick_file();
 let Some(selected)=selected else{return Ok(None)};
 let p=selected.into_path().map_err(|e|e.to_string())?;
 let name=p.file_name().ok_or("Invalid filename")?.to_string_lossy().into_owned();
 if std::fs::metadata(&p).map_err(|e|e.to_string())?.len()>10_000_000{return Err("Dataset exceeds 10 MB".into())}
 let content=std::fs::read_to_string(p).map_err(|e|e.to_string())?;
 Ok(Some((name,content)))
}
#[cfg(not(target_os = "android"))]
#[tauri::command]
async fn export_dataset(app:tauri::AppHandle,name:String,content:String)->Result<Option<String>,String>{
 filename(&name)?;
 let v:Value=serde_json::from_str(&content).map_err(|e|e.to_string())?;
 if !valid(&v){return Err("Invalid dataset".into())}
 let selected=app.dialog().file().add_filter("JSON", &["json"]).set_file_name(&name).blocking_save_file();
 let Some(selected)=selected else{return Ok(None)};
 let p=selected.into_path().map_err(|e|e.to_string())?;
 if p.starts_with(dir(&app)?){return Err("Use Save configuration for managed datasets; export to another directory".into())}
 let _lock=guard(&app)?;
 let parent=p.parent().ok_or("Missing export directory")?.canonicalize().map_err(|e|e.to_string())?;
 if parent.starts_with(dir(&app)?.canonicalize().map_err(|e|e.to_string())?){return Err("Export outside managed storage".into())}
 match std::fs::symlink_metadata(&p){Ok(m) if !m.is_file()=>return Err("Export target must be a regular file".into()),Err(e) if e.kind()!=std::io::ErrorKind::NotFound=>return Err(e.to_string()),_=>{}}
 write(&p,&v)?;
 Ok(Some(p.to_string_lossy().into_owned()))
}
#[cfg(not(target_os = "android"))]
#[tauri::command]
async fn export_preset(app:tauri::AppHandle,content:String)->Result<Option<String>,String>{
 if content.len()>2_000_000{return Err("Preset exceeds 2 MB".into())}
 let v:Value=serde_json::from_str(&content).map_err(|e|e.to_string())?;
 if v["format"]!="waifu-prompter.preset" || v["version"]!=1{return Err("Invalid preset".into())}
 let Some(selected)=app.dialog().file().add_filter("JSON", &["json"]).set_file_name("character-preset.json").blocking_save_file() else{return Ok(None)};
 let p=selected.into_path().map_err(|e|e.to_string())?;
 let _lock=guard(&app)?;
 let parent=p.parent().ok_or("Missing export directory")?.canonicalize().map_err(|e|e.to_string())?;
 if parent.starts_with(dir(&app)?.canonicalize().map_err(|e|e.to_string())?){return Err("Export outside managed storage".into())}
 match std::fs::symlink_metadata(&p){Ok(m) if !m.is_file()=>return Err("Invalid export target".into()),Err(e) if e.kind()!=std::io::ErrorKind::NotFound=>return Err(e.to_string()),_=>{}}
 write(&p,&v)?;Ok(Some(p.to_string_lossy().into_owned()))
}
#[cfg(target_os = "android")]
#[tauri::command]
async fn import_dataset(app:tauri::AppHandle)->Result<Option<(String,String)>,String>{
 let result=android::call(&app,"importJson",serde_json::json!({})).await?;
 if result["cancelled"]==true{return Ok(None)}
 let name=result["name"].as_str().ok_or("Missing document name")?.to_owned();
 let content=result["content"].as_str().ok_or("Missing document content")?.to_owned();
 if content.len()>10_000_000{return Err("Dataset exceeds 10 MB".into())} Ok(Some((name,content)))
}
#[cfg(target_os = "android")]
async fn export_mobile(app:&tauri::AppHandle,name:&str,v:&Value)->Result<Option<String>,String>{
 let content=serde_json::to_string_pretty(v).map_err(|e|e.to_string())?;
 let result=android::call(app,"exportJson",serde_json::json!({"name":name,"content":content})).await?;
 if result["cancelled"]==true{return Ok(None)}
 Ok(Some(result["name"].as_str().ok_or("Missing export result")?.to_owned()))
}
#[cfg(target_os = "android")]
#[tauri::command]
async fn export_dataset(app:tauri::AppHandle,name:String,content:String)->Result<Option<String>,String>{
 filename(&name)?; if content.len()>10_000_000{return Err("Dataset exceeds 10 MB".into())}
 let v:Value=serde_json::from_str(&content).map_err(|e|e.to_string())?;
 if !valid(&v){return Err("Invalid dataset".into())} export_mobile(&app,&name,&v).await
}
#[cfg(target_os = "android")]
#[tauri::command]
async fn export_preset(app:tauri::AppHandle,content:String)->Result<Option<String>,String>{
 if content.len()>2_000_000{return Err("Preset exceeds 2 MB".into())}
 let v:Value=serde_json::from_str(&content).map_err(|e|e.to_string())?;
 if v["format"]!="waifu-prompter.preset"||v["version"]!=1{return Err("Invalid preset".into())}
 export_mobile(&app,"character-preset.json",&v).await
}
#[tauri::command]
fn platform_name()->&'static str{std::env::consts::OS}
#[tauri::command]
async fn mobile_copy(app:tauri::AppHandle,text:String)->Result<(),String>{
 #[cfg(target_os = "android")] {android::call(&app,"copyText",serde_json::json!({"text":text})).await?;Ok(())}
 #[cfg(not(target_os = "android"))] {let _=(app,text);Err("Mobile clipboard unavailable".into())}
}
fn backup(p:&std::path::Path)->Result<(),String>{
 let v=read(p)?; if !valid(&v){return Err("Invalid dataset".into())}
 let folder=p.parent().ok_or("Missing parent")?.join("backups");
 std::fs::create_dir_all(&folder).map_err(|e|e.to_string())?;
 let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();
 let target=folder.join(format!("{}-{}.json",p.file_stem().ok_or("Missing name")?.to_string_lossy(),stamp));
 if std::fs::symlink_metadata(&folder).map_err(|e|e.to_string())?.file_type().is_symlink(){return Err("Invalid backup directory".into())}
 write(&target,&v)
}
#[tauri::command]
fn rename_dataset(app:tauri::AppHandle,name:String,new_name:String)->Result<(),String>{let _lock=guard(&app)?;
 filename(&name)?;filename(&new_name)?;if name.eq_ignore_ascii_case("data.json")||new_name.eq_ignore_ascii_case("data.json"){return Err("Default dataset is protected".into())}
 let d=ensure(&app)?;let p=d.join(name);let dest=d.join(new_name);backup(&p)?;
 std::fs::hard_link(&p,&dest).map_err(|e|e.to_string())?;
 if let Err(e)=std::fs::remove_file(&p){let _=std::fs::remove_file(&dest);return Err(e.to_string())} Ok(())
}
#[tauri::command]
fn delete_dataset(app:tauri::AppHandle,name:String)->Result<(),String>{let _lock=guard(&app)?;
 filename(&name)?;if name.eq_ignore_ascii_case("data.json"){return Err("Default dataset is protected".into())}
 let p=ensure(&app)?.join(name);backup(&p)?;std::fs::remove_file(p).map_err(|e|e.to_string())
}
#[tauri::command]
fn list_backups(app:tauri::AppHandle)->Result<Vec<String>,String>{let _lock=guard(&app)?;let folder=dir(&app)?.join("backups");let mut names=Vec::new();if !folder.exists(){return Ok(names)}for e in std::fs::read_dir(folder).map_err(|e|e.to_string())?{let e=e.map_err(|e|e.to_string())?;let n=e.file_name().to_string_lossy().into_owned();if backup_name(&n)&&read(&e.path()).map_or(false,|v|valid(&v)){names.push(n)}}names.sort();names.reverse();Ok(names)}
fn backup_name(n:&str)->bool{n.len()<=150&&n.ends_with(".json")&&!n.starts_with('.')&&n.bytes().all(|b|b.is_ascii_alphanumeric()||b"-_.".contains(&b))}
#[tauri::command]
fn restore_backup(app:tauri::AppHandle,backup_name_arg:String,name:String)->Result<(),String>{let _lock=guard(&app)?;filename(&name)?;if !backup_name(&backup_name_arg){return Err("Invalid backup name".into())}let d=dir(&app)?;let v=read(&d.join("backups").join(backup_name_arg))?;if !valid(&v){return Err("Invalid backup".into())}let p=d.join(name);match std::fs::symlink_metadata(&p){Ok(m)=>{if !m.is_file()||m.file_type().is_symlink(){return Err("Invalid target".into())}if read(&p).map_or(false,|v|valid(&v)){backup(&p)?}else{return Err("Refusing to overwrite invalid or unrelated JSON; choose a new filename or reset defaults".into())}},Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{},Err(e)=>return Err(e.to_string())}write(&p,&v)}
#[tauri::command]
fn recover_default(app:tauri::AppHandle)->Result<(),String>{let _lock=guard(&app)?;let p=dir(&app)?.join("data.json");match std::fs::symlink_metadata(&p){Ok(m)=>{if !m.is_file()||m.file_type().is_symlink(){return Err("Invalid default file; move it manually before recovery".into())}if read(&p).map_or(false,|v|valid(&v)){backup(&p)?}else{preserve(&p)?}},Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{},Err(e)=>return Err(e.to_string())}let v:Value=serde_json::from_str(include_str!("../../data.json")).map_err(|e|e.to_string())?;if !valid(&v){return Err("Invalid bundled defaults".into())}write(&p,&v)}
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run(){let builder=tauri::Builder::default();
 #[cfg(target_os = "android")] let builder=builder.plugin(android::init());
 builder.setup(|app| { platform::setup(app); Ok(()) }).plugin(tauri_plugin_dialog::init()).invoke_handler(tauri::generate_handler![list_datasets,load_config,save_config,dataset_directory,import_dataset,export_dataset,export_preset,rename_dataset,delete_dataset,list_backups,restore_backup,recover_default,platform_name,mobile_copy]).run(tauri::generate_context!()).expect("error running app");}
