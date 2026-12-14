import * as desktop from './adapters/desktop.mjs';
import * as browser from './adapters/browser.mjs';
import {validate} from './engine.mjs';
const adapter=desktop.invoke?desktop:browser;
export const names=()=>adapter.names();
export const load=async name=>validate(await adapter.load(name));
export const persist=(name,d,create,expected)=>adapter.persist(name,validate(d),create,expected);
export async function bundledDefaults(){const r=await fetch(new URL('../data.json',import.meta.url));if(!r.ok)throw Error('Cannot load bundled dataset: '+r.status);return validate(await r.json())}
export {invoke} from './adapters/desktop.mjs';
export {initialize,manage,backups,restore as restoreBrowser} from './adapters/browser.mjs';
