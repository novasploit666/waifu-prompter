import {readFile,readdir,lstat} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {validateCatalog,validateTemplate,MAX_BYTES} from '../ui/js/template-provider.mjs';
const root=new URL('../templates/',import.meta.url);
const read=async path=>{const u=new URL(path,root),s=await lstat(u);if(!s.isFile()||s.isSymbolicLink()||s.size>MAX_BYTES)throw Error('Invalid file: '+path);return readFile(u)};
const index=await read('index.json');if(index.length>1_000_000)throw Error('Catalog exceeds 1 MB');const catalog=validateCatalog(JSON.parse(index));
for(const t of catalog.templates){const parts=t.path.split('/');for(let i=1;i<parts.length;i++){const s=await lstat(new URL(parts.slice(0,i).join('/')+'/',root));if(!s.isDirectory()||s.isSymbolicLink())throw Error('Invalid template directory')}const b=await read(t.path);if(createHash('sha256').update(b).digest('hex')!==t.sha256)throw Error('Checksum mismatch: '+t.path);validateTemplate(JSON.parse(b));}
async function walk(path){const out=[];for(const e of await readdir(new URL(path+'/',root),{withFileTypes:true})){const p=path+'/'+e.name;if(e.isSymbolicLink())throw Error('Symlink forbidden: '+p);if(e.isDirectory())out.push(...await walk(p));else if(e.name.endsWith('.json'))out.push(p)}return out}
const actual=[...await walk('official'),...await walk('community')].sort(),expected=catalog.templates.map(t=>t.path).sort();if(JSON.stringify(actual)!==JSON.stringify(expected))throw Error('Catalog must list every template JSON exactly once');console.log(`Validated ${actual.length} templates`);
