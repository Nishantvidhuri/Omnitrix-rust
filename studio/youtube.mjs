// A piece of a YouTube video's sound, for the Studio. The whole sound is fetched once and kept in studio/youtube, so more pieces of the same video come at once.
import {execFile} from 'child_process';import {mkdirSync,readdirSync,rmSync,statSync,utimesSync} from 'fs';import {join} from 'path';
const KEEP=5,HOSTS=['youtube.com','www.youtube.com','m.youtube.com','music.youtube.com','youtu.be'];
export function videoId(link){let u;try{u=new URL(/^https?:/i.test(link)?link:'https://'+link)}catch{throw new Error('That is not a link.')}
  if(!HOSTS.includes(u.hostname.toLowerCase()))throw new Error('Paste a link from YouTube.');
  const id=u.hostname.toLowerCase()=='youtu.be'?u.pathname.split('/')[1]:u.searchParams.get('v')||/^\/(?:shorts|embed|live)\/([^/]+)/.exec(u.pathname)?.[1];
  if(!/^[\w-]{11}$/.test(id||''))throw new Error('That link has no video in it. Open the video on YouTube and copy its link.');return id}
const run=(cmd,args,o={})=>new Promise((ok,no)=>execFile(cmd,args,{timeout:180000,maxBuffer:8e6,...o},(e,out,err)=>e?no(Object.assign(new Error(String(err||e.message)),{code:e.code})):ok(out)));
const going=new Map(); // two pieces of one video wait for the same download
function whole(root,id){const dir=join(root,'studio/youtube'),find=()=>readdirSync(dir).find(n=>n.startsWith(id+'.')&&!/\.(part|ytdl|temp)/.test(n));mkdirSync(dir,{recursive:true});
  const have=find();if(have&&!going.has(id)){const f=join(dir,have),now=new Date;utimesSync(f,now,now);return Promise.resolve(f)}
  if(!going.has(id))going.set(id,(async()=>{try{
    await run(join(root,'studio/.venv/bin/python'),['-m','yt_dlp','--ignore-config','--no-playlist','--no-progress','-q','--no-warnings','--js-runtimes','node','-f','bestaudio/best','--match-filter','!is_live & duration<=?14400','--max-filesize','400M','--no-mtime','-o',join(dir,id+'.%(ext)s'),'--','https://www.youtube.com/watch?v='+id]);
    const got=find();if(!got)throw new Error('the video is live or too long');
    readdirSync(dir).map(n=>join(dir,n)).sort((a,b)=>statSync(b).mtimeMs-statSync(a).mtimeMs).slice(KEEP).forEach(f=>rmSync(f));return join(dir,got)}
    catch(e){const why=String(e.message).split('\n').filter(l=>/ERROR|live or/.test(l)).pop()||String(e.message).trim().split('\n').pop();throw new Error('YouTube did not give the sound: '+why.replace(/^ERROR:\s*(\[[^\]]*\]\s*)?([\w-]{11}:\s*)?/,'').slice(0,240))}finally{going.delete(id)}})());
  return going.get(id)}
/// From second `from` to `to`, as 16 kHz mono 16-bit samples.
export async function piece(root,{url,from,to},longest){if(typeof url!='string'||url.length>500||!Number.isFinite(from)||!Number.isFinite(to)||from<0)throw new Error('bad request');
  if(to<=from)throw new Error('The end time must be after the start time.');if(to-from>longest+.01)throw new Error(`An alien sound can be up to ${longest} seconds.`);
  const file=await whole(root,videoId(url)),pcm=await run('ffmpeg',['-v','error','-nostdin','-ss',String(from),'-i',file,'-t',String(to-from),'-vn','-ac','1','-ar','16000','-f','s16le','-'],{encoding:'buffer'});
  if(pcm.length<1600)throw new Error('The video is shorter than that time.');return pcm}
