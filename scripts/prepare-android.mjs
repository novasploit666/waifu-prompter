import {spawnSync} from 'node:child_process';
import {existsSync, mkdirSync, copyFileSync, readFileSync, writeFileSync} from 'node:fs';
import {resolve} from 'node:path';
const root=resolve(import.meta.dirname,'..');
const gen=resolve(root,'src-tauri/gen/android');
const cli=resolve(root,'node_modules/@tauri-apps/cli/tauri.js');
function run(...args){const r=spawnSync(process.execPath,[cli,...args],{cwd:root,stdio:'inherit'});if(r.status!==0)throw Error(`Tauri ${args.join(' ')} failed`)}
if(!existsSync(resolve(gen,'gradlew')))run('android','init','--ci');
const dest=resolve(gen,'app/src/main/java/com/waifuprompter/app');
mkdirSync(dest,{recursive:true});
copyFileSync(resolve(root,'src-tauri/mobile/android/WaifuMobilePlugin.kt'),resolve(dest,'WaifuMobilePlugin.kt'));
const manifest=resolve(gen,'app/src/main/AndroidManifest.xml');
let xml=readFileSync(manifest,'utf8');
if(!xml.includes('android:windowSoftInputMode'))xml=xml.replace(/<activity\b/,'<activity android:windowSoftInputMode="adjustResize"');
writeFileSync(manifest,xml);
// Tauri generates launcher resources from the shared artwork.
const icons=resolve(root,'src-tauri/icons');
const originals=['icon.png','icon.ico'].map(name=>[resolve(icons,name),readFileSync(resolve(icons,name))]);
try{run('icon','ui/icon.png')}finally{for(const [path,bytes] of originals)writeFileSync(path,bytes)}
console.log('Android project prepared; native plugin and launcher icons installed.');
