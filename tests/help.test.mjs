import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {helpSections,promptSections} from '../ui/js/help-content.mjs';
test('help contains exact six source prompts',()=>{const source=readFileSync(new URL('../PROMPT.md',import.meta.url),'utf8').replace(/\r\n?/g,'\n');const expected=[...source.matchAll(/^## (.+)\n[\s\S]*?^````text\n([\s\S]*?)^````/gm)].map(m=>({title:m[1],text:m[2].trim()}));assert.equal(promptSections.length,6);assert.deepEqual(promptSections,expected);assert.equal(helpSections.length,2)});
test('offline cache includes help and icons',()=>{const sw=readFileSync(new URL('../ui/sw.js',import.meta.url),'utf8');for(const path of ['js/help.mjs','js/help-content.mjs','icons/icon-192.png','icons/icon-512.png'])assert.ok(sw.includes("'./"+path+"'"))});

import {mkdtempSync,mkdirSync,writeFileSync,copyFileSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {execFileSync} from 'node:child_process';
test('help generator produces identical output for CRLF sources',()=>{const dir=mkdtempSync(join(tmpdir(),'waifu-help-'));try{for(const folder of ['scripts','docs','ui/js'])mkdirSync(join(dir,folder),{recursive:true});copyFileSync(new URL('../scripts/sync-help.mjs',import.meta.url),join(dir,'scripts/sync-help.mjs'));for(const path of ['PROMPT.md','docs/USAGE.md'])writeFileSync(join(dir,path),readFileSync(new URL('../'+path,import.meta.url),'utf8').replace(/\r\n?/g,'\n').replace(/\n/g,'\r\n'));execFileSync(process.execPath,[join(dir,'scripts/sync-help.mjs')]);assert.equal(readFileSync(join(dir,'ui/js/help-content.mjs'),'utf8'),readFileSync(new URL('../ui/js/help-content.mjs',import.meta.url),'utf8').replace(/\r\n?/g,'\n'));}finally{rmSync(dir,{recursive:true,force:true})}});
