import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {helpSections,promptSections} from '../ui/js/help-content.mjs';
test('help contains exact six source prompts',()=>{const source=readFileSync(new URL('../PROMPT.md',import.meta.url),'utf8');const expected=[...source.matchAll(/^## (.+)\n[\s\S]*?^````text\n([\s\S]*?)^````/gm)].map(m=>({title:m[1],text:m[2].trim()}));assert.equal(promptSections.length,6);assert.deepEqual(promptSections,expected);assert.equal(helpSections.length,2)});
test('offline cache includes help and icons',()=>{const sw=readFileSync(new URL('../ui/sw.js',import.meta.url),'utf8');for(const path of ['js/help.mjs','js/help-content.mjs','icons/icon-192.png','icons/icon-512.png'])assert.ok(sw.includes("'./"+path+"'"))});
