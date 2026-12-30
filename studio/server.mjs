// Xenoshift Studio: http://localhost:4173, this computer only. Run: node studio/server.mjs
import http from 'http';import {readFileSync,writeFileSync,existsSync,rmSync,mkdirSync,readdirSync} from 'fs';import {spawn,execFile,execFileSync} from 'child_process';import {dirname,join} from 'path';import {fileURLToPath} from 'url';
import {sprites,clips,pack,aliens,extra as shapeData} from './emit.mjs';import {piece} from './youtube.mjs';import {CALL_SECONDS,CALL_FILES} from './codec.mjs';
const here=dirname(fileURLToPath(import.meta.url)),root=join(here,'..'),PORT=4173,own=[`localhost:${PORT}`,`127.0.0.1:${PORT}`];
const files={'/':['index.html','text/html'],'/codec.mjs':['codec.mjs','text/javascript'],'/defaults.json':['defaults.json','application/json']};
let busy=false,sim=null,rev=Date.now(); // rev: which saved state a page has; an older page must not overwrite a newer one
const current=p=>{if(p.rev!==rev)throw new Error('This page is out of date. Refresh it, then try again.');delete p.rev;return p};
const send=(r,c,b,t='application/json')=>{r.writeHead(c,{'content-type':t+'; charset=utf-8','cache-control':'no-store','x-content-type-options':'nosniff'});r.end(typeof b=='string'||Buffer.isBuffer(b)?b:JSON.stringify(b))};
const body=q=>new Promise((ok,no)=>{let n=0;const c=[];q.on('data',d=>{n+=d.length;if(n>40e6){no(new Error('too large'));q.destroy()}else c.push(d)});q.on('end',()=>ok(Buffer.concat(c).toString()));q.on('error',no)});
function setIcon(url){const m=/^data:image\/png;base64,([A-Za-z0-9+/=]{1,60000})$/.exec(url||'');if(!m)throw new Error('bad icon');const png=join(root,'app/icon.png');writeFileSync(png,Buffer.from(m[1],'base64'));
  execFileSync(join(root,'studio/.venv/bin/python'),['-m','wp2apps.icon',png,join(root,'app/icon.wp2icon')],{env:{...process.env,PYTHONPATH:join(root,'sdk/src')},stdio:'pipe'})}
// the long sounds go into a file of their own, built only when they change
function buildSounds(kind,{id,bytes}){const done=join(root,kind=='sounds'?'soundpack/BUILT':'soundpack/BUILT-'+kind),was=existsSync(done)?readFileSync(done,'utf8').trim().split(' '):[];if(!id)return null;if(was[0]==String(id)&&existsSync(join(root,'dist',was[1])))return was[1];
  writeFileSync(join(root,`soundpack/${kind}.bin`),bytes);let o;try{o=execFileSync('./build-sounds.sh',[kind],{cwd:root,timeout:300000,stdio:'pipe'}).toString()}catch(e){throw new Error('The sound file could not be built: '+String(e.stderr||e).trim().split('\n').slice(-4).join('\n'))}
  const name=`${kind}-v${/SOUNDS v(\d+)/.exec(o)[1]}.wp2app`;writeFileSync(done,id+' '+name);return name}
// the transformation sound travels with the aliens' shapes
function buildShapes({id,bytes}){const done=join(root,'soundpack/BUILT-shapes'),was=existsSync(done)?readFileSync(done,'utf8').trim().split(' '):[];if(was[0]==String(id)&&existsSync(join(root,'dist',was[1])))return was[1];
  writeFileSync(join(root,'soundpack/extra.bin'),bytes);let o;try{o=execFileSync('./build-sounds.sh',['extra'],{cwd:root,timeout:300000,stdio:'pipe'}).toString()}catch(e){throw new Error('The shapes file could not be built: '+String(e.stderr||e).trim().split('\n').slice(-4).join('\n'))}
  const name=`shapes-v${/SOUNDS v(\d+)/.exec(o)[1]}.wp2app`;writeFileSync(done,id+' '+name);return name}
const alienFiles=()=>(/ALIEN_IDS: &\[u32\] = &\[([\d,]*)\]/.exec(readFileSync(join(root,'app/src/clips.rs'),'utf8'))?.[1].match(/\d+/g)||[]).slice(0,3).filter(n=>n!='0').length;
const build=()=>new Promise((ok,no)=>execFile('./build.sh',{cwd:root,timeout:300000,maxBuffer:4e6},(e,o,s)=>{const m=/BUILT v(\d+) size (\d+)/.exec(o);m?ok({version:+m[1],size:+m[2]}):no(new Error((o+s).trim().split('\n').slice(-6).join('\n')||'the build failed'))}));
http.createServer(async(q,r)=>{try{
  if(!own.includes(q.headers.host))return send(r,403,{error:'local only'});
  if(q.method=='GET'){if(files[q.url])return send(r,200,readFileSync(join(here,files[q.url][0])),files[q.url][1]);
    if(q.url=='/project'){const f=['draft.json','project.json','sample.json'].map(n=>join(here,n)).find(existsSync);return send(r,200,f?JSON.stringify({...JSON.parse(readFileSync(f)),rev}):JSON.stringify({rev}))}
    // the newest built files, for the download buttons
    const newest=k=>readdirSync(join(root,'dist')).filter(n=>new RegExp(`^${k}-v\\d+\\.wp2app$`).test(n)).sort((a,b)=>+/\d+/.exec(b.slice(k.length))-+/\d+/.exec(a.slice(k.length)))[0]||null;
    if(q.url=='/built')return send(r,200,{sounds:newest('sounds'),aliens:CALL_FILES.slice(0,alienFiles()).map(newest),shapes:newest('shapes'),omnitrix:newest('omnitrix')});
    const d=/^\/download\/(sounds|aliens[23]?|shapes|omnitrix)$/.exec(q.url);if(d){const n=newest(d[1]);if(!n)return send(r,404,{error:'Build the watch file first.'});r.setHeader('content-disposition',`attachment; filename="${n}"`);return send(r,200,readFileSync(join(root,'dist',n)),'application/octet-stream')}
    if(q.url=='/rev')return send(r,200,{rev});return send(r,404,{error:'not found'})}
  // other websites must not be able to start a build
  if(q.method!='POST'||!own.some(h=>q.headers.origin=='http://'+h))return send(r,403,{error:'local only'});
  // unbuilt work, saved as the page changes
  if(q.url=='/draft'){const p=current(JSON.parse(await body(q)));if(!Array.isArray(p.sprites))throw new Error('bad draft');writeFileSync(join(here,'draft.json'),JSON.stringify({...p,draft:true}));return send(r,200,{ok:true,rev:++rev})}
  if(q.url=='/youtube')return send(r,200,await piece(root,JSON.parse(await body(q)),CALL_SECONDS),'application/octet-stream');
  if(q.url=='/simulate'){if(sim&&sim.exitCode===null)sim.kill();
    sim=spawn('./simulate.sh',['--store','app/target/sim-store','--fresh'],{cwd:root,stdio:'ignore'});sim.on('error',()=>{});return send(r,200,{ok:true})}
  if(q.url=='/build'){if(busy)return send(r,409,{error:'A build is already running.'});busy=true;
    const S=join(root,'app/src/sprites.rs'),C=join(root,'app/src/clips.rs'),I=join(root,'app/icon.wp2icon'),old=[readFileSync(S),readFileSync(C),readFileSync(I)];
    try{const p=current(JSON.parse(await body(q))),a=sprites(p.sprites,p.slate,p.side,p.after,p.transform?.length||0),b=clips(p);writeFileSync(S,a);writeFileSync(C,b);if(p.icon)setIcon(p.icon);
      const extra={sounds:buildSounds('sounds',pack(p)),aliens:aliens(p).files.map((f,i)=>buildSounds(CALL_FILES[i],f))},shapes=buildShapes(shapeData(p)),out={...await build(),...extra,shapes};writeFileSync(join(here,'project.json'),JSON.stringify(p));rmSync(join(here,'draft.json'),{force:true});return send(r,200,{...out,rev:++rev})}
    catch(e){writeFileSync(S,old[0]);writeFileSync(C,old[1]);writeFileSync(I,old[2]);throw e}finally{busy=false}}
  send(r,404,{error:'not found'})}catch(e){send(r,400,{error:String(e.message||e)})}
}).listen(PORT,'127.0.0.1',()=>console.log(`Xenoshift Studio: http://localhost:${PORT}`));
