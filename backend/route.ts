import { env } from 'cloudflare:workers';
export const dynamic='force-dynamic';
type Mode='taboo'|'chain'|'category'|'spy';
type Player={id:string;token:string;name:string;score:number};
type State={host:string;players:Player[];mode:Mode;phase:'lobby'|'playing'|'vote'|'result';round:number;max:number;seconds:number;until:number;turn:number;words:{word:string;by:string}[];prompt:string;secrets:Record<string,string>;spy:string;votes:Record<string,string>;hits:string[];winner:string;verdict:string;};
const taboo='กิน,ไม่,ใช่,จริง,โอเค,อะไร,ทำไม,เพื่อน,มาก,นอน,ไป,มา,ชอบ,บ้าน,ได้,แล้ว,คน,ดี,หิว,รู้,เกม,วันนี้,เงิน,ใช่ไหม,ข้าว,แมว,น้ำ,พรุ่งนี้,สนุก,อร่อย,โทรศัพท์,เพลง,น่ารัก,ร้อน,เหนื่อย,อยาก,สวย,สุดยอด,หัวเราะ,เวลา'.split(',');
const seeds='ทะเล,สนามบิน,แมว,ความฝัน,รถไฟ,โรงเรียน,กาแฟ,ตลาด,ภูเขา,พระจันทร์,ฝน,ดอกไม้,หนังสือ,ห้องครัว,งานวันเกิด,แม่น้ำ'.split(',');
const categories='ผลไม้,ชื่อสัตว์,เมนูอาหารไทย,จังหวัดในประเทศไทย,ของในห้องครัว,อาชีพ,กีฬาต่าง ๆ,ของในโรงเรียน,เครื่องดื่ม,ยานพาหนะ,ของในกระเป๋า,ของสีแดง,ชื่อประเทศ,ของในห้องนอน'.split(',');
const spies=[['กาแฟ','ชา'],['แมว','สุนัข'],['ทะเล','สระว่ายน้ำ'],['รถไฟ','รถเมล์'],['มะม่วง','สับปะรด'],['พิซซ่า','เบอร์เกอร์'],['แบดมินตัน','เทนนิส'],['โรงเรียน','มหาวิทยาลัย'],['พระจันทร์','ดวงอาทิตย์'],['ไอศกรีม','น้ำแข็งไส'],['หมอน','ผ้าห่ม'],['ภูเขา','น้ำตก']];
const pick=<T,>(a:T[])=>a[Math.floor(Math.random()*a.length)];
const shuffle=<T,>(a:T[])=>{const b=[...a];for(let i=b.length-1;i>0;i--){const j=Math.floor(Math.random()*(i+1));[b[i],b[j]]=[b[j],b[i]]}return b};
const id=()=>crypto.randomUUID();
const clean=(s:unknown,n=24)=>typeof s==='string'?s.trim().replace(/\s+/g,' ').slice(0,n):'';
const cors={'Access-Control-Allow-Origin':'https://nutfull123.github.io','Access-Control-Allow-Methods':'POST, OPTIONS','Access-Control-Allow-Headers':'Content-Type','Vary':'Origin'};
export function OPTIONS(){return new Response(null,{status:204,headers:cors})}
const reply=(data:any,status=200)=>Response.json(data,{status,headers:{'Cache-Control':'no-store',...cors}});
const error=(s:string,status=400)=>reply({error:s},status);
const codeGen=()=>Array.from(crypto.getRandomValues(new Uint8Array(6)),n=>'ABCDEFGHJKLMNPQRSTUVWXYZ23456789'[n%32]).join('');
const modes=['taboo','chain','category','spy'];
const db=()=>{if(!env.DB)throw Error('ฐานข้อมูลยังไม่พร้อม');return env.DB};
function view(s:State,me:Player,code:string){
 const {secrets,spy,votes,...state}=s;
 return {...state,code,me:me.id,players:s.players.map(({token,...p})=>p),secrets:s.mode==='taboo'&&s.phase==='playing'?Object.fromEntries(Object.entries(secrets).filter(([k])=>k!==me.id)):s.phase==='result'?secrets:s.mode==='spy'&&['playing','vote'].includes(s.phase)?{[me.id]:secrets[me.id]}:{},spy:s.phase==='result'?spy:'',votes:s.phase==='result'?votes:{},voted:Object.hasOwn(votes,me.id),voteCount:Object.keys(votes).length,now:Date.now()};
}
function start(s:State){
 s.phase='playing';s.round++;s.turn=(s.round-1)%s.players.length;s.words=[];s.hits=[];s.votes={};s.secrets={};s.winner='';s.verdict='';s.spy='';s.until=Date.now()+s.seconds*1000;
 if(s.mode==='taboo'){const list=shuffle(taboo);s.players.forEach((p,i)=>s.secrets[p.id]=list[i%list.length]);s.prompt='ชวนเพื่อนคุยให้หลุดคำต้องห้าม'}
 if(s.mode==='chain'){s.prompt=pick(seeds);s.words=[{word:s.prompt,by:''}]}
 if(s.mode==='category')s.prompt=pick(categories);
 if(s.mode==='spy'){const pair=pick(spies);s.spy=pick(s.players).id;s.players.forEach(p=>s.secrets[p.id]=p.id===s.spy?pair[1]:pair[0]);s.prompt='พูดใบ้เกี่ยวกับคำของคุณ โดยไม่บอกคำตรง ๆ'}
}
function finish(s:State){
 if(s.phase==='result')return;
 if(s.mode==='spy'){
   const count:Record<string,number>={};Object.values(s.votes).forEach(v=>count[v]=(count[v]||0)+1);
   const sorted=Object.entries(count).sort((a,b)=>b[1]-a[1]);const caught=sorted.length>0&&sorted[0][0]===s.spy&&(sorted.length===1||sorted[0][1]>sorted[1][1]);
   s.winner=caught?'ทีมผู้เล่น':'สายลับ';s.verdict=caught?'จับสายลับได้สำเร็จ!':'สายลับรอดการจับกุม!';s.players.forEach(p=>{if(caught?p.id!==s.spy:p.id===s.spy)p.score+=2});
 }else if(s.mode==='taboo'){s.players.forEach(p=>{if(!s.hits.includes(p.id))p.score++});s.verdict='รอบนี้จบแล้ว! คนที่ไม่หลุดคำได้ +1 คะแนน'}
 else{s.verdict='หมดเวลา! ทุกคำที่ส่งสำเร็จได้ +1 คะแนน'}
 s.phase='result';s.until=0;
}
function tick(s:State){if(s.phase==='playing'&&Date.now()>=s.until){if(s.mode==='spy'){s.phase='vote';s.until=Date.now()+45000}else finish(s);return true}if(s.phase==='vote'&&Date.now()>=s.until){finish(s);return true}return false}
async function get(code:string){return db().prepare('SELECT state,version FROM party_rooms WHERE code=? AND updated>?').bind(code,Date.now()-86400000).first<{state:string;version:number}>()}
async function save(code:string,s:State,version:number){const r=await db().prepare('UPDATE party_rooms SET state=?,version=version+1,updated=? WHERE code=? AND version=?').bind(JSON.stringify(s),Date.now(),code,version).run();return r.meta.changes===1}
export async function POST(req:Request){
 try{
 const b=await req.json() as any;const action=clean(b.action); const code=clean(b.code,6).toUpperCase();const token=clean(b.token,80);
 if(action==='create'){
  const name=clean(b.name);if(!name)return error('กรุณาใส่ชื่อ');
  const p={id:id(),token:id(),name,score:0};
  const s:State={host:p.id,players:[p],mode:'taboo',phase:'lobby',round:0,max:3,seconds:60,until:0,turn:0,words:[],prompt:'',secrets:{},spy:'',votes:{},hits:[],winner:'',verdict:''};
  for(let i=0;i<5;i++){const c=codeGen();const r=await db().prepare('INSERT OR IGNORE INTO party_rooms(code,state,version,updated) VALUES(?,?,0,?)').bind(c,JSON.stringify(s),Date.now()).run();if(r.meta.changes)return reply({room:view(s,p,c),token:p.token})}return error('สร้างห้องไม่สำเร็จ ลองอีกครั้ง',503)
 }
 if(!/^[A-Z2-9]{6}$/.test(code))return error('รหัสห้องต้องมี 6 ตัวอักษร');
 for(let retry=0;retry<8;retry++){
  const row=await get(code);if(!row)return error('ไม่พบห้องนี้ หรือห้องหมดอายุ',404);
  const s:State=JSON.parse(row.state);let changed=tick(s);let p=s.players.find(p=>p.token===token);
  if(action==='join'&&!p){
   if(s.phase!=='lobby')return error('เกมเริ่มแล้ว รอเจ้าของห้องกลับล็อบบี้');
   if(s.players.length>=20)return error('ห้องเต็มแล้ว (20 คน)');
   const name=clean(b.name);if(!name)return error('กรุณาใส่ชื่อ');
   if(s.players.some(p=>p.name.toLowerCase()===name.toLowerCase()))return error('ชื่อนี้มีคนใช้แล้ว');
   p={id:id(),token:id(),name,score:0};s.players.push(p);changed=true;
  }else if(!p)return error('กรุณาเข้าห้องก่อน',403);
  const host=s.host===p.id;
  if(!['state','join'].includes(action)){
    if(['settings','start','next','end','lobby','reject','kick'].includes(action)&&!host)return error('เฉพาะเจ้าของห้อง',403);
    if(action==='settings'&&s.phase==='lobby'){if(modes.includes(b.mode))s.mode=b.mode; s.max=[1,3,5,10].includes(b.max)?b.max:s.max;s.seconds=[30,60,90,120,180].includes(b.seconds)?b.seconds:s.seconds;}
    else if(action==='start'&&s.phase==='lobby'){if(s.players.length<(s.mode==='spy'?3:2))return error('ผู้เล่นไม่พอ');s.players.forEach(p=>p.score=0);s.round=0;start(s)}
    else if(action==='next'&&s.phase==='result'&&s.round<s.max)start(s);
    else if(action==='lobby'){s.phase='lobby';s.round=0;s.until=0;s.secrets={};s.votes={};s.spy='';s.hits=[];s.words=[]}
    else if(action==='end'&&s.phase==='playing'){if(s.mode==='spy'){s.phase='vote';s.until=Date.now()+45000}else finish(s)}
    else if(action==='end'&&s.phase==='vote')finish(s);
    else if(action==='hit'&&s.phase==='playing'&&s.mode==='taboo'){
     const target=s.players.find(x=>x.id===b.target);if(!target||target.id===p.id||s.hits.includes(target.id)||s.hits.includes(p.id))return error('ไม่สามารถจับผู้เล่นนี้ได้');s.hits.push(target.id);p.score++;if(s.hits.length>=s.players.length-1)finish(s);
    }else if(action==='word'&&s.phase==='playing'&&['chain','category'].includes(s.mode)){
     if(s.players[s.turn]?.id!==p.id)return error('ยังไม่ถึงตาคุณ');const word=clean(b.word,45);if(!word)return error('ใส่คำตอบก่อน');if(s.words.some(w=>w.word.toLowerCase()===word.toLowerCase()))return error('คำนี้ใช้ไปแล้ว');s.words.push({word,by:p.id});p.score++;s.turn=(s.turn+1)%s.players.length;
    }else if(action==='reject'&&s.phase==='playing'&&['chain','category'].includes(s.mode)){
     const last=s.words.at(-1);if(!last?.by)return error('ยังไม่มีคำตอบ');const player=s.players.find(x=>x.id===last.by);if(player){player.score=Math.max(0,player.score-1);s.turn=s.players.indexOf(player)}s.words.pop()
    }else if(action==='vote'&&s.phase==='vote'&&s.mode==='spy'){if(s.votes[p.id]||b.target===p.id||!s.players.some(x=>x.id===b.target))return error('ไม่สามารถโหวตได้');s.votes[p.id]=b.target;if(Object.keys(s.votes).length===s.players.length)finish(s)}
    else if(action==='leave'||(action==='kick'&&s.phase==='lobby')){
     const target=action==='leave'?p.id:b.target;
     if(action==='kick'&&target===s.host)return error('ไม่สามารถนำเจ้าของห้องออก');
     s.players=s.players.filter(x=>x.id!==target);if(!s.players.length){const r=await db().prepare('DELETE FROM party_rooms WHERE code=? AND version=?').bind(code,row.version).run();if(!r.meta.changes)continue;return reply({left:true})}
     if(s.host===target)s.host=s.players[0].id;
     if(s.phase!=='lobby'){s.phase='lobby';s.round=0;s.until=0;s.secrets={};s.words=[];s.hits=[];s.votes={}}
     if(action==='leave'){if(await save(code,s,row.version))return reply({left:true});continue}
    }else return error('ดำเนินการไม่ได้ในสถานะปัจจุบัน');
    changed=true;
  }
  if(changed&&!await save(code,s,row.version))continue;
  return reply({room:view(s,p,code),...(action==='join'?{token:p.token}:{})});
 }return error('มีการเปลี่ยนแปลงพร้อมกัน กรุณาลองใหม่',409)
 }catch(e){console.error(e);return error('เชื่อมต่อห้องไม่ได้ กรุณาลองใหม่',500)}
}
