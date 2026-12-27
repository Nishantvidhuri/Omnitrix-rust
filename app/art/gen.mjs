// Renders ../../art.mjs into ../src/sprites.rs: 248x248, 16 colours, run-length rows. Run: node gen.mjs
import {writeFileSync,readFileSync,mkdtempSync,rmSync} from 'fs';import {execFileSync} from 'child_process';import {tmpdir} from 'os';import {join,dirname} from 'path';import {fileURLToPath} from 'url';import {inflateSync} from 'zlib';
import {faces} from '../../art.mjs';
import {sprites,clips} from '../../studio/emit.mjs';
const CH='/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',S=248,here=dirname(fileURLToPath(import.meta.url));
// The default screen: three broad petals meeting at a glowing core, edge to edge.
const petal='<path d="M-14-20C-92-62-104-150-40-226C52-222 112-150 84-84C68-50 40-30 14-20Z" fill="#ff6a2b"/>';
const emblem=()=>`<circle r="233" fill="#000"/>`+[0,120,240].map(a=>`<g transform="rotate(${a})">${petal}</g>`).join('')+'<circle r="40" fill="#000"/><circle r="27" fill="#ffe3c9"/>';
const all={...faces,emblem:{c:'#ff6a2b',d:'#000',art:emblem}},ks=Object.keys(all),B=466,dim=k=>k=='emblem'?B:S,off=k=>S*ks.indexOf(k);
const W=S*(ks.length-1)+B;const t=mkdtempSync(join(tmpdir(),'xs-'));
const defs='<defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop stop-color="#ffb35c"/><stop offset="1" stop-color="#f0436a"/></linearGradient></defs>';
writeFileSync(join(t,'a.html'),`<style>*{margin:0}body{background:#000}svg{display:block}</style><svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${B}">${defs}${ks.map((k,i)=>`<g transform="translate(${off(k)+dim(k)/2},${dim(k)/2})">${all[k].art(all[k].c,all[k].d)}</g>`).join('')}</svg>`);
execFileSync(CH,['--headless=new','--disable-gpu','--hide-scrollbars','--force-device-scale-factor=1','--force-color-profile=srgb',`--user-data-dir=${join(t,'u')}`,`--window-size=${W},${B}`,`--screenshot=${join(t,'o.png')}`,'file://'+join(t,'a.html')],{stdio:'ignore',timeout:60000});
// minimal PNG reader (8-bit RGB/RGBA)
const b=readFileSync(join(t,'o.png'));let p=8,w,h,ct,id=[];while(p<b.length){const n=b.readUInt32BE(p),ty=b.toString('latin1',p+4,p+8),d=b.subarray(p+8,p+8+n);if(ty=='IHDR'){w=d.readUInt32BE(0);h=d.readUInt32BE(4);ct=d[9]}if(ty=='IDAT')id.push(d);p+=12+n}
const bp=ct==6?4:3,raw=inflateSync(Buffer.concat(id)),st=w*bp,px=Buffer.alloc(st*h);
for(let y=0;y<h;y++){const f=raw[y*(st+1)];for(let i=0;i<st;i++){const a=i>=bp?px[y*st+i-bp]:0,u=y?px[(y-1)*st+i]:0,c=y&&i>=bp?px[(y-1)*st+i-bp]:0;const pa=Math.abs(u-c),pb=Math.abs(a-c),pc=Math.abs(a+u-2*c);const pr=[0,a,u,(a+u)>>1,pa<=pb&&pa<=pc?a:pb<=pc?u:c][f];px[y*st+i]=raw[y*(st+1)+1+i]+pr}}
try{rmSync(t,{recursive:true,force:true})}catch{}
const c565=(r,g,b)=>(r>>3)<<11|(g>>2)<<5|b>>3,rgb=c=>[(c>>11)<<3,(c>>5&63)<<2,(c&31)<<3];
const list=ks.filter(k=>k!='core').map(k=>{const D=dim(k),im=[],cnt=new Map();for(let y=0;y<D;y++)for(let x=0;x<D;x++){const o=y*st+(off(k)+x)*bp,c=c565(px[o],px[o+1],px[o+2]);im.push(c);cnt.set(c,(cnt.get(c)||0)+1)}
 const pal=[0,...[...cnt].filter(e=>e[0]).sort((a,b)=>b[1]-a[1]).slice(0,15).map(e=>e[0])];while(pal.length<16)pal.push(0);
 const near=new Map(),idx=c=>{if(!near.has(c)){const q=rgb(c);let best=0,bd=1e9;pal.forEach((v,i)=>{const r=rgb(v),d=(r[0]-q[0])**2+(r[1]-q[1])**2+(r[2]-q[2])**2;if(d<bd){bd=d;best=i}});near.set(c,best)}return near.get(c)};
 const rows=[],runs=[];for(let y=0;y<D;y++){rows.push(runs.length);let x=0;while(x<D){const i=idx(im[y*D+x]);let l=1;while(x+l<D&&l<16&&idx(im[y*D+x+l])==i)l++;runs.push(i<<4|l-1);x+=l}}
 const [r,g,bb]=all[k].c.match(/\w\w/g).map(v=>parseInt(v,16));
 return {name:k=='emblem'?'DEFAULT':k.toUpperCase(),accent:c565(r,g,bb),pal,size:D,full:k=='emblem',cut:true,rows,runs}});
list.unshift(list.pop()); // the symbol first
writeFileSync(join(here,'../../studio/defaults.json'),JSON.stringify(list));
writeFileSync(join(here,'../src/sprites.rs'),sprites(list));writeFileSync(join(here,'../src/clips.rs'),clips({}));
console.log('default art bytes',list.reduce((n,s)=>n+s.runs.length+2*s.size+32,0));
