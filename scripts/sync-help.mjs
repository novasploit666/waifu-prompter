import {readFile,writeFile} from 'node:fs/promises';
const read=async p=>(await readFile(new URL('../'+p,import.meta.url),'utf8')).replace(/\r\n?/g,'\n');
const manual=await read('docs/USAGE.md'),prompts=await read('PROMPT.md');
const helpSections=manual.split(/^# /m).filter(Boolean).map(s=>{const [title,...lines]=s.trim().split('\n');return {title,lines:lines.filter(l=>l.trim()).map(l=>l.replace(/^(?:\d+\. |- )/,''))}});
const promptSections=[...prompts.matchAll(/^## (.+)\n[\s\S]*?^````text\n([\s\S]*?)^````/gm)].map(m=>({title:m[1],text:m[2].trim()}));
if(promptSections.length!==6)throw Error('Expected six prompt sections');
await writeFile(new URL('../ui/js/help-content.mjs',import.meta.url),'export const helpSections='+JSON.stringify(helpSections,null,2)+';\nexport const promptSections='+JSON.stringify(promptSections,null,2)+';\n');
