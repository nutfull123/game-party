// Cloudflare D1 adapter. State, game rules, validation and player views run in Rust/WASM.
import wasmModule from './party_play_core_bg.wasm';
import { initSync, apply } from './party_play_core.js';
initSync({ module: wasmModule });
const allowedOrigins=new Set(['https://nutfull123.github.io','https://game-party-gules.vercel.app','https://game-party-pz3dhzid1-nutfull123s-projects.vercel.app','https://game-party-nutfull123s-projects.vercel.app','https://game-party-git-main-nutfull123s-projects.vercel.app','https://game-party-git-rust-migration-nutfull123s-projects.vercel.app']);
const cors = {'Access-Control-Allow-Methods':'POST, OPTIONS','Access-Control-Allow-Headers':'Content-Type','Vary':'Origin','Cache-Control':'no-store'};

const random=()=>crypto.getRandomValues(new Uint32Array(1))[0];
const codeGen=()=>Array.from(crypto.getRandomValues(new Uint8Array(6)),n=>'ABCDEFGHJKLMNPQRSTUVWXYZ23456789'[n%32]).join('');
function update(row, body, now, code){return JSON.parse(apply(row?.state||'',JSON.stringify(body),now,random(),crypto.randomUUID(),crypto.randomUUID(),code))}
export default {
 async fetch(request,env){
  const url=new URL(request.url);
  const origin=request.headers.get('Origin');const headers={...cors}; if(origin&&allowedOrigins.has(origin))headers['Access-Control-Allow-Origin']=origin;
  const reply=(body,status=200)=>Response.json(body,{status,headers});
  const error=(message,status=400)=>reply({error:message},status);
  if(url.pathname!=='/api/room')return Response.redirect('https://game-party-gules.vercel.app/'+url.search,302);
  if(request.method==='OPTIONS')return new Response(null,{status:204,headers});
  if(request.method!=='POST')return error('Method not allowed',405);
  try{
   const text=await request.text();if(text.length>8192)return error('คำขอยาวเกินไป',413);
   const body=JSON.parse(text),db=env.DB,action=String(body.action||'').trim(),now=Date.now();
   if(!db)return error('ฐานข้อมูลยังไม่พร้อม',503);
   if(action==='create'){
    for(let i=0;i<5;i++){const code=codeGen(),out=update(null,body,now,code);if(out.status!==200)return reply(out.body,out.status);
     const r=await db.prepare('INSERT OR IGNORE INTO party_rooms(code,state,version,updated) VALUES(?,?,0,?)').bind(code,JSON.stringify(out.state),now).run();
     if(r.meta.changes===1)return reply(out.body)}
    return error('สร้างห้องไม่สำเร็จ ลองอีกครั้ง',503)
   }
   const code=String(body.code||'').trim().toUpperCase();if(!/^[A-Z2-9]{6}$/.test(code))return error('รหัสห้องต้องมี 6 ตัวอักษร');
   for(let i=0;i<8;i++){
    const row=await db.prepare('SELECT state,version FROM party_rooms WHERE code=? AND updated>?').bind(code,Date.now()-86400000).first();
    const out=update(row,body,Date.now(),code);
    if(out.status!==200)return reply(out.body,out.status);
    if(out.delete){const r=await db.prepare('DELETE FROM party_rooms WHERE code=? AND version=?').bind(code,row.version).run();if(r.meta.changes!==1)continue}
    else if(out.state){const r=await db.prepare('UPDATE party_rooms SET state=?,version=version+1,updated=? WHERE code=? AND version=?').bind(JSON.stringify(out.state),Date.now(),code,row.version).run();if(r.meta.changes!==1)continue}
    return reply(out.body);
   }return error('มีการเปลี่ยนแปลงพร้อมกัน กรุณาลองใหม่',409)
  }catch(e){console.error('room adapter',e);return error('เชื่อมต่อห้องไม่ได้ กรุณาลองใหม่',500)}
 }
};
