import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync,existsSync} from 'node:fs';
const read=p=>readFileSync(new URL('../'+p,import.meta.url),'utf8');
const json=p=>JSON.parse(read(p));
test('platform overrides preserve the shared application identifier and frontend',()=>{
 const base=json('src-tauri/tauri.conf.json');
 assert.equal(base.identifier,'com.waifuprompter.app');
 assert.equal(base.build.frontendDist,'../ui');
 for(const platform of ['windows','android']){const override=json(`src-tauri/tauri.${platform}.conf.json`);assert.equal(override.identifier,undefined);assert.equal(override.build,undefined);assert.equal(override.app.windows[0].label,'main');assert.equal(override.app.windows[0].transparent,false)}
});
test('Windows installer configuration includes both formats and an offline WebView2 installer',()=>{
 const c=json('src-tauri/tauri.windows.conf.json');assert.deepEqual(c.bundle.targets,['nsis','msi']);assert.equal(c.bundle.windows.webviewInstallMode.type,'offlineInstaller');assert.ok(existsSync(new URL('../src-tauri/icons/icon.ico',import.meta.url)));
});
test('Android bridge source and preparation script are tracked and use document intents',()=>{
 const c=json('src-tauri/tauri.android.conf.json');assert.equal(c.bundle.android.minSdkVersion,26);
 const bridge=read('src-tauri/mobile/android/WaifuMobilePlugin.kt');for(const term of ['ACTION_OPEN_DOCUMENT','ACTION_CREATE_DOCUMENT','openInputStream','openOutputStream','OnBackPressedCallback'])assert.ok(bridge.includes(term));assert.ok(read('scripts/prepare-android.mjs').includes('WaifuMobilePlugin.kt'));
});
test('development build workflows do not publish Windows or Android releases',()=>{
 for(const platform of ['windows','android']){const w=read(`.github/workflows/${platform}.yml`);assert.ok(w.includes('contents: read'));assert.ok(w.includes('upload-artifact'));assert.ok(!w.includes('gh release create'))}
 assert.ok(!read('.github/workflows/appimage.yml').includes('gh release create'));
});
