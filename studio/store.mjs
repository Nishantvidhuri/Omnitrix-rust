// Gives the simulator the stored sounds and shapes, as if their files had been installed. Run: node studio/store.mjs (simulate.sh does)
import {existsSync,readFileSync,writeFileSync,mkdirSync,rmSync} from 'fs';import {dirname,join} from 'path';import {fileURLToPath} from 'url';
import {CALL_FILES} from './codec.mjs';
const root=join(dirname(fileURLToPath(import.meta.url)),'..'),to=join(root,'app/target/sim-store/files');mkdirSync(to,{recursive:true});
for(const k of ['sounds',...CALL_FILES,'extra']){const from=join(root,`soundpack/${k}.bin`);if(!existsSync(from))continue;const d=readFileSync(from),id=Buffer.alloc(8);d.copy(id,0,0,4);id.writeUInt32LE(d.length-4,4);writeFileSync(join(to,k+'.bin'),d.subarray(4));writeFileSync(join(to,k+'.id'),id)}
