import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const read=p=>readFileSync(new URL('../'+p,import.meta.url),'utf8');
const json=p=>JSON.parse(read(p));
const v=json('package.json').version;
assert.match(v,/^\d+\.\d+\.\d+$/);
for(const actual of [json('package-lock.json').version,json('package-lock.json').packages[''].version,json('src-tauri/tauri.conf.json').version,read('src-tauri/Cargo.toml').match(/name = "waifu-prompter"\s+version = "([^"]+)"/)[1],read('src-tauri/Cargo.lock').match(/name = "waifu-prompter"\s+version = "([^"]+)"/)[1]])assert.equal(actual,v);
console.log(`Release versions agree: ${v}`);
