import {validate,migrate} from '../engine.mjs';
let opening;
function db(){return opening??=new Promise((resolve,reject)=>{const r=indexedDB.open('waifu-prompter',1);r.onupgradeneeded=()=>r.result.createObjectStore('state');r.onsuccess=()=>{r.result.onversionchange=()=>{r.result.close();opening=null};resolve(r.result)};r.onerror=()=>{opening=null;reject(r.error)};r.onblocked=()=>{opening=null;reject(Error('Close other app tabs to upgrade storage'))}})}
function legacy(){const raw=localStorage.getItem('waifu-datasets'), backups=localStorage.getItem('waifu-backups'), old=localStorage.getItem('waifu-config');let datasets={}, history=[], recovery=[];try{datasets=JSON.parse(raw||'{}');if(!datasets||typeof datasets!=='object'||Array.isArray(datasets))throw Error();}catch{recovery.push({raw,time:Date.now()});datasets={}}try{history=JSON.parse(backups||'[]');if(!Array.isArray(history))throw Error()}catch{recovery.push({raw:backups,time:Date.now()});history=[]}if(!Object.prototype.hasOwnProperty.call(datasets,'data.json')&&old){try{datasets['data.json']=validate(migrate(JSON.parse(old)))}catch{recovery.push({raw:old,time:Date.now()})}}return {datasets,history,recovery}}
async function transaction(fn){const d=await db();return new Promise((resolve,reject)=>{const tx=d.transaction('state','readwrite'),store=tx.objectStore('state'),r=store.get('main');let result, failure;r.onsuccess=()=>{try{const state=r.result??legacy();state.datasets=Object.assign(Object.create(null),state.datasets);result=fn(state);store.put(state,'main')}catch(e){failure=e;tx.abort()}};tx.oncomplete=()=>resolve(result);tx.onabort=()=>reject(failure||tx.error||Error('Storage transaction aborted'));tx.onerror=()=>{};})}
function filename(name){if(typeof name!=='string'||name.length>100||!/^[a-zA-Z0-9_-][a-zA-Z0-9_.-]*\.json$/.test(name))throw Error('Use a simple .json filename');return name}
function backup(s,name){s.history.push({name,time:new Date().toISOString(),data:s.datasets[name]})}
export const names=()=>transaction(s=>Object.keys(s.datasets).filter(n=>{try{validate(s.datasets[n]);return true}catch{return false}}).sort());
export const load=name=>transaction(s=>validate(s.datasets[name]));
export const persist=(name,d,create,expected)=>transaction(s=>{filename(name);validate(d);const exists=Object.prototype.hasOwnProperty.call(s.datasets,name);if(create===exists)throw Error(create?'Filename already exists':'Dataset missing');if(exists){if(expected==null||JSON.stringify(s.datasets[name])!==JSON.stringify(expected))throw Error("Dataset changed elsewhere; reload before saving");backup(s,name);}s.datasets[name]=d});
export const initialize=defaults=>transaction(s=>{if(!Object.prototype.hasOwnProperty.call(s.datasets,'data.json'))s.datasets['data.json']=validate(defaults)});
export const manage=(old,next,rename)=>transaction(s=>{filename(old);if(rename)filename(next);if(old==='data.json'||!Object.prototype.hasOwnProperty.call(s.datasets,old))throw Error('Protected or missing dataset');if(rename&&Object.prototype.hasOwnProperty.call(s.datasets,next))throw Error('Filename already exists');backup(s,old);if(rename)s.datasets[next]=s.datasets[old];delete s.datasets[old]});
export const backups=()=>transaction(s=>s.history.filter(e=>{try{validate(e.data);return true}catch{return false}}));
export const restore=(name,value)=>transaction(s=>{filename(name);validate(value);if(Object.prototype.hasOwnProperty.call(s.datasets,name)){try{validate(s.datasets[name]);backup(s,name)}catch{ s.recovery.push({name,raw:JSON.stringify(s.datasets[name]),time:Date.now()}) }}s.datasets[name]=value});

// Character lists use the same serialized IndexedDB transactions on web and desktop.
export const characterList=(key,change)=>transaction(s=>{
 s.characters??={};
 if(!Object.prototype.hasOwnProperty.call(s.characters,key)){
  const raw=localStorage.getItem(key);let list=[];
  try{list=JSON.parse(raw??'[]');if(!Array.isArray(list))throw Error('Invalid list')}
  catch{ s.recovery.push({name:key,raw,time:Date.now()});list=[] }
  s.characters[key]=list;
 }
 const list=s.characters[key];if(!Array.isArray(list))throw Error('Invalid character storage');
 if(change)s.characters[key]=change(list);
 return s.characters[key];
});
