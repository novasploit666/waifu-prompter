import './validate-templates.mjs';
import {mkdir,readFile,writeFile,rm} from 'node:fs/promises';
const source=new URL('../templates/',import.meta.url),dest=new URL('../ui/templates/',import.meta.url);
const c=JSON.parse(await readFile(new URL('index.json',source)));const official=c.templates.filter(t=>t.kind==='official');
await rm(dest,{recursive:true,force:true});await mkdir(new URL('official/',dest),{recursive:true});
for(const t of official)await writeFile(new URL(t.path,dest),await readFile(new URL(t.path,source)));
await writeFile(new URL('index.json',dest),JSON.stringify({schemaVersion:1,templates:official},null,2)+'\n');
