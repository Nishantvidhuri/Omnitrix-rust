// Pictures to 16-colour run-length rows, sound to IMA ADPCM. Pure, shared by the page and the tests.
export const LIMIT=131072;
export const to565=(r,g,b)=>(r>>3)<<11|(g>>2)<<5|b>>3;
export const from565=c=>[(c>>11)*255/31|0,(c>>5&63)*255/63|0,(c&31)*255/31|0];
/// A plain shape's rows as half bytes, for `shape` in app/src/view.rs: how far each edge moved since the row above.
export function tight(s){const runs=[],rows=[];let prev=null,nib=[];const flush=()=>{for(let i=0;i<nib.length;i+=2)runs.push(nib[i]|(nib[i+1]||0)<<4);nib=[]};
  for(let y=0;y<s.size;y++){if(y%8===0){flush();rows.push(runs.length);prev=null}
    let e=[],i=s.rows[y],x=0,c=0;while(x<s.size){const v=s.runs[i++];if(v>>7!==c){e.push(x);c=v>>7}x+=(v&127)+1}if(c)e.push(s.size);
    while(e.length>28){let b=0;for(let k=1;k<e.length-1;k++)if(e[k+1]-e[k]<e[b+1]-e[b])b=k;e.splice(b,2)} // the thinnest part goes
    if(prev&&prev.length===e.length&&e.every((v,k)=>Math.abs(v-prev[k])<=6))nib.push(...(e.length?e.map((v,k)=>v-prev[k]+6):[0]));
    else{nib.push(15,e.length/2);for(const v of e){nib.push(v&15,v>>4&15);if(s.size>255)nib.push(v>>8)}}prev=e}
  flush();return{runs,rows}}
/// A plain shape finer than the screen, for app/src/shapes.rs: `px` is 4 * side square, every other row counts. Each row's
/// black starts and ends as half bytes: how far each moved since the row above plus 7, or 15 and all anew; the starts of
/// every eighth row stand in front.
export function fine(px,side){const W=side*4,nib=[],heads=[];let prev=null;
  for(let y=0;y<side*2;y++){if(y%8==0){if(nib.length%2)nib.push(0);heads.push(nib.length/2);prev=null}
    const e=[],o=(y*2)*W*4,q=o+W*4;let c=false;for(let x=0;x<W;x++){const v=px[o+x*4+3]+px[q+x*4+3]>=256;if(v!==c){e.push(x);c=v}}if(c)e.push(W);
    for(let i=0;i+1<e.length;)if(e[i+1]-e[i]<2)e.splice(i,2);else i++; // dust
    while(e.length>30){let b=0;for(let k=1;k<e.length-1;k++)if(e[k+1]-e[k]<e[b+1]-e[b])b=k;e.splice(b,2)} // the thinnest part goes
    if(prev&&prev.length===e.length&&e.every((v,k)=>Math.abs(v-prev[k])<=7))nib.push(...(e.length?e.map((v,k)=>v-prev[k]+7):[0]));
    else{nib.push(15,e.length/2);for(const v of e)nib.push(v&15,v>>4&15,v>>8)}prev=e}
  const out=heads.flatMap(h=>[h&255,h>>8]);for(let i=0;i<nib.length;i+=2)out.push(nib[i]|(nib[i+1]||0)<<4);return out}
export const SHAPE_MOST=10000; // two of them fit into the app's memory at once (shapes.rs)
export const spriteBytes=s=>s.fine?80:(s.long?tight(s).runs.length:s.runs.length)+2*Math.ceil(s.rows.length/8)+32+40;
function palette(px,k){ // k colours besides black, by k-means over the colours used
  const cnt=new Map();for(let i=0;i<px.length;i+=4)if(px[i+3]>127){const c=to565(px[i],px[i+1],px[i+2]);if(c)cnt.set(c,(cnt.get(c)||0)+1)}
  const cs=[...cnt].sort((a,b)=>b[1]-a[1]).slice(0,4000).map(([c,n])=>[...from565(c),n]);if(!cs.length)return[];
  const d=(a,b)=>(a[0]-b[0])**2*2+(a[1]-b[1])**2*4+(a[2]-b[2])**2,m=[cs[0].slice(0,3)];
  const best=cs.map(c=>d(c,m[0]));
  while(m.length<Math.min(k,cs.length)){let bi=0,bv=-1;cs.forEach((c,i)=>{const v=best[i]*Math.sqrt(c[3]);if(v>bv){bv=v;bi=i}});if(bv<=0)break;const n=cs[bi].slice(0,3);m.push(n);cs.forEach((c,i)=>best[i]=Math.min(best[i],d(c,n)))}
  for(let it=0;it<6;it++){const s=m.map(()=>[0,0,0,0]);for(const c of cs){let b=0,bd=1e9;m.forEach((q,i)=>{const v=d(c,q);if(v<bd){bd=v;b=i}});for(let j=0;j<3;j++)s[b][j]+=c[j]*c[3];s[b][3]+=c[3]}s.forEach((q,i)=>{if(q[3])m[i]=[q[0]/q[3],q[1]/q[3],q[2]/q[3]]})}
  return m.map(q=>to565(...q.map(Math.round)));
}
/// `clear`: colour 0 means see-through and black gets its own entry.
export function encode(px,size,colours,clear=false){
  const pal=clear?[0,0,...palette(px,colours-2)]:[0,...palette(px,colours-1)];while(pal.length<16)pal.push(0);
  // a plain black shape: the bits for the colour go to the length, so the same space holds a finer picture
  const long=clear&&pal.every(c=>Math.max(...from565(c))<34),bits=long?7:4,most=1<<bits;if(long)pal.fill(0);
  const rgb=pal.map(from565),memo=new Map(),rows=[],runs=[];
  const idx=i=>{if(px[i+3]<128)return 0;if(long)return 1;const c=to565(px[i],px[i+1],px[i+2]);if(!memo.has(c)){const q=from565(c);let b=0,bd=1e9;for(let j=clear?1:0;j<colours;j++){const v=(rgb[j][0]-q[0])**2*2+(rgb[j][1]-q[1])**2*4+(rgb[j][2]-q[2])**2;if(v<bd){bd=v;b=j}}memo.set(c,b)}return memo.get(c)};
  for(let y=0;y<size;y++){rows.push(runs.length);const r=[];for(let x=0;x<size;x++){const dx=x+.5-size/2,dy=y+.5-size/2;r.push(idx((y*size+x)*4))}
    for(let x=0;x<size;){let l=1;while(x+l<size&&l<most&&r[x+l]===r[x])l++;runs.push(r[x]<<bits|l-1);x+=l}}
  return{pal,size,rows,runs,long};
}
export const LADDER=full=>full?[[466,16],[466,8],[350,16],[350,8],[233,16],[233,8],[233,5],[155,16],[155,6],[116,16],[116,5],[78,16],[78,6],[58,6]]:[[248,16],[248,8],[186,16],[186,8],[124,16],[124,8],[124,5],[83,16],[83,6],[62,6]];
export const LADDER_AT=side=>[1,.8,.7,.62,.56,.5,.45,.4,.32,.25,.2].flatMap(k=>[16,8,5].map(c=>[Math.max(16,Math.round(side*k)),c]));
export function decode(s,clear=false){const bits=s.long?7:4,rest=(1<<bits)-1;const o=new Uint8ClampedArray(s.size*s.size*4);let p=0;for(let y=0;y<s.size;y++){let at=s.rows[y],x=0;while(x<s.size){const r=s.runs[at++],c=from565(s.pal[r>>bits]);for(let l=(r&rest)+1;l--;x++){o[p++]=c[0];o[p++]=c[1];o[p++]=c[2];o[p++]=clear&&!(r>>bits)?0:255}}}return o}
const STEP=[7,8,9,10,11,12,13,14,16,17,19,21,23,25,28,31,34,37,41,45,50,55,60,66,73,80,88,97,107,118,130,143,157,173,190,209,230,253,279,307,337,371,408,449,494,544,598,658,724,796,876,963,1060,1166,1282,1411,1552,1707,1878,2066,2272,2499,2749,3024,3327,3660,4026,4428,4871,5358,5894,6484,7132,7845,8630,9493,10442,11487,12635,13899,15289,16818,18500,20350,22385,24623,27086,29794,32767],ADJ=[-1,-1,-1,-1,2,4,6,8],cl=(v,a,b)=>Math.max(a,Math.min(b,v));
const next=(st,c)=>{const s=STEP[st.i];let d=s>>3;if(c&1)d+=s>>2;if(c&2)d+=s>>1;if(c&4)d+=s;st.p=cl(st.p+(c&8?-d:d),-32768,32767);st.i=cl(st.i+ADJ[c&7],0,88);return st.p};
// Keeps the 24 best ways to go on at every sample instead of only the nearest step: less hiss in the same size.
export function adpcm(pcm){const N=pcm.length,K=24;if(!N)return [];const from=new Uint8Array(N*K),code=new Uint8Array(N*K);let S=[{p:0,i:0,e:0}];
  for(let n=0;n<N;n++){const x=pcm[n],all=[];
    for(let k=0;k<S.length;k++){const o=S[k],s=STEP[o.i],d=x-o.p,m=Math.min(7,Math.max(0,Math.floor(Math.abs(d)*4/s))),g=d<0?8:0;
      for(const c of m?m<7?[m,m-1,m+1]:[7,6]:[0,1,8]){const q={p:o.p,i:o.i};next(q,c==8?g^8:c|g);all.push({p:q.p,i:q.i,e:o.e+(x-q.p)**2,k,c:c==8?g^8:c|g})}}
    all.sort((a,b)=>a.e-b.e);const seen=new Set();S=[];for(const q of all){const id=q.p*128+q.i;if(seen.has(id))continue;seen.add(id);from[n*K+S.length]=q.k;code[n*K+S.length]=q.c;S.push(q);if(S.length==K)break}}
  const out=new Array(N+1>>1).fill(0);for(let n=N-1,k=0;n>=0;n--){out[n>>1]|=code[n*K+k]<<(n&1)*4;k=from[n*K+k]}return out}
export function unadpcm(b){const st={p:0,i:0},o=[];for(const v of b)o.push(next(st,v&15),next(st,v>>4));return o}
/// Trims silence, caps the length, fades the end and lifts it to the loudest level the watch plays cleanly.
export function shapeSound(f,maxSeconds){let peak=0;for(const v of f)peak=Math.max(peak,Math.abs(v));if(peak<.001)throw new Error('That sound is silent.');
  let a=0,b=f.length;while(a<b&&Math.abs(f[a])<peak*.02)a++;while(b>a&&Math.abs(f[b-1])<peak*.02)b--;b=Math.min(b,a+Math.round(maxSeconds*16000));
  const n=b-a,fade=Math.min(320,n),o=[];for(let i=0;i<n;i++)o.push(Math.round(f[a+i]/peak*16000*Math.min(1,(n-i)/fade)));return o}

// A two-colour drawing (466 x 466 RGBA) as outlines: bands of [last row, edges, then each edge's x at the band's first and last row].
// Everything outside the round screen is ignored, so a watermark in a corner does not count.
export function trace(px){
  const N=466,rows=[];let r=0,g=0,b=0,k=0;
  for(let y=0;y<N;y++){const h=Math.sqrt(Math.max(0,233*233-(y+.5-233)**2)),L=Math.ceil(233-h),R=Math.floor(233+h),on=[];
    for(let x=L;x<R;x++){const i=(y*N+x)*4,lit=px[i+3]>127&&Math.max(px[i],px[i+1],px[i+2])>95;on.push(lit);if(lit){r+=px[i];g+=px[i+1];b+=px[i+2];k++}}
    let e=[];for(let i=0;i<on.length;i++)if(on[i]!==(i?on[i-1]:false))e.push(i?L+i:0);if(on.at(-1))e.push(N);
    for(let i=0;i+1<e.length;)if(e[i+1]-e[i]<3)e.splice(i,2);else i++; // dust
    rows.push(e)}
  return {bands:bandsOf(rows),colour:k?[r/k,g/k,b/k]:[0,0,0],lit:k}}
function bandsOf(rows){const N=466,out=[],fits=(a,z)=>{for(let y=a+1;y<z;y++)for(let i=0;i<rows[a].length;i++)if(Math.abs(rows[a][i]+(rows[z][i]-rows[a][i])*(y-a)/(z-a)-rows[y][i])>1.3)return false;return true};
  for(let a=0;a<N;){let z=a;while(z+1<N&&rows[z+1].length===rows[a].length&&fits(a,z+1))z++;out.push(z,rows[a].length);rows[a].forEach((x,i)=>out.push(x,rows[z][i]));a=z+1}
  return out}
function rowsOf(b){const rows=[];let at=0,y=0;while(at<b.length){const last=b[at],n=b[at+1],first=y;for(;y<=last;y++)rows.push(Array.from({length:n},(_,i)=>{const p=b[at+2+i*2],q=b[at+3+i*2];return p+(q-p)*(y-first)/Math.max(1,last-first)}));at+=2+n*2}return rows}
/// Pictures on the way from the default face to the opening's first one: each row's edges move over. [] when the shapes do not match.
export const LEAD=6;
function lead(a,b){const N=466,A=rowsOf(a),B=rowsOf(b),out=[];
  for(let k=1;k<=LEAD;k++){const t=k/(LEAD+1),rows=[];
    for(let y=0;y<N;y++){const h=Math.sqrt(Math.max(0,233*233-(y+.5-233)**2)),L=Math.ceil(233-h),R=Math.floor(233+h),on=e=>e.map(x=>Math.max(L,Math.min(R,x)));let p=on(A[y]),q=on(B[y]);
      const flat=e=>e.map((_,i)=>(e[i&~1]+e[i|1])/2);if(!p.length)p=flat(q);else if(!q.length)q=flat(p);if(p.length!==q.length)return [];
      const e=p.map((x,i)=>Math.round(x+(q[i]-x)*t)).map(x=>x<=L?0:x>=R?N:x);for(let i=0;i+1<e.length;)if(e[i+1]-e[i]<1)e.splice(i,2);else i+=2;rows.push(e)}
    out.push(bandsOf(rows))}
  return out}
/// The opening as it plays: from the default face's shape and colour to the slate's colour.
/// Is the slate just the animation's last shape in one colour? Then the watch draws that clean shape, and nothing jumps at the end.
function plainSlate(slate,last,ink){if(!slate)return false;const N=slate.size,px=decode(slate),rows=rowsOf(last);let off=0,all=0;
  for(let y=0;y<N;y++)for(let x=0;x<N;x++){const X=(x+.5)*466/N,Y=(y+.5)*466/N;if((X-233)**2+(Y-233)**2>231**2)continue;const e=rows[Math.floor(Y)];let on=false;for(let i=0;i+1<e.length;i+=2)if(X>=e[i]&&X<e[i+1])on=true;
    const i=(y*N+x)*4;all++;if([0,1,2].some(c=>Math.abs(px[i+c]-(on?ink[c]:0))>60))off++}
  return off<all*.025}
export function joined({opening,face,slate}){if(!opening)return null;const first=face?lead(face.bands,opening.frames[0]):[],frames=[...first,...opening.frames],own=from565(opening.ink),near=c=>c.every((v,i)=>Math.abs(v-own[i])<90);
  let end=own;if(slate){const px=decode(slate),s=[0,0,0,0];for(let i=0;i<px.length;i+=4)if(Math.max(px[i],px[i+1],px[i+2])>95){for(let c=0;c<3;c++)s[c]+=px[i+c];s[3]++}const c=s.slice(0,3).map(v=>v/s[3]);if(s[3]&&near(c))end=c}
  const start=first.length?from565(face.ink):own;
  return {frames,lead:first.length,plain:near(end)&&plainSlate(slate,frames.at(-1),end),inks:frames.map((_,i)=>to565(...start.map((v,c)=>Math.round(v+(end[c]-v)*(frames.length<2?1:i/(frames.length-1))))))}}
export const openingBytes=o=>o?o.frames.reduce((n,f)=>n+f.length*2+8,0):0;

/// Keeps every k-th sample, to make long sounds fit; the tones that no longer fit go first so they do not fold back.
export function thin(p,k){if(k===1)return p;const R=12*k,w=[];let sum=0;for(let i=-R;i<=R;i++){const x=i*.92/k,v=(i?Math.sin(Math.PI*x)/(Math.PI*x):1)*(.5+.5*Math.cos(Math.PI*i/(R+1)));w.push(v);sum+=v}
  return Array.from({length:Math.floor(p.length/k)},(_,n)=>{let v=0;for(let i=-R;i<=R;i++)v+=(p[n*k+i]||0)*w[i+R];return Math.max(-32768,Math.min(32767,Math.round(v/sum)))})}
/// How far each sound of a saved project is thinned out.
export const everyOf=p=>({change:1,transform:p.transformSlow?2:1,cooldown:p.cooldownSlow?2:1,ready:1,...p.every});

/// This sound lives in the watch's storage, brought there by the sound file; the app only knows where it is.
export const STORED=['cooldown'];
/// What the sound file can carry.
export const PACK=112000;
/// The aliens' own sounds, always at full rate, fill up to three files of their own, one after the other.
export const CALL_SECONDS=10,CALL_FILES=['aliens','aliens2','aliens3'];
export function calls(list=[]){const clips=list.map(v=>v?.full||[]),sum=clips.reduce((n,f)=>n+f.length,0),files=Math.ceil(sum/PACK);
  if(files>CALL_FILES.length)throw new Error(`The alien sounds are ${Math.ceil((sum-CALL_FILES.length*PACK)/8000)} seconds too long together. Use shorter times.`);
  return {files,seconds:sum/8000,clips}}
