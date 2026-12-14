import {validate} from './engine.mjs';
export const REMOTE='https://raw.githubusercontent.com/novasploit666/waifu-prompter/main/templates/';
export const BUNDLED=new URL('../templates/',import.meta.url).href;
export const MAX_BYTES=10_000_000;
const slug=/^[a-z0-9][a-z0-9_-]{0,47}$/;
export function validateCatalog(c){
 if(c?.schemaVersion!==1||!Array.isArray(c.templates)||c.templates.length>500)throw Error('Invalid template catalog');
 const ids=new Set(),paths=new Set();
 for(const t of c.templates){
  if(!t||typeof t.id!=='string'||!slug.test(t.id)||ids.has(t.id)||!['official','community'].includes(t.kind)||typeof t.version!=='string'||!/^\d+\.\d+\.\d+$/.test(t.version)||typeof t.sha256!=='string'||! /^[a-f0-9]{64}$/.test(t.sha256))throw Error('Invalid template metadata');
  for(const k of ['title','description','category','author'])if(typeof t[k]!=='string'||!t[k].trim()||t[k].length> (k==='description'?500:100))throw Error('Invalid template '+k);
  const parts=typeof t.path==='string'?t.path.split('/'):[];
  if(parts[0]!==t.kind||parts.length!==(t.kind==='official'?2:3)||!parts.slice(1,-1).every(p=>slug.test(p))||!parts.at(-1)?.endsWith('.json')||!slug.test(parts.at(-1).slice(0,-5))||paths.has(t.path))throw Error('Invalid template path');
  ids.add(t.id);paths.add(t.path);
 }return c;
}
export function validateTemplate(d){validate(d);if(!d.dropdowns.length||d.dropdowns.length>100)throw Error('Template must contain 1–100 dropdowns');for(const f of d.dropdowns){if(!f.options.length||f.options.length>500||f.id.length>100||f.label.length>200||f.template.length>500)throw Error('Template field exceeds limits');for(const o of f.options)if(o.label.length>200||o.value.length>2000)throw Error('Template option exceeds limits')}return d}
export async function readBytes(url,limit,fetcher=fetch){const ctl=new AbortController(),timer=setTimeout(()=>ctl.abort(),15000);try{const r=await fetcher(url,{signal:ctl.signal,cache:'no-store',redirect:'error',credentials:'omit'});if(!r.ok)throw Error('Template request failed: '+r.status);if(Number(r.headers.get('content-length'))>limit)throw Error('Template response too large');if(!r.body?.getReader){const b=new Uint8Array(await r.arrayBuffer());if(b.length>limit)throw Error('Template response too large');return b}const reader=r.body.getReader(),chunks=[];let size=0;try{while(true){const {done,value}=await reader.read();if(done)break;size+=value.length;if(size>limit){await reader.cancel();throw Error('Template response too large')}chunks.push(value)}}finally{reader.releaseLock()}const out=new Uint8Array(size);let offset=0;for(const b of chunks){out.set(b,offset);offset+=b.length}return out}finally{clearTimeout(timer)}}
const parse=b=>JSON.parse(new TextDecoder('utf-8',{fatal:true}).decode(b));
export async function verifyBytes(bytes,expected){if(!globalThis.crypto?.subtle)throw Error('SHA-256 verification requires a secure context');const hash=Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',bytes)),x=>x.toString(16).padStart(2,'0')).join('');if(hash!==expected)throw Error('Template checksum mismatch; refresh catalog');return bytes}
export class JsonTemplateProvider{
 constructor(base,fetcher=fetch){this.base=base;this.fetcher=fetcher}
 async catalog(){return validateCatalog(parse(await readBytes(new URL('index.json',this.base),1_000_000,this.fetcher)))}
 async dataset(entry){validateCatalog({schemaVersion:1,templates:[entry]});const bytes=await readBytes(new URL(entry.path,this.base),MAX_BYTES,this.fetcher);await verifyBytes(bytes,entry.sha256);return validateTemplate(parse(bytes))}
}
export const templateFilename=t=>`template-${t.id}.json`;
export async function importTemplate(entry,d,storage){validateTemplate(d);const name=templateFilename(entry);if((await storage.names()).some(n=>n.toLowerCase()===name.toLowerCase()))throw Error('Dataset already exists; rename it in Data Manager before importing another copy');const copy=JSON.parse(JSON.stringify(d));copy.templateSource={id:entry.id,version:entry.version,author:entry.author,title:entry.title,category:entry.category};await storage.persist(name,copy,true,null);return name}
