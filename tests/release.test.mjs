import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {execFileSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
const read=p=>readFileSync(new URL('../'+p,import.meta.url),'utf8');
test('release version declarations agree',()=>execFileSync(process.execPath,[fileURLToPath(new URL('../scripts/check-release.mjs',import.meta.url))]));
test('unified release waits for all builds and requires explicit publication',()=>{const w=read('.github/workflows/release.yml');assert.match(w,/needs: \[linux, windows, android\]/);assert.match(w,/signed_release: true/);assert.match(w,/needs: verify/);assert.match(w,/inputs.publish && github.ref/);assert.match(w,/default: false/);for(const p of ['appimage','windows','android'])assert.ok(!read(`.github/workflows/${p}.yml`).includes('gh release create'));});

test('Linux reusable workflow contains a build job and both release assets',()=>{const w=read('.github/workflows/appimage.yml');assert.match(w,/workflow_call:/);assert.match(w,/jobs:\s*\n  build:/);assert.match(w,/--bundles appimage,rpm/);assert.match(w,/linux-x86_64\.AppImage/);assert.match(w,/linux-x86_64\.rpm/);assert.match(w,/name: waifu-appimage/);});
test('desktop entry delegates to shared library and platform module exists',()=>{assert.match(read('src-tauri/src/main.rs'),/waifu_prompter_lib::run\(\)/);assert.match(read('src-tauri/src/lib.rs'),/mod platform;/);assert.match(read('src-tauri/src/platform.rs'),/pub fn setup/);});
