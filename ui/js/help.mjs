import {helpSections,promptSections} from './help-content.mjs';
const dialog=document.getElementById('helpDialog'),root=document.getElementById('helpContent');
const make=(tag,text)=>{const e=document.createElement(tag);e.textContent=text;return e};
for(const section of helpSections){root.append(make('h3',section.title));const list=make('ul','');for(const line of section.lines)list.append(make('li',line));root.append(list)}
root.append(make('h3','AI dataset prompts'));
for(const section of promptSections){const details=make('details','');details.className='help-prompt';details.append(make('summary',section.title));const area=make('textarea','');area.value=section.text;area.readOnly=true;area.setAttribute('aria-label',section.title);const copy=make('button','Copy prompt');const status=make('p','');status.setAttribute('role','status');copy.onclick=async()=>{try{await navigator.clipboard.writeText(area.value);status.textContent='Copied'}catch{area.focus();area.select();try{status.textContent=document.execCommand('copy')?'Copied':'Select and copy manually'}catch{status.textContent='Select and copy manually'}}};details.append(area,copy,status);root.append(details)}
document.getElementById('help').onclick=()=>dialog.showModal();document.getElementById('helpClose').onclick=()=>dialog.close();
