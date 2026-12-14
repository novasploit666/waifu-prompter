export const invoke=globalThis.window?.__TAURI__?.core?.invoke;
export async function names(){return invoke('list_datasets')}
export async function load(name){return JSON.parse(await invoke('load_config',{name}))}
export async function persist(name,d,create,expected){return invoke('save_config',{name,content:JSON.stringify(d,null,2),create,expected:expected==null?null:JSON.stringify(expected)})}
