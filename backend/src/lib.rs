use serde::{Serialize,Deserialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,HashMap};
use wasm_bindgen::prelude::*;

#[derive(Clone,Serialize,Deserialize)]
struct Player { id:String,token:String,name:String,score:i32 }
#[derive(Clone,Serialize,Deserialize)]
struct Word { word:String,by:String }
#[derive(Clone,Serialize,Deserialize)]
struct Room {
 host:String,players:Vec<Player>,mode:String,phase:String,round:u32,max:u32,seconds:u32,until:i64,turn:usize,
 words:Vec<Word>,prompt:String,secrets:BTreeMap<String,String>,spy:String,votes:BTreeMap<String,String>,hits:Vec<String>,winner:String,verdict:String,
}
const TABOO:&str="กิน,ไม่,ใช่,จริง,โอเค,อะไร,ทำไม,เพื่อน,มาก,นอน,ไป,มา,ชอบ,บ้าน,ได้,แล้ว,คน,ดี,หิว,รู้,เกม,วันนี้,เงิน,ใช่ไหม,ข้าว,แมว,น้ำ,พรุ่งนี้,สนุก,อร่อย,โทรศัพท์,เพลง,น่ารัก,ร้อน,เหนื่อย,อยาก,สวย,สุดยอด,หัวเราะ,เวลา";
const SEEDS:&str="ทะเล,สนามบิน,แมว,ความฝัน,รถไฟ,โรงเรียน,กาแฟ,ตลาด,ภูเขา,พระจันทร์,ฝน,ดอกไม้,หนังสือ,ห้องครัว,งานวันเกิด,แม่น้ำ";
const CATEGORIES:&str="ผลไม้,ชื่อสัตว์,เมนูอาหารไทย,จังหวัดในประเทศไทย,ของในห้องครัว,อาชีพ,กีฬาต่าง ๆ,ของในโรงเรียน,เครื่องดื่ม,ยานพาหนะ,ของในกระเป๋า,ของสีแดง,ชื่อประเทศ,ของในห้องนอน";
const SPIES:&[(&str,&str)]=&[("กาแฟ","ชา"),("แมว","สุนัข"),("ทะเล","สระว่ายน้ำ"),("รถไฟ","รถเมล์"),("มะม่วง","สับปะรด"),("พิซซ่า","เบอร์เกอร์"),("แบดมินตัน","เทนนิส"),("โรงเรียน","มหาวิทยาลัย"),("พระจันทร์","ดวงอาทิตย์"),("ไอศกรีม","น้ำแข็งไส"),("หมอน","ผ้าห่ม"),("ภูเขา","น้ำตก")];
struct Rng(u32);
impl Rng {fn next(&mut self,n:usize)->usize{let mut x=self.0.max(1);x^=x<<13;x^=x>>17;x^=x<<5;self.0=x;(x as usize)%n} fn choose<'a>(&mut self,s:&'a str)->&'a str{let a:Vec<_>=s.split(',').collect();a[self.next(a.len())]}}
fn s(v:&Value,key:&str)->String{v[key].as_str().unwrap_or("").to_owned()}
fn clean(v:&Value,key:&str,n:usize)->String{s(v,key).split_whitespace().collect::<Vec<_>>().join(" ").chars().take(n).collect()}
fn err(message:&str,status:u16)->Value{json!({"status":status,"body":{"error":message}})}
fn result(state:&Room,me:&str,code:&str,now:i64,token:Option<&str>,changed:bool)->Value{
 let mut view=serde_json::to_value(state).unwrap();let o=view.as_object_mut().unwrap();
 o.insert("players".into(),json!(state.players.iter().map(|p|json!({"id":p.id,"name":p.name,"score":p.score})).collect::<Vec<_>>()));
 let secrets:BTreeMap<_,_>=state.secrets.iter().filter(|(k,_)|state.phase=="result"||(state.mode=="taboo"&&state.phase=="playing"&&k.as_str()!=me)||(state.mode=="spy"&&["playing","vote"].contains(&state.phase.as_str())&&k.as_str()==me)).collect();
 o.insert("secrets".into(),json!(secrets));o.insert("spy".into(),json!(if state.phase=="result"{state.spy.as_str()}else{""}));
 o.insert("votes".into(),if state.phase=="result"{json!(state.votes)}else{json!({})});o.insert("voted".into(),json!(state.votes.contains_key(me)));
 o.insert("voteCount".into(),json!(state.votes.len()));o.insert("code".into(),json!(code));o.insert("me".into(),json!(me));o.insert("now".into(),json!(now));
 let mut body=json!({"room":view});if let Some(t)=token{body["token"]=json!(t)}
 let mut out=json!({"status":200,"body":body});if changed{out["state"]=json!(state)}out
}
impl Room {
 fn new(p:Player)->Self{Self{host:p.id.clone(),players:vec![p],mode:"taboo".into(),phase:"lobby".into(),round:0,max:3,seconds:60,until:0,turn:0,words:vec![],prompt:String::new(),secrets:BTreeMap::new(),spy:String::new(),votes:BTreeMap::new(),hits:vec![],winner:String::new(),verdict:String::new()}}
 fn lobby(&mut self){self.phase="lobby".into();self.round=0;self.until=0;self.turn=0;self.secrets.clear();self.votes.clear();self.hits.clear();self.words.clear();self.spy.clear();self.winner.clear();self.verdict.clear();}
 fn start(&mut self,now:i64,r:&mut Rng){self.phase="playing".into();self.round+=1;self.turn=(self.round as usize-1)%self.players.len();self.words.clear();self.hits.clear();self.votes.clear();self.secrets.clear();self.winner.clear();self.verdict.clear();self.spy.clear();self.until=now+i64::from(self.seconds)*1000;
  match self.mode.as_str(){
   "taboo"=>{let mut w:Vec<_>=TABOO.split(',').collect();for i in (1..w.len()).rev(){let j=r.next(i+1);w.swap(i,j)}for (i,p) in self.players.iter().enumerate(){self.secrets.insert(p.id.clone(),w[i%w.len()].into());}self.prompt="ชวนเพื่อนคุยให้หลุดคำต้องห้าม".into();}
   "chain"=>{self.prompt=r.choose(SEEDS).into();self.words.push(Word{word:self.prompt.clone(),by:String::new()});}
   "category"=>self.prompt=r.choose(CATEGORIES).into(),
   "spy"=>{let (a,b)=SPIES[r.next(SPIES.len())];self.spy=self.players[r.next(self.players.len())].id.clone();for p in &self.players{self.secrets.insert(p.id.clone(),if p.id==self.spy{b}else{a}.into());}self.prompt="พูดใบ้เกี่ยวกับคำของคุณ โดยไม่บอกคำตรง ๆ".into();}
   _=>{}
  }
 }
 fn finish(&mut self){if self.phase=="result"{return}match self.mode.as_str(){
  "spy"=>{let mut count:HashMap<&str,u32>=HashMap::new();for v in self.votes.values(){*count.entry(v).or_default()+=1;}let mut sorted:Vec<_>=count.into_iter().collect();sorted.sort_by_key(|x|std::cmp::Reverse(x.1));let caught=sorted.first().is_some_and(|x|x.0==self.spy&&(sorted.len()==1||x.1>sorted[1].1));self.winner=if caught{"ทีมผู้เล่น"}else{"สายลับ"}.into();self.verdict=if caught{"จับสายลับได้สำเร็จ!"}else{"สายลับรอดการจับกุม!"}.into();for p in &mut self.players{if (caught&&p.id!=self.spy)||(!caught&&p.id==self.spy){p.score+=2}}}
  "taboo"=>{for p in &mut self.players{if !self.hits.contains(&p.id){p.score+=1}}self.verdict="รอบนี้จบแล้ว! คนที่ไม่หลุดคำได้ +1 คะแนน".into();}
  _=>self.verdict="จบรอบ! ทุกคำที่ส่งสำเร็จได้ +1 คะแนน".into(),
 } self.phase="result".into();self.until=0;}
 fn tick(&mut self,now:i64)->bool{if self.phase=="playing"&&now>=self.until {if self.mode=="spy"{self.phase="vote".into();self.until=now+45000}else{self.finish()}true}else if self.phase=="vote"&&now>=self.until{self.finish();true}else{false}}
}
fn process(state:Option<Room>,b:&Value,now:i64,seed:u32,new_id:&str,new_token:&str,code:&str)->Value{
 let action=clean(b,"action",24);let name=clean(b,"name",24);let mut rng=Rng(seed);
 if action=="create"{if name.is_empty(){return err("กรุณาใส่ชื่อ",400)}let room=Room::new(Player{id:new_id.into(),token:new_token.into(),name,score:0});return result(&room,new_id,code,now,Some(new_token),true)}
 let Some(mut room)=state else{return err("ไม่พบห้องนี้ หรือห้องหมดอายุ",404)};
 let mut changed=room.tick(now);let token=clean(b,"token",80);let mut index=room.players.iter().position(|p|p.token==token);
 if action=="join"&&index.is_none(){if room.phase!="lobby"{return err("เกมเริ่มแล้ว รอเจ้าของห้องกลับล็อบบี้",400)}if room.players.len()>=20{return err("ห้องเต็มแล้ว (20 คน)",400)}if name.is_empty(){return err("กรุณาใส่ชื่อ",400)}if room.players.iter().any(|p|p.name.to_lowercase()==name.to_lowercase()){return err("ชื่อนี้มีคนใช้แล้ว",400)}index=Some(room.players.len());room.players.push(Player{id:new_id.into(),token:new_token.into(),name,score:0});changed=true;}
 let Some(i)=index else{return err("กรุณาเข้าห้องก่อน",403)};let me=room.players[i].id.clone();let mytoken=room.players[i].token.clone();let host=room.host==me;
 if !["state","join"].contains(&action.as_str()){
  if ["settings","start","next","end","lobby","reject","kick"].contains(&action.as_str())&&!host{return err("เฉพาะเจ้าของห้อง",403)}
  match action.as_str(){
   "settings" if room.phase=="lobby"=>{let mode=s(b,"mode");if ["taboo","chain","category","spy"].contains(&mode.as_str()){room.mode=mode}if let Some(m)=b["max"].as_u64(){if [1,3,5,10].contains(&m){room.max=m as u32}}if let Some(t)=b["seconds"].as_u64(){if [30,60,90,120,180].contains(&t){room.seconds=t as u32}}}
   "start" if room.phase=="lobby"=>{if room.players.len()<if room.mode=="spy"{3}else{2}{return err("ผู้เล่นไม่พอ",400)}for p in &mut room.players{p.score=0}room.round=0;room.start(now,&mut rng)}
   "next" if room.phase=="result"&&room.round<room.max=>room.start(now,&mut rng),
   "lobby"=>room.lobby(),
   "end" if room.phase=="playing"=>{if room.mode=="spy"{room.phase="vote".into();room.until=now+45000}else{room.finish()}}
   "end" if room.phase=="vote"=>room.finish(),
   "hit" if room.phase=="playing"&&room.mode=="taboo"=>{let t=s(b,"target");if t==me||!room.players.iter().any(|p|p.id==t)||room.hits.contains(&t)||room.hits.contains(&me){return err("ไม่สามารถจับผู้เล่นนี้ได้",400)}room.hits.push(t);room.players[i].score+=1;if room.hits.len()>=room.players.len()-1{room.finish()}}
   "word" if room.phase=="playing"&&["chain","category"].contains(&room.mode.as_str())=>{if room.turn!=i{return err("ยังไม่ถึงตาคุณ",400)}let word=clean(b,"word",45);if word.is_empty(){return err("ใส่คำตอบก่อน",400)}if room.words.iter().any(|w|w.word.to_lowercase()==word.to_lowercase()){return err("คำนี้ใช้ไปแล้ว",400)}room.words.push(Word{word,by:me.clone()});room.players[i].score+=1;room.turn=(room.turn+1)%room.players.len()}
   "reject" if room.phase=="playing"&&["chain","category"].contains(&room.mode.as_str())=>{let Some(last)=room.words.last()else{return err("ยังไม่มีคำตอบ",400)};if last.by.is_empty(){return err("ยังไม่มีคำตอบ",400)}if let Some(p)=room.players.iter().position(|p|p.id==last.by){room.players[p].score=(room.players[p].score-1).max(0);room.turn=p;}room.words.pop();}
   "vote" if room.phase=="vote"&&room.mode=="spy"=>{let t=s(b,"target");if room.votes.contains_key(&me)||t==me||!room.players.iter().any(|p|p.id==t){return err("ไม่สามารถโหวตได้",400)}room.votes.insert(me.clone(),t);if room.votes.len()==room.players.len(){room.finish()}}
   "leave"|"kick" if action=="leave"||room.phase=="lobby"=>{let t=if action=="leave"{me.clone()}else{s(b,"target")};if action=="kick"&&t==room.host{return err("ไม่สามารถนำเจ้าของห้องออก",400)}room.players.retain(|p|p.id!=t);if room.players.is_empty(){return json!({"status":200,"body":{"left":true},"delete":true})}if room.host==t{room.host=room.players[0].id.clone()}if room.phase!="lobby"{room.lobby()}if action=="leave"{return json!({"status":200,"body":{"left":true},"state":room})}}
   _=>return err("ดำเนินการไม่ได้ในสถานะปัจจุบัน",400)
  }changed=true;
 }
 result(&room,&me,code,now,if action=="join"{Some(&mytoken)}else{None},changed)
}
#[wasm_bindgen]
pub fn apply(state_json:&str,request_json:&str,now:f64,seed:u32,new_id:&str,new_token:&str,code:&str)->String{
 let b:Value=match serde_json::from_str(request_json){Ok(v)=>v,Err(_)=>return err("คำขอไม่ถูกต้อง",400).to_string()};
 let state=if state_json.is_empty(){None}else{match serde_json::from_str(state_json){Ok(v)=>Some(v),Err(_)=>return err("ข้อมูลห้องไม่ถูกต้อง",500).to_string()}};
 process(state,&b,now as i64,seed,new_id,new_token,code).to_string()
}
#[cfg(test)]mod tests{
 use super::*;
 fn op(st:&mut String,b:Value)->Value{let v:Value=serde_json::from_str(&apply(st,&b.to_string(),1000.0,123,"B","tb","ABCDEF")).unwrap();if !v["state"].is_null(){*st=v["state"].to_string()}v}
 #[test] fn chain_and_secrets(){let mut st=String::new();let a:Value=serde_json::from_str(&apply("",r#"{"action":"create","name":"A"}"#,1000.,3,"A","ta","ABCDEF")).unwrap();assert_eq!(a["status"],200);st=a["state"].to_string();assert_eq!(op(&mut st,json!({"action":"join","name":"B"}))["status"],200);let r=op(&mut st,json!({"action":"start","token":"ta"}));assert!(r["body"]["room"]["secrets"]["A"].is_null());assert!(r["body"]["room"]["secrets"]["B"].is_string());assert!(!r["body"].to_string().contains("tb"));op(&mut st,json!({"action":"lobby","token":"ta"}));op(&mut st,json!({"action":"settings","token":"ta","mode":"chain"}));op(&mut st,json!({"action":"start","token":"ta"}));let r=op(&mut st,json!({"action":"word","token":"ta","word":"ปลา"}));assert_eq!(r["body"]["room"]["turn"],1);assert_eq!(op(&mut st,json!({"action":"word","token":"ta","word":"น้ำ"}))["status"],400);}
}
