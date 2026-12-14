const APP_ID='com.waifuprompter.dataset';
function migrate(d){if(d?.project==='Waifu Prompter'&&!d.appId){d.appId=APP_ID;d.schemaVersion=1}return d}
function validate(d){if(!d||d.appId!==APP_ID||d.schemaVersion!==1||!Array.isArray(d.dropdowns))throw Error('dropdowns must be an array');for(const k of ['prefix','separator','suffix','negativePrompt'])if(typeof d[k]!=='string')throw Error(k+' must be text');const ids=new Set();for(const f of d.dropdowns){if(!f||typeof f.id!=='string'||!f.id.trim()||ids.has(f.id)||typeof f.label!=='string'||typeof f.template!=='string'||(f.category!==undefined&&typeof f.category!=='string')||!Array.isArray(f.options))throw Error('Invalid or duplicate dropdown ID');ids.add(f.id);for(const o of f.options)if(!o||typeof o.label!=='string'||typeof o.value!=='string')throw Error('Invalid option')}return d}
const clone=x=>JSON.parse(JSON.stringify(x));
const categoryMap={Identity:'age archetype personality',Appearance:'body_type bust_size height skin_tone face_shape facial_maturity expression eye_shape eye_color hair_color hairstyle hair_length',Wardrobe:'upper_outfit lower_outfit full_outfit footwear accessories',Pose:'body_pose hand_pose gaze_direction',Composition:'camera_angle framing perspective',Rendering:'art_style shading_style detail_level',Environment:'background time_of_day weather lighting mood color_palette'};
function category(f){return f.category?.trim()||Object.keys(categoryMap).find(k=>categoryMap[k].split(' ').includes(f.id))||'Other'}
function buildPrompt(data,selections){const full=selections.full_outfit;const parts=[data.prefix];for(const f of data.dropdowns){if(full&&['upper_outfit','lower_outfit'].includes(f.id))continue;const i=selections[f.id];if(i===undefined||i==='')continue;const o=f.options[Number(i)];if(o?.value.trim())parts.push(f.template.replaceAll('{value}',()=>o.value))}parts.push(data.suffix);return parts.filter(x=>x.trim()).join(data.separator)}
function randomSelections(data,rng=Math.random){const selections=Object.create(null);for(const f of data.dropdowns){const options=f.options.map((o,i)=>({o,i})).filter(({o})=>o.value.trim());if(options.length)selections[f.id]=String(options[Math.floor(rng()*options.length)].i)}if(selections.full_outfit!==undefined){if(rng()<.5)delete selections.full_outfit;else{delete selections.upper_outfit;delete selections.lower_outfit}}return selections}
// Locks include explicitly empty selections. Conflicting locked outfits are rejected.
function randomLocked(data,current,locks,rng=Math.random){
 const out=randomSelections(data,rng), locked=new Set(locks);
 for(const f of data.dropdowns)if(locked.has(f.id)){delete out[f.id];const i=current[f.id];if(i!==undefined&&i!==''&&f.options[Number(i)])out[f.id]=String(i)}
 const full='full_outfit', parts=['upper_outfit','lower_outfit'];
 if(locked.has(full)&&out[full]!==undefined&&parts.some(k=>locked.has(k)&&out[k]!==undefined))throw Error('Unlock conflicting outfit selections first');
 if(locked.has(full)&&out[full]!==undefined)for(const k of parts)delete out[k];
 else if(parts.some(k=>locked.has(k)&&out[k]!==undefined))delete out[full];
 else if(out[full]!==undefined)for(const k of parts)delete out[k];
 return out;
}
function snapshot(data,selections){return data.dropdowns.flatMap(f=>{const i=selections[f.id];const o=i!==undefined&&i!==''?f.options[Number(i)]:null;return o?[{id:f.id,label:o.label,value:o.value}]:[]})}
function resolveSnapshot(data,items){const selections=Object.create(null),missing=[];for(const item of items){const f=data.dropdowns.find(f=>f.id===item.id);const i=f?.options.findIndex(o=>o.label===item.label&&o.value===item.value)??-1;if(i<0)missing.push(item.id);else selections[item.id]=String(i)}return {selections,missing}}
function validatePreset(p){if(!p||p.format!=='waifu-prompter.preset'||p.version!==1||typeof p.name!=='string'||!p.name.trim()||p.name.length>100||typeof p.dataset!=='string'||!Array.isArray(p.items)||p.items.length>1000||!Array.isArray(p.locks)||p.locks.length>1000||p.locks.some(x=>typeof x!=='string'))throw Error('Invalid character preset');const ids=new Set();for(const x of p.items){if(!x||['id','label','value'].some(k=>typeof x[k]!=='string')||ids.has(x.id))throw Error('Invalid preset option');ids.add(x.id)}return p}
export {randomLocked,snapshot,resolveSnapshot,validatePreset};
export {APP_ID,migrate,validate,clone,category,buildPrompt,randomSelections};
