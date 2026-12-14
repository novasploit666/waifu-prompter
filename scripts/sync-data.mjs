import {copyFile} from 'node:fs/promises';
await copyFile(new URL('../data.json',import.meta.url),new URL('../ui/data.json',import.meta.url));
