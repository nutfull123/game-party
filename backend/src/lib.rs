use serde::{Serialize,Deserialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,HashMap};
use wasm_bindgen::prelude::*;

#[derive(Clone,Serialize,Deserialize)]
struct Player { id:String,token:String,name:String,score:i32 }
#[derive(Clone,Serialize,Deserialize)]
struct Word { word:String,by:String,#[serde(default)] rejected:bool,#[serde(default)] reviewed:bool }
#[derive(Clone,Default,Serialize,Deserialize)]
struct Challenge { target:String,by:String,reason:String,remaining:i64,votes:BTreeMap<String,bool>,#[serde(default)] word_index:Option<usize> }
#[derive(Clone,Serialize,Deserialize)]
struct Room {
 host:String,players:Vec<Player>,mode:String,phase:String,round:u32,max:u32,seconds:u32,until:i64,turn:usize,
 words:Vec<Word>,prompt:String,secrets:BTreeMap<String,String>,spy:String,votes:BTreeMap<String,String>,hits:Vec<String>,winner:String,verdict:String,
 #[serde(default)] rules_version:u32,
 #[serde(default="chain_default")] chain_seconds:u32,
 #[serde(default="three")] clue_rounds:u32,
 #[serde(default)] guesses:BTreeMap<String,String>,
 #[serde(default)] kills:BTreeMap<String,String>,
 #[serde(default)] spy_word:String,
 #[serde(default)] last_pass:String,
 #[serde(default)] challenge:Option<Challenge>,
 #[serde(default)] challenged_pass:bool,
 #[serde(default)] last_guess_at:i64,
 #[serde(default)] spy_guess_wrong:bool,
 #[serde(default)] switch_request:String,
}
fn chain_default()->u32{5} fn three()->u32{3}
const TABOO:&str="กิน,ไม่,ใช่,จริง,โอเค,อะไร,ทำไม,เพื่อน,มาก,นอน,ไป,มา,ชอบ,บ้าน,ได้,แล้ว,คน,ดี,หิว,รู้,เกม,วันนี้,เงิน,ใช่ไหม,ข้าว,แมว,น้ำ,พรุ่งนี้,สนุก,อร่อย,โทรศัพท์,เพลง,น่ารัก,ร้อน,เหนื่อย,อยาก,สวย,สุดยอด,หัวเราะ,เวลา,เดิน,ฟัง,ดู,พูด,รัก,คิด,เข้าใจ,เสร็จ,กลับ,เก่ง,ยาก,ง่าย";
const SEEDS:&str="ทะเล,สนามบิน,แมว,ความฝัน,รถไฟ,โรงเรียน,กาแฟ,ตลาด,ภูเขา,พระจันทร์,ฝน,ดอกไม้,หนังสือ,ห้องครัว,งานวันเกิด,แม่น้ำ,แตงโม,นาฬิกา,กระจก,รองเท้า,สวนสัตว์,ร้านอาหาร";
const SPY_WORDS:&str="กาแฟ,แมว,ทะเล,รถไฟ,มะม่วง,พิซซ่า,แบดมินตัน,โรงเรียน,พระจันทร์,ไอศกรีม,หมอน,ภูเขา,ช้าง,โทรศัพท์,กระเป๋า,ร่ม,โรงพยาบาล,น้ำตก,จักรยาน,แว่นตา,ห้องสมุด,ตู้เย็น,ข้าวผัด,สุนัข,กีตาร์,เค้ก,กล้วย,ผีเสื้อ,ดอกกุหลาบ,รถเมล์,เต่า,เรือ,ดินสอ,ตลาด,ตุ๊กตา,แตงโม,เครื่องบิน,รองเท้า,นาฬิกา,หิมะ";
struct Rng(u32);
impl Rng {fn next(&mut self,n:usize)->usize{let mut x=self.0.max(1);x^=x<<13;x^=x>>17;x^=x<<5;self.0=x;(x as usize)%n} fn choose<'a>(&mut self,s:&'a str)->&'a str{let a:Vec<_>=s.split(',').collect();a[self.next(a.len())]}}
fn s(v:&Value,key:&str)->String{v[key].as_str().unwrap_or("").to_owned()}
fn clean(v:&Value,key:&str,n:usize)->String{s(v,key).split_whitespace().collect::<Vec<_>>().join(" ").chars().take(n).collect()}
fn norm(s:&str)->String{s.chars().filter(|c|!c.is_whitespace()).collect::<String>().to_lowercase()}
fn err(message:&str,status:u16)->Value{json!({"status":status,"body":{"error":message}})}
fn result(state:&Room,me:&str,code:&str,now:i64,token:Option<&str>,changed:bool)->Value{
 let mut view=serde_json::to_value(state).unwrap();let o=view.as_object_mut().unwrap();
 o.insert("players".into(),json!(state.players.iter().map(|p|json!({"id":p.id,"name":p.name,"score":p.score})).collect::<Vec<_>>()));
 let secrets:BTreeMap<_,_>=state.secrets.iter().filter(|(k,_)|state.phase=="result"||(state.mode=="taboo"&&["playing","guess"].contains(&state.phase.as_str())&&k.as_str()!=me)||(state.mode=="spy"&&["playing","vote"].contains(&state.phase.as_str())&&k.as_str()==me)).collect();
 o.insert("secrets".into(),json!(secrets));
 o.insert("spy".into(),json!(if state.phase=="result"{state.spy.as_str()}else{""}));
 o.insert("spy_word".into(),json!(if state.phase=="result"{state.spy_word.as_str()}else{""}));
 o.insert("isSpy".into(),json!(state.mode=="spy"&&state.spy==me));
 o.insert("spy_guess_wrong".into(),json!(state.spy==me&&state.spy_guess_wrong));
 o.remove("last_guess_at");
 o.insert("guesses".into(),if state.phase=="result"{json!(state.guesses)}else{json!({})});
 o.insert("guessDone".into(),json!(state.guesses.contains_key(me)));
 o.insert("guessCount".into(),json!(state.guesses.len()));
 o.insert("votes".into(),if state.phase=="result"{json!(state.votes)}else{json!({})});
 if let Some(c)=&state.challenge {o.insert("challenge".into(),json!({"target":c.target,"by":c.by,"reason":c.reason,"remaining":c.remaining,"word_index":c.word_index,"voted":c.votes.contains_key(me),"voteCount":c.votes.len()}));}
 o.insert("voted".into(),json!(state.votes.contains_key(me)));
 o.insert("voteCount".into(),json!(state.votes.len()));o.insert("code".into(),json!(code));o.insert("me".into(),json!(me));o.insert("now".into(),json!(now));
 let mut body=json!({"room":view});if let Some(t)=token{body["token"]=json!(t)}
 let mut out=json!({"status":200,"body":body});if changed{out["state"]=json!(state)}out
}
impl Room {
 fn new(p:Player)->Self{Self{host:p.id.clone(),players:vec![p],mode:"taboo".into(),phase:"lobby".into(),round:0,max:3,seconds:300,until:0,turn:0,words:vec![],prompt:String::new(),secrets:BTreeMap::new(),spy:String::new(),votes:BTreeMap::new(),hits:vec![],winner:String::new(),verdict:String::new(),rules_version:3,chain_seconds:5,clue_rounds:3,guesses:BTreeMap::new(),kills:BTreeMap::new(),spy_word:String::new(),last_pass:String::new(),challenge:None,challenged_pass:false,last_guess_at:0,spy_guess_wrong:false,switch_request:String::new()}}
 fn alive(&self,id:&str)->bool{self.players.iter().any(|p|p.id==id)&&!self.hits.iter().any(|x|x==id)}
 fn alive_count(&self)->usize{self.players.iter().filter(|p|self.alive(&p.id)).count()}
 fn clear_round(&mut self){self.secrets.clear();self.votes.clear();self.hits.clear();self.words.clear();self.spy.clear();self.spy_word.clear();self.guesses.clear();self.kills.clear();self.winner.clear();self.verdict.clear();self.last_pass.clear();self.challenge=None;self.challenged_pass=false;self.last_guess_at=0;self.spy_guess_wrong=false;self.switch_request.clear();self.prompt.clear()}
 fn lobby(&mut self){self.phase="lobby".into();self.round=0;self.until=0;self.turn=0;self.clear_round();}
 fn start(&mut self,now:i64,r:&mut Rng){self.clear_round();self.phase="playing".into();self.round+=1;self.turn=if self.mode=="taboo"{(self.round as usize-1)%self.players.len()}else{0};self.until=0;
  match self.mode.as_str(){
   "taboo"=>{self.until=now+i64::from(self.seconds)*1000;let mut w:Vec<_>=TABOO.split(',').collect();for i in (1..w.len()).rev(){let j=r.next(i+1);w.swap(i,j)}for (i,p) in self.players.iter().enumerate(){self.secrets.insert(p.id.clone(),w[i%w.len()].into());}}
   "chain"=>{self.prompt=r.choose(SEEDS).into();self.until=now+i64::from(self.chain_seconds)*1000;}
   "spy"=>{self.spy_word=r.choose(SPY_WORDS).into();self.spy=self.players[r.next(self.players.len())].id.clone();for p in &self.players{if p.id!=self.spy{self.secrets.insert(p.id.clone(),self.spy_word.clone());}}}
   _=>{}
  }
 }
 fn finish_taboo(&mut self){if self.phase=="result"{return}for p in &mut self.players{if !self.hits.contains(&p.id)&&self.guesses.get(&p.id).zip(self.secrets.get(&p.id)).is_some_and(|(a,b)|norm(a)==norm(b)){p.score+=1}}
  self.phase="result".into();self.until=0;self.verdict="คิล +2 • รอดและทายคำถูก +1".into();if self.round>=self.max{let best=self.players.iter().map(|p|p.score).max().unwrap_or(0);self.winner=self.players.iter().filter(|p|p.score==best).map(|p|p.name.as_str()).collect::<Vec<_>>().join(" / ");}}
 fn finish_taboo_last(&mut self){if self.phase=="result"{return}let Some(p)=self.players.iter_mut().find(|p|!self.hits.contains(&p.id))else{self.finish_taboo();return};p.score+=1;let name=p.name.clone();self.finish_taboo();self.verdict=format!("{} รอดคนสุดท้าย รับ +1 คะแนนทันที",name);}
 fn taboo_guess(&mut self,now:i64){if self.alive_count()==0{self.finish_taboo()}else{self.phase="guess".into();self.until=now+30000}}
 fn chain_finish_if_last(&mut self)->bool{if self.alive_count()<=1{self.phase="result".into();self.until=0;self.challenge=None;self.winner=self.players.iter().find(|p|self.alive(&p.id)).map(|p|p.name.clone()).unwrap_or_default();self.verdict="ผู้รอดชีวิตคนสุดท้ายชนะ!".into();if let Some(p)=self.players.iter_mut().find(|p|!self.hits.contains(&p.id)){p.score+=1}true}else{false}}
 fn next_alive(&self,from:usize)->usize{(1..=self.players.len()).map(|j|(from+j)%self.players.len()).find(|&j|self.alive(&self.players[j].id)).unwrap_or(from)}
 fn chain_eliminate(&mut self,target:&str,now:i64,reason:&str){if !self.alive(target){return}self.hits.push(target.into());self.kills.insert(target.into(),reason.into());if self.chain_finish_if_last(){return}if self.players[self.turn].id==target{self.turn=self.next_alive(self.turn);}self.until=now+i64::from(self.chain_seconds)*1000;self.last_pass.clear();self.challenged_pass=false;self.phase="playing".into();self.challenge=None;}
 fn resolve_challenge(&mut self,now:i64){let Some(c)=self.challenge.take()else{return};let yes=c.votes.values().filter(|&&v|v).count();let total=self.players.iter().filter(|p|self.alive(&p.id)&&p.id!=c.target).count();let accepted=!c.reason.is_empty()&&yes*2>total;if let Some(i)=c.word_index{if let Some(w)=self.words.get_mut(i){if !c.reason.is_empty(){w.reviewed=true;w.rejected=accepted;}}}if accepted{self.chain_eliminate(&c.target,now,&c.reason)}else{self.phase="playing".into();self.until=now+c.remaining.max(1000);self.challenged_pass=true;}}
 fn finish_spy(&mut self,caught:bool,guess:bool){self.phase="result".into();self.until=0;self.winner=if caught{"ทีมผู้เล่น"}else{"สายลับ"}.into();self.verdict=if guess{"สายลับทายคำลับถูก!"}else if caught{"จับสายลับได้สำเร็จ!"}else{"สายลับรอดการจับกุม!"}.into();for p in &mut self.players{if (caught&&p.id!=self.spy)||(!caught&&p.id==self.spy){p.score+=2}}}
 fn finish_vote(&mut self){let mut count:HashMap<&str,u32>=HashMap::new();for v in self.votes.values(){*count.entry(v).or_default()+=1;}let mut sorted:Vec<_>=count.into_iter().collect();sorted.sort_by_key(|x|std::cmp::Reverse(x.1));let caught=sorted.first().is_some_and(|x|x.0==self.spy&&(sorted.len()==1||x.1>sorted[1].1));self.finish_spy(caught,false)}
 fn tick(&mut self,now:i64)->bool{if self.until==0||now<self.until{return false}match (self.mode.as_str(),self.phase.as_str()){
 ("taboo","playing")=>self.taboo_guess(now),
 ("taboo","guess")=>self.finish_taboo(),
 ("chain","playing")=>{let t=self.players[self.turn].id.clone();self.chain_eliminate(&t,now,"หมดเวลา")},
 ("chain","challenge")=>self.resolve_challenge(now),
 _=>return false,
 }true}
}
fn process(state:Option<Room>,b:&Value,now:i64,seed:u32,new_id:&str,new_token:&str,code:&str)->Value{
 let action=clean(b,"action",24);let name=clean(b,"name",24);let mut rng=Rng(seed);
 if action=="create"{if name.is_empty(){return err("กรุณาใส่ชื่อ",400)}let room=Room::new(Player{id:new_id.into(),token:new_token.into(),name,score:0});return result(&room,new_id,code,now,Some(new_token),true)}
 let Some(mut room)=state else{return err("ไม่พบห้องนี้ หรือห้องหมดอายุ",404)};
 let mut changed=false;
 if room.rules_version!=3{room.lobby();room.rules_version=3;room.seconds=300;room.max=3;if !["taboo","chain","spy"].contains(&room.mode.as_str()){room.mode="taboo".into()}changed=true}
 let advanced=room.tick(now);changed|=advanced;
 let token=clean(b,"token",80);let mut index=room.players.iter().position(|p|p.token==token);
 if action=="join"&&index.is_none(){if room.phase!="lobby"{return err("เกมเริ่มแล้ว รอเจ้าของห้องกลับล็อบบี้",400)}if room.players.len()>=20{return err("ห้องเต็มแล้ว (20 คน)",400)}if name.is_empty(){return err("กรุณาใส่ชื่อ",400)}if room.players.iter().any(|p|p.name.to_lowercase()==name.to_lowercase()){return err("ชื่อนี้มีคนใช้แล้ว",400)}index=Some(room.players.len());room.players.push(Player{id:new_id.into(),token:new_token.into(),name,score:0});changed=true;}
 let Some(i)=index else{return err("กรุณาเข้าห้องก่อน",403)};let me=room.players[i].id.clone();let mytoken=room.players[i].token.clone();let host=room.host==me;
 if let Some(expected)=b["turn_until"].as_i64(){if ["word","challenge"].contains(&action.as_str())&&expected!=room.until{return result(&room,&me,code,now,None,changed)}}
 if advanced&&["word","challenge","challenge_reason","challenge_vote","challenge_accept","death","guess","clue","spy_guess","vote"].contains(&action.as_str()){return result(&room,&me,code,now,None,true)}
 if !["state","join"].contains(&action.as_str()){
  if ["settings","start","next","lobby","kick","order","switch_game","dismiss_switch"].contains(&action.as_str())&&!host{return err("เฉพาะเจ้าของห้อง",403)}
  match action.as_str(){
   "settings" if room.phase=="lobby"=>{let mode=s(b,"mode");if ["taboo","chain","spy"].contains(&mode.as_str()){room.mode=mode}if let Some(m)=b["max"].as_u64(){if (1..=20).contains(&m){room.max=m as u32}}if let Some(t)=b["seconds"].as_u64(){if (15..=3600).contains(&t){room.seconds=t as u32}}if let Some(t)=b["chain_seconds"].as_u64(){if (2..=60).contains(&t){room.chain_seconds=t as u32}}if let Some(n)=b["clue_rounds"].as_u64(){if (1..=10).contains(&n){room.clue_rounds=n as u32}}}
   "order" if room.phase=="lobby"=>{let t=s(b,"target");let Some(j)=room.players.iter().position(|p|p.id==t)else{return err("ไม่พบผู้เล่น",400)};let dest=if s(b,"direction")=="up"{j.saturating_sub(1)}else{(j+1).min(room.players.len()-1)};room.players.swap(j,dest);}
   "start" if room.phase=="lobby"=>{if room.players.len()<if room.mode=="spy"{3}else{2}{return err("ผู้เล่นไม่พอ",400)}for p in &mut room.players{p.score=0}room.round=0;room.start(now,&mut rng)}
   "next" if room.phase=="result"&&room.mode=="taboo"&&room.round<room.max=>room.start(now,&mut rng),
   "lobby" if room.phase=="result"=>room.lobby(),
   "request_switch" if room.phase!="lobby"=>{if room.switch_request.is_empty(){room.switch_request=me.clone()}},
   "dismiss_switch" if room.phase!="lobby"=>room.switch_request.clear(),
   "switch_game" if room.phase!="lobby"=>{room.lobby();for p in &mut room.players{p.score=0}},

   "death" if room.phase=="playing"&&room.mode=="taboo"=>{if !room.alive(&me){return err("คุณตุยแล้ว",400)}let t=s(b,"target");if !t.is_empty()&&(t==me||!room.players.iter().any(|p|p.id==t)){return err("เลือกคนคิลไม่ถูกต้อง",400)}room.hits.push(me.clone());if let Some(p)=room.players.iter_mut().find(|p|p.id==t){p.score+=2}room.kills.insert(me.clone(),t);if room.alive_count()==1{room.finish_taboo_last()}else if room.alive_count()==0{room.finish_taboo()}}
   "guess" if room.phase=="guess"&&room.mode=="taboo"=>{if !room.alive(&me)||room.guesses.contains_key(&me){return err("ทายไม่ได้แล้ว",400)}room.guesses.insert(me.clone(),clean(b,"word",45));if room.guesses.len()>=room.alive_count(){room.finish_taboo()}}
   "word" if room.phase=="playing"&&room.mode=="chain"=>{if room.turn!=i||!room.alive(&me){return err("ยังไม่ถึงตาคุณ",400)}let word=clean(b,"word",45);if word.is_empty(){return err("พิมพ์คำก่อนส่ง",400)}room.words.push(Word{word,by:me.clone(),rejected:false,reviewed:false});room.last_pass=me.clone();room.challenged_pass=false;room.turn=room.next_alive(i);room.until=now+i64::from(room.chain_seconds)*1000;}
   "challenge" if room.phase=="playing"&&room.mode=="chain"=>{if !room.alive(&me){return err("คุณตุยแล้ว",400)}let Some(index)=b["word_index"].as_u64().and_then(|n|usize::try_from(n).ok())else{return err("เลือกคำที่ต้องการชาเลนจ์",400)};let Some(w)=room.words.get(index)else{return err("ไม่พบคำ",400)};let t=w.by.clone();if !room.alive(&t)||t==me||w.reviewed||w.rejected{return err("ชาเลนจ์คำนี้ไม่ได้",400)}let reason=s(b,"reason");if !["","ไม่เชื่อม","คำซ้ำ","ไม่ใช่คำนาม"].contains(&reason.as_str()){return err("เลือกเหตุผลก่อน",400)}let mut votes=BTreeMap::new();if !reason.is_empty(){votes.insert(me.clone(),true);}room.challenge=Some(Challenge{target:t,by:me.clone(),reason,remaining:(room.until-now).max(1000),votes,word_index:Some(index)});room.phase="challenge".into();room.until=now+20000;}
   "challenge_reason" if room.phase=="challenge"&&room.mode=="chain"=>{let Some(c)=room.challenge.as_mut()else{return err("ไม่มีชาเลนจ์",400)};if c.by!=me||!c.reason.is_empty(){return err("เลือกเหตุผลไม่ได้",400)}let reason=s(b,"reason");if !["ไม่เชื่อม","คำซ้ำ","ไม่ใช่คำนาม"].contains(&reason.as_str()){return err("เลือกเหตุผล",400)}c.reason=reason;c.votes.insert(me.clone(),true);room.until=now+20000;}
   "challenge_cancel" if room.phase=="challenge"&&room.mode=="chain"=>{let Some(c)=room.challenge.as_ref()else{return err("ไม่มีชาเลนจ์",400)};if c.by!=me||!c.reason.is_empty(){return err("ยกเลิกไม่ได้",400)}room.resolve_challenge(now)}
   "challenge_accept" if room.phase=="challenge"&&room.mode=="chain"=>{let Some(c)=room.challenge.clone()else{return err("ไม่มีชาเลนจ์",400)};if me!=c.target||c.reason.is_empty(){return err("เฉพาะผู้ถูกชาเลนจ์ หลังเลือกเหตุผล",403)}if let Some(w)=c.word_index.and_then(|j|room.words.get_mut(j)){w.reviewed=true;w.rejected=true;}room.chain_eliminate(&me,now,&c.reason)}
   "challenge_vote" if room.phase=="challenge"&&room.mode=="chain"=>{if !room.alive(&me){return err("คุณตุยแล้ว",400)}let Some(c)=room.challenge.as_mut()else{return err("ไม่มีชาเลนจ์",400)};if c.reason.is_empty()||me==c.target||c.votes.contains_key(&me){return err("โหวตไม่ได้",400)}let Some(v)=b["agree"].as_bool()else{return err("เลือกผลโหวต",400)};c.votes.insert(me.clone(),v);let total=room.alive_count()-1;if room.challenge.as_ref().unwrap().votes.len()>=total{room.resolve_challenge(now)}}
   "clue" if room.phase=="playing"&&room.mode=="spy"=>{if i!=room.turn{return err("ยังไม่ถึงตาคุณ",400)}let word=clean(b,"word",45);if word.is_empty(){return err("ใส่คีย์เวิร์ดก่อน",400)}if me!=room.spy&&norm(&word).contains(&norm(&room.spy_word)){return err("ห้ามพิมพ์คำลับโดยตรง",400)}room.words.push(Word{word,by:me.clone(),rejected:false,reviewed:false});room.turn=(room.turn+1)%room.players.len();if room.words.len()>=room.players.len()*room.clue_rounds as usize{room.phase="vote".into();room.until=0}}
   "spy_guess" if ["playing","vote"].contains(&room.phase.as_str())&&room.mode=="spy"=>{if me!=room.spy{return err("เฉพาะสายลับ",403)}let word=clean(b,"word",45);if word.is_empty(){return err("ใส่คำทายก่อน",400)}if room.last_guess_at!=0&&now-room.last_guess_at<3000{return err("รอ 3 วินาทีก่อนทายอีกครั้ง",400)}room.last_guess_at=now;room.spy_guess_wrong=norm(&word)!=norm(&room.spy_word);if !room.spy_guess_wrong{room.finish_spy(false,true)}}
   "vote" if room.phase=="vote"&&room.mode=="spy"=>{let t=s(b,"target");if room.votes.contains_key(&me)||t==me||!room.players.iter().any(|p|p.id==t){return err("ไม่สามารถโหวตได้",400)}room.votes.insert(me.clone(),t);if room.votes.len()==room.players.len(){room.finish_vote()}}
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
#[cfg(test)] mod tests{
 use super::*;
 fn op(st:&mut String,b:Value,now:i64,id:&str)->Value{let v:Value=serde_json::from_str(&apply(st,&b.to_string(),now as f64,123,id,&format!("t{id}"),"123456")).unwrap();if !v["state"].is_null(){*st=v["state"].to_string()}v}
 fn setup(mode:&str)->String{let mut st=String::new();op(&mut st,json!({"action":"create","name":"A"}),1000,"A");for id in ["B","C"]{assert_eq!(op(&mut st,json!({"action":"join","name":id}),1000,id)["status"],200)}assert_eq!(op(&mut st,json!({"action":"settings","token":"tA","mode":mode}),1000,"A")["status"],200);st}
 fn act(st:&mut String,action:&str,id:&str,extra:Value,now:i64)->Value{let mut b=json!({"action":action,"token":format!("t{id}")});for (k,v) in extra.as_object().unwrap(){b[k]=v.clone()}op(st,b,now,id)}
 #[test]fn taboo_self_death_and_guess(){let mut st=setup("taboo");let a=act(&mut st,"start","A",json!({}),1000);assert!(a["body"]["room"]["secrets"]["A"].is_null());assert_eq!(a["body"]["room"]["until"],301000);assert!(a["body"]["room"]["secrets"]["B"].is_string());let b=act(&mut st,"death","B",json!({"target":"A"}),1500);assert_eq!(b["body"]["room"]["players"][0]["score"],2);assert_eq!(act(&mut st,"death","B",json!({"target":"A"}),1600)["status"],400);let a=act(&mut st,"state","A",json!({}),301000);assert_eq!(a["body"]["room"]["phase"],"guess");let raw:Room=serde_json::from_str(&st).unwrap();let answer=raw.secrets["A"].clone();act(&mut st,"guess","A",json!({"word":answer}),302000);let r=act(&mut st,"guess","C",json!({"word":"wrong"}),303000);assert_eq!(r["body"]["room"]["players"][0]["score"],3);assert_eq!(r["body"]["room"]["phase"],"result");assert_eq!(act(&mut st,"next","A",json!({}),304000)["body"]["room"]["round"],2);}
 #[test]fn chain_timeout_and_challenge(){let mut st=setup("chain");let a=act(&mut st,"start","A",json!({}),1000);assert_eq!(a["body"]["room"]["until"],6000);let r=act(&mut st,"word","A",json!({"word":"แม่น้ำ"}),2000);assert_eq!(r["body"]["room"]["turn"],1);let r=act(&mut st,"challenge","B",json!({"word_index":0,"reason":"คำซ้ำ"}),3000);assert_eq!(r["body"]["room"]["phase"],"challenge");let r=act(&mut st,"challenge_vote","C",json!({"agree":true}),4000);assert_eq!(r["body"]["room"]["hits"][0],"A");let r=act(&mut st,"state","B",json!({}),9000);assert_eq!(r["body"]["room"]["phase"],"result");assert_eq!(r["body"]["room"]["winner"],"C");}
 #[test]fn spy_secret_guess_and_clues(){let mut st=setup("spy");act(&mut st,"settings","A",json!({"clue_rounds":1}),1000);act(&mut st,"start","A",json!({}),1000);let raw:Room=serde_json::from_str(&st).unwrap();let spy=raw.spy.clone();let word=raw.spy_word.clone();let v=act(&mut st,"state",&spy,json!({}),1100);assert_eq!(v["body"]["room"]["isSpy"],true);assert_eq!(v["body"]["room"]["spy_word"],"");assert!(v["body"]["room"]["secrets"][&spy].is_null());assert!(!v["body"].to_string().contains(&word));for id in ["A","B","C"]{let r=act(&mut st,"clue",id,json!({"word":"สีสัน"}),2000);assert_eq!(r["status"],200)}let r=act(&mut st,"spy_guess",&spy,json!({"word":word}),3000);assert_eq!(r["body"]["room"]["phase"],"result");assert_eq!(r["body"]["room"]["winner"],"สายลับ");}
 #[test]fn switch_game_keeps_room_players(){let mut st=setup("taboo");act(&mut st,"start","A",json!({}),1000);let v=act(&mut st,"request_switch","B",json!({}),1100);assert_eq!(v["body"]["room"]["switch_request"],"B");assert_eq!(act(&mut st,"switch_game","B",json!({}),1200)["status"],403);let r=act(&mut st,"switch_game","A",json!({}),1300);assert_eq!(r["body"]["room"]["phase"],"lobby");assert_eq!(r["body"]["room"]["players"].as_array().unwrap().len(),3);assert_eq!(r["body"]["room"]["switch_request"],"");assert_eq!(r["body"]["room"]["code"],"123456");assert_eq!(act(&mut st,"settings","A",json!({"mode":"spy"}),1400)["body"]["room"]["mode"],"spy");}

 #[test]fn chain_accepts_repeats_and_keeps_review_history(){let mut st=setup("chain");act(&mut st,"start","A",json!({}),1000);act(&mut st,"word","A",json!({"word":"น้ำตก"}),2000);let r=act(&mut st,"word","B",json!({"word":"น้ำตก"}),2500);assert_eq!(r["status"],200);assert_eq!(r["body"]["room"]["words"].as_array().unwrap().len(),2);let r=act(&mut st,"challenge","C",json!({"word_index":1,"reason":"คำซ้ำ"}),3000);assert_eq!(r["body"]["room"]["challenge"]["word_index"],1);let r=act(&mut st,"challenge_vote","A",json!({"agree":true}),3500);assert_eq!(r["body"]["room"]["words"][1]["rejected"],true);assert_eq!(r["body"]["room"]["hits"][0],"B");assert_eq!(r["body"]["room"]["words"][0]["rejected"],false);}
 #[test]fn taboo_last_alive_wins_immediately(){let mut st=setup("taboo");act(&mut st,"start","A",json!({}),1000);act(&mut st,"death","B",json!({"target":"A"}),2000);let r=act(&mut st,"death","C",json!({"target":"A"}),2500);assert_eq!(r["body"]["room"]["phase"],"result");assert_eq!(r["body"]["room"]["players"][0]["score"],5);assert_eq!(r["body"]["room"]["until"],0);let r=act(&mut st,"state","A",json!({}),3000);assert_eq!(r["body"]["room"]["players"][0]["score"],5);}

}
