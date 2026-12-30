// Writes the app's generated files from sample.json, the sample creatures. Never replaces your own. Run: node studio/samples.mjs (setup.sh does)
import {existsSync,readFileSync,writeFileSync} from 'fs';import {dirname,join} from 'path';import {fileURLToPath} from 'url';
import {sprites,clips,extra} from './emit.mjs';
const here=dirname(fileURLToPath(import.meta.url)),S=join(here,'../app/src/sprites.rs'),C=join(here,'../app/src/clips.rs');
if(!existsSync(S)||!existsSync(C)){const p=JSON.parse(readFileSync(join(here,'sample.json')));writeFileSync(S,sprites(p.sprites,p.slate,p.side,p.after,0));writeFileSync(C,clips(p));writeFileSync(join(here,'../soundpack/extra.bin'),extra(p).bytes)}
