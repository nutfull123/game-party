use wasm_bindgen::{prelude::*,JsCast};
use wasm_bindgen_futures::{spawn_local,JsFuture};
use serde_json::{json,Value};
use qrcode::{QrCode, Color, EcLevel};
use std::cell::RefCell;
use web_sys::{window,Document,Element,Event,HtmlInputElement,Request,RequestInit,Response};
const API:&str="https://wong-kham-party.ochreigloo16.chatgpt.site/api/room";
struct Game {id:&'static str,name:&'static str,icon:&'static str,color:&'static str,desc:&'static str,min:usize,rules:&'static str}
const GAMES:[Game;3]=[
 Game{id:"taboo",name:"คำต้องห้าม",icon:"◉",color:"pink",desc:"พูดคำของตัวเองเมื่อไหร่ ตุย! สะสมคิลลุ้นแชมป์",min:2,rules:"แต่ละคนได้คำลับที่ตัวเองมองไม่เห็น แต่เห็นคำเพื่อน ชวนคุยด้วยเสียงจริง ใครพูดคำของตัวเองกดตุยและเลือกคนที่ทำให้หลุด คนคิลได้ 2 คะแนน เมื่อเหลือผู้รอดคนเดียวจบรอบทันทีและได้ 1 คะแนน หากหมดเวลาก่อน ผู้ที่รอดอยู่มีสิทธิ์ทายคำตัวเองถูกได้ 1 คะแนน เล่น 3 เกม เกมละ 5 นาทีเป็นค่าเริ่มต้น ตั้งเองได้ คะแนนรวมสูงสุดเป็นแชมป์"},
 Game{id:"chain",name:"คำต้องเชื่อม",icon:"∞",color:"lime",desc:"พิมพ์คำนามเชื่อมคำก่อนหมดเวลา ดูประวัติและชาเลนจ์",min:2,rules:"ผลัดกันพิมพ์คำนามที่เชื่อมคำก่อนหน้า ห้ามซ้ำคำหรือส่วนคำ เช่น แม่น้ำ → น้ำตก ใช้ น้ำ ซ้ำ หากเป็นกริยาต้องเติม การ หรือ ความ และห้ามใช้ซ้ำ ส่งคำภายในเวลาที่กำหนด (เริ่มต้น 5 วินาที) ระบบเก็บประวัติทุกคำ ไม่ตรวจคำซ้ำหรือคำนามอัตโนมัติ ผู้เล่นเลือกคำในประวัติเพื่อชาเลนจ์และโหวตตรวจสอบ เกมหยุดระหว่างชาเลนจ์ หากผิด ผู้ส่งคำนั้นตุย คนรอดสุดท้ายชนะ"},
 Game{id:"spy",name:"จับสายลับ",icon:"◎",color:"purple",desc:"หนึ่งคนไม่มีคำลับ พิมพ์คีย์เวิร์ดแล้วโหวตหาตัวจริง",min:3,rules:"คนปกติทุกคนเห็นคำลับเดียวกัน สายลับไม่ได้คำ ทุกคนผลัดกันพิมพ์คีย์เวิร์ดใบ้คำตามจำนวนรอบที่ตั้งไว้ ห้ามบอกคำลับโดยตรง จากนั้นโหวตคนที่สงสัย ถ้าคะแนนสูงสุดเพียงคนเดียวคือสายลับ ทีมปกติชนะ หากผิดหรือเสมอ สายลับชนะ สายลับทายคำลับได้ตลอดก่อนเกมจบ หากถูกชนะทันที"},
];
const COLORS:[&str;6]=["#f7a8da","#c4f16a","#9bb9ff","#ffb575","#c6b2ff","#f8dc63"];
#[derive(Default)]struct App {room:Value,token:String,code:String,name:String,word:String,spy_guess:String,dialog:String,dialog_target:String,error:String,detail:String,join:bool,pending:bool,busy:bool,online:bool,copied:bool,sound:bool,offset:f64}
thread_local!{static APP:RefCell<App>=RefCell::new(App{online:true,sound:true,..Default::default()});}
fn doc()->Document{window().unwrap().document().unwrap()}
fn val<'a>(v:&'a Value,k:&str)->&'a str{v[k].as_str().unwrap_or("")}
fn num(v:&Value,k:&str)->i64{v[k].as_i64().unwrap_or(0)}
fn esc(s:&str)->String{s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;").replace('\u{27}',"&#39;")}
fn game(id:&str)->&Game{GAMES.iter().find(|g|g.id==id).unwrap_or(&GAMES[0])}
fn disabled(b:bool)->&'static str{if b{" disabled"}else{""}}
fn btn(label:&str,act:&str,cls:&str,dis:bool)->String{format!("<button class='{cls}' data-act='{act}'{}>{label}</button>",disabled(dis))}
fn target_btn(label:&str,act:&str,target:&str,cls:&str,dis:bool)->String{format!("<button class='{cls}' data-act='{act}' data-target='{}'{}>{label}</button>",esc(target),disabled(dis))}
fn avatar(p:&Value,i:usize)->String{format!("<span class='avatar' style='background:{}'>{}</span>",COLORS[i%COLORS.len()],esc(&val(p,"name").chars().next().unwrap_or('?').to_string()))}
fn arr<'a>(v:&'a Value,k:&str)->&'a [Value]{v[k].as_array().map(|a|a.as_slice()).unwrap_or_default()}
fn name_of(r:&Value,id:&str)->String{arr(r,"players").iter().find(|p|val(p,"id")==id).map(|p|esc(val(p,"name"))).unwrap_or_default()}
fn remaining(a:&App)->i64{((num(&a.room,"until") as f64-js_sys::Date::now()-a.offset)/1000.0).ceil().max(0.0) as i64}
fn header(a:&App)->String{format!("<header><button class='brand' data-act='home'><span class='logo' style='font-size:26px'>✦</span><span>Party Play<span class='brandtag'>ปาร์ตี้เกม</span></span></button><div class='headerRight'>{}<button class='iconBtn' data-act='sound' aria-label='เปิดปิดเสียง'>{}</button><button class='iconBtn' data-act='help' aria-label='วิธีเล่น'>?</button></div></header>",if a.room.is_null(){String::new()}else{format!("<span class='connection'><i style='background:{}'></i>{}</span>",if a.online{"#b7f46b"}else{"#ff9b8d"},if a.online{"เชื่อมต่อแล้ว"}else{"กำลังเชื่อมต่อ"})},if a.sound{"♪"}else{"×"})}
fn home(a:&App)->String{
 let mut h=String::from("<section class='hero'><div class='heroText'><div class='kicker'>✦ เกมปาร์ตี้สำหรับแก๊งเพื่อน</div><h1>คืนนี้<br><span>เปิดปาร์ตี้!</span></h1><p>รวมแก๊ง ท้าคำ เล่นให้หลุดขำ<br>จากมือถือของทุกคน ไม่ต้องโหลดแอป</p></div><div class='heroArt' aria-hidden='true'><div class='orbit orbit1'></div><div class='orbit orbit2'></div><span class='star s1'>✳</span><span class='star s2'>✦</span><div class='tile tile1'><span>ห้าม</span><span>◉</span></div><div class='tile tile2'><span>คำ</span><span>∞</span></div><div class='tile tile3'><span>?</span></div><div class='tile tile4'>ฮ่า!</div></div></section><section class='entry'><div class='entryTitle'><h2>มาเล่นกัน!</h2><p>มีชื่อเล่นก็เข้าวงได้เลย</p></div><label for='name'>ชื่อเล่น</label>");
 h+=&format!("<input id='name' value='{}' maxlength='24' placeholder='เช่น มะม่วง' autocomplete='nickname'>",esc(&a.name));
 if a.join {h+=&format!("<label for='code'>รหัสห้อง</label><input id='code' class='codeInput' value='{}' maxlength='6' placeholder='123456' autocomplete='off' autocapitalize='characters' spellcheck='false'>",esc(&a.code))}
 if !a.error.is_empty(){h+=&format!("<p role='alert' class='error'>{}</p>",esc(&a.error))}
 h+="<div class='actions'>";if a.join{h+=&btn("เข้าห้อง","join","primary",a.busy);h+=&btn("กลับ","back","secondary",false)}else{h+=&btn("＋ สร้างห้องใหม่","create","primary",a.busy);h+=&btn("เข้าห้องเพื่อน","joinform","secondary",a.busy)}h+="</div></section><section class='games'><div class='sectionHead'><h2>เลือกเกมที่อยากเล่น</h2><span>3 เกม</span></div><div class='gameGrid'>";
 for g in &GAMES{h+=&format!("<button class='gameCard {}' data-act='detail' data-target='{}'><div class='gameTop'><strong style='font-size:32px'>{}</strong><span>{}+</span></div><h3>{}</h3><p>{}</p><div class='gameFoot'>วิธีเล่น <span>›</span></div></button>",g.color,g.id,g.icon,g.min,g.name,g.desc)}
 h+"</div></section>"
}
fn invite_url(code:&str)->String{
 let l=window().unwrap().location();
 format!("{}{}?room={}",l.origin().unwrap_or_default(),l.pathname().unwrap_or_default(),code)
}
fn qr_svg(url:&str)->String {
 let Ok(qr)=QrCode::with_error_correction_level(url.as_bytes(),EcLevel::M) else{return String::new()};
 let n=qr.width();let side=n+8;let mut path=String::new();
 for y in 0..n {for x in 0..n {if qr[(x,y)]==Color::Dark{path+=&format!("M{} {}h1v1h-1z",x+4,y+4)}}}
 format!("<svg class='roomQr' role='img' aria-label='QR Code สำหรับเข้าห้อง' xmlns='http://www.w3.org/2000/svg' viewBox='0 0 {side} {side}' shape-rendering='crispEdges'><rect width='{side}' height='{side}' fill='white'/><path d='{path}' fill='#111'/></svg>")
}
fn lobby(a:&App,r:&Value,host:bool)->String{let g=game(val(r,"mode"));let players=arr(r,"players");let mut h=format!("<section class='lobbyHero'><div><p class='kicker'>ห้องพร้อมแล้ว</p><h1>ชวนเพื่อน<br>เข้าปาร์ตี้!</h1><p>ให้เพื่อนสแกน QR ด้วยกล้องมือถือ หรือกรอกเลขห้อง 6 หลัก</p></div><div class='roomCode'><span class='scanLabel'>สแกนเพื่อเข้าห้อง</span>{}<span>หรือกรอกเลขห้อง</span><strong>{}</strong>{}</div></section><div class='lobbyGrid'><section class='panel'><div class='sectionHead'><h2>ผู้เล่น</h2><strong>{}/20</strong></div><div class='players'>",qr_svg(&invite_url(val(r,"code"))),esc(val(r,"code")),btn(if a.copied{"✓ คัดลอกแล้ว"}else{"คัดลอกลิงก์"},"copy","primary",false),players.len());
 for (i,p) in players.iter().enumerate(){let id=val(p,"id");let mut controls=String::new();if host&&g.id=="chain"{controls+=&target_btn("↑","order_up",id,"iconBtn compact",a.busy||i==0);controls+=&target_btn("↓","order_down",id,"iconBtn compact",a.busy||i+1==players.len());}if id==val(r,"host"){controls+="<span style='color:#f9d84e'>♛</span>"}else if host{controls+=&target_btn("×","kick",id,"iconBtn compact",a.busy)}h+=&format!("<div class='player'>{}<div><b>{}{}</b><small>{}{}</small></div><span class='playerControls'>{}</span></div>",avatar(p,i),esc(val(p,"name")),if id==val(r,"me"){" (คุณ)"}else{""},if g.id=="chain"{format!("ลำดับ {} · ",i+1)}else{String::new()},if id==val(r,"host"){"เจ้าของห้อง"}else{"พร้อมเล่น"},controls)}
 h+="</div></section><section class='panel'><div class='sectionHead'><h2>ตั้งค่าเกม</h2></div><div class='selectGames'>";
 for x in &GAMES {let sel=x.id==g.id;h+=&format!("<button class='choice {}' data-act='mode' data-target='{}'{}><strong>{}</strong><span>{}</span>{}</button>",if sel{format!("chosen {}",x.color)}else{String::new()},x.id,disabled(!host||a.busy),x.icon,x.name,if sel{"✓"}else{""})}
 h+="</div><div class='options customOptions'>";
 let config=|label:&str,id:&str,value:i64,min:i64,max:i64,unit:&str|format!("<label>{label}<div class='settingInput'><input type='number' id='{id}' min='{min}' max='{max}' value='{value}' inputmode='numeric'{}><span>{unit}</span></div></label>",disabled(!host||a.busy));
 match g.id {
 "taboo"=>{h+=&config("เวลา / เกม","seconds",num(r,"seconds"),15,3600,"วินาที");h+=&config("จำนวนเกม","rounds",num(r,"max"),1,20,"เกม");},
 "chain"=>{h+=&config("เวลาต่อคน","chain_seconds",num(r,"chain_seconds"),2,60,"วินาที");h+="<p class='muted'>ใช้ปุ่ม ↑ ↓ เรียงลำดับผู้เล่นก่อนเริ่ม</p>";},
 "spy"=>{h+=&config("จำนวนรอบคีย์เวิร์ด / คน","clue_rounds",num(r,"clue_rounds"),1,10,"รอบ");},
 _=>{}
 }
 h+=&format!("</div></section></div><div class='bottomAction'><p>{}</p>{}</div>",if players.len()<g.min{format!("ต้องมีอย่างน้อย {} คนเพื่อเริ่มเกม",g.min)}else if host{"พร้อมแล้ว เริ่มเกมได้เลย!".into()}else{"รอเจ้าของห้องเริ่มเกม".into()},if host{btn("▶ เริ่มเกม","start","primary large",a.busy||players.len()<g.min)}else{String::new()});h
}
fn dead(r:&Value,id:&str)->bool{arr(r,"hits").iter().any(|x|x.as_str()==Some(id))}
fn input_form(id:&str,value:&str,placeholder:&str,act:&str,label:&str,dis:bool)->String{format!("<div class='wordForm'><input id='{id}' value='{}' placeholder='{placeholder}' aria-label='{placeholder}' maxlength='45' autocomplete='off'{}>{}</div>",esc(value),disabled(dis),btn(label,act,"primary",dis))}
fn switch_bar(a:&App,r:&Value,host:bool)->String{
 let requester=val(r,"switch_request");
 if host&&!requester.is_empty(){
  format!("<section class='switchBar switchPrompt'><div><b>{} อยากเปลี่ยนเกม</b><p>กลับหน้ารอเลือกเกมใหม่โดยไม่ออกจากห้อง</p></div><div class='switchActions'>{}{}</div></section>",name_of(r,requester),btn("เปลี่ยนเกม","switch_game","primary",a.busy),btn("เล่นต่อ","dismiss_switch","secondary",a.busy))
 }else{
  format!("<section class='switchBar'>{}{}</section>",btn(if !host&&!requester.is_empty(){"ส่งคำขอเปลี่ยนเกมแล้ว"}else{"เบื่อแล้วอะ เปลี่ยนเกมกันเถอะ"} ,if host{"switch_game"}else{"request_switch"},"secondary switchButton",a.busy||(!host&&!requester.is_empty())),if !host&&!requester.is_empty(){"<small>รอเจ้าของห้องยืนยัน</small>"}else{""})
 }
}
fn chain_history(a:&App,r:&Value,allow_challenge:bool)->String{
 let words=arr(r,"words");let me=val(r,"me");let marked=r["challenge"]["word_index"].as_u64();let mut h=format!("<section class='chainHistory'><div class='sectionHead'><h3>ประวัติคำ</h3><span>{} คำ · ล่าสุดก่อน</span></div><div class='historyEntry'><div><small>คำเริ่มต้น</small><b>{}</b></div></div>",words.len(),esc(val(r,"prompt")));
 for (i,w) in words.iter().enumerate().rev(){let id=val(w,"by");let reject=w["rejected"]==true;let reviewed=w["reviewed"]==true;let selected=marked==Some(i as u64);h+=&format!("<div class='historyEntry {} {}'><div><small>{}. {}</small><b>{}</b>{}</div>{}</div>",if reject{"historyRejected"}else{""},if selected{"historySelected"}else{""},i+1,name_of(r,id),esc(val(w,"word")),if reject{"<small class='historyStatus'>✕ ถูกตัดออก</small>"}else if reviewed{"<small class='historyStatus'>✓ ตรวจแล้ว</small>"}else if selected{"<small class='historyStatus'>กำลังชาเลนจ์</small>"}else{""},if allow_challenge&&!dead(r,me)&&id!=me&&!dead(r,id)&&!reviewed&&!reject{target_btn("ชาเลนจ์","challenge_open",&i.to_string(),"secondary challengeWord",a.busy)}else{String::new()})}
 h+"</section>"
}
fn active(a:&App,r:&Value,host:bool)->String{
 let g=game(val(r,"mode"));let phase=val(r,"phase");let me=val(r,"me");let players=arr(r,"players");let turn=players.get(num(r,"turn").max(0) as usize).unwrap_or(&Value::Null);let turn_id=val(turn,"id");let myturn=turn_id==me;let secs=remaining(a);let is_dead=dead(r,me);let is_spy=r["isSpy"]==true;
 let alive=players.iter().filter(|p|!dead(r,val(p,"id"))).count();
 let round_label=match g.id{"taboo"=>format!("เกม {}/{}",num(r,"round"),num(r,"max")),"chain"=>format!("รอด {}/{}",alive,players.len()),"spy"=>format!("คีย์เวิร์ด {}/{}",arr(r,"words").len(),players.len()*num(r,"clue_rounds").max(1) as usize),_=>String::new()};
 let mut h= switch_bar(a,r,host)+&format!("<section class='gameHeader'><div class='modeLogo {}' style='font-size:32px'>{}</div><div><span class='muted'>{}</span><h2>{}</h2></div>{}</section><section class='playPanel'>",g.color,g.icon,round_label,g.name,if num(r,"until")>0&&phase!="result"{format!("<div id='timer' class='timer {}'>◷ {}:{:02}</div>",if secs<=10{"urgent"}else{""},secs/60,secs%60)}else{String::new()});
 if phase=="result" {
  let final_game=g.id!="taboo"||num(r,"round")>=num(r,"max");
  h+=&format!("<div style='font-size:50px'>🏆</div><h1 class='resultTitle'>{}</h1><h2>{}</h2><p>{}</p>",if final_game{"จบเกม!"}else{"จบรอบ!"},if val(r,"winner").is_empty(){String::new()}else{format!("{} ชนะ!",esc(val(r,"winner")))},esc(val(r,"verdict")));
  if g.id=="taboo"{h+="<div class='targetGrid'>";for (i,p) in players.iter().enumerate(){let id=val(p,"id");let kill=r["kills"][id].as_str().unwrap_or("");let guess=r["guesses"][id].as_str().unwrap_or("");h+=&format!("<div class='secret'><div class='targetName'>{}{}</div><strong>{}</strong><small>{}</small></div>",avatar(p,i),esc(val(p,"name")),esc(r["secrets"][id].as_str().unwrap_or("")),if dead(r,id){if kill.is_empty(){"ตุยเอง".into()}else{format!("ถูกคิลโดย {}",name_of(r,kill))}}else if guess.is_empty()&&alive==1{"รอดคนสุดท้าย • +1 คะแนน".into()}else if guess.is_empty(){"รอด • ไม่ได้ทาย".into()}else{format!("รอด • ทาย {}",esc(guess))})}h+="</div>"}
  if g.id=="chain"{h+=&chain_history(a,r,false)}
  if g.id=="spy"{h+=&format!("<div class='secret'><span>สายลับ</span><strong>{}</strong><span>คำลับคือ {}</span></div>",name_of(r,val(r,"spy")),esc(val(r,"spy_word")));}
  if host{h+=&btn(if final_game{"กลับห้องรอ"}else{"เล่นเกมถัดไป"},if final_game{"lobby"}else{"next"},"primary wide",a.busy)}else{h+="<p class='muted'>รอเจ้าของห้องดำเนินการ</p>"}
 }else{match g.id {
 "taboo"=>{
  if phase=="playing"{
   h+=&format!("<h2>{}</h2><div class='secret mine'><strong>◉ คำของคุณถูกซ่อน</strong></div><p class='muted'>พูดคุยกันจริง ๆ อย่าพูดคำของตัวเอง</p>",if is_dead{"คุณตุยแล้ว"}else{"อย่าหลุดคำของตัวเอง!"});
   if !is_dead{h+=&btn("☠ ตุยแล้ว — เลือกคนคิล","death_open","danger wide",a.busy)}
  }else if phase=="guess"{
   h+="<h2>หมดเวลา! ทายคำของตัวเอง</h2>";
   if is_dead{h+="<p class='muted'>คุณตุยแล้ว รอเฉลยคำ</p>"}else if r["guessDone"]==true{h+="<p class='muted'>ส่งคำทายแล้ว รอเพื่อนคนอื่น</p>"}else{h+="<p>ทายถูกได้ 1 คะแนน (ทายได้ครั้งเดียว)</p>";h+=&input_form("word",&a.word,"พิมพ์คำของตัวเอง","guess","ทาย",a.busy);h+=&btn("ข้ามคำทาย","guess_skip","textbutton",a.busy)}
   h+=&format!("<p class='muted'>ส่งคำทาย {}/{} คน</p>",num(r,"guessCount"),alive);
  }
  h+="<div class='targetGrid'>";for (i,p) in players.iter().enumerate().filter(|(_,p)|val(p,"id")!=me){let id=val(p,"id");h+=&format!("<div class='secret {}'><div class='targetName'>{}{}</div><strong>{}</strong><small>{}</small></div>",if dead(r,id){"caught"}else{""},avatar(p,i),esc(val(p,"name")),esc(r["secrets"][id].as_str().unwrap_or("")),if dead(r,id){"☠ ตุยแล้ว"}else{"ยังรอด"})}h+="</div>";
 },
 "chain"=>{
  if phase=="challenge"{
   let c=&r["challenge"];let target=val(c,"target");let picked=c["word_index"].as_u64().and_then(|i|arr(r,"words").get(i as usize)).map(|w|val(w,"word")).unwrap_or("");h+=&format!("<div class='statusPill'>หยุดเกม • ชาเลนจ์</div><h2>ชาเลนจ์คำของ {}</h2><div class='bigWord lime'>{}</div><p>โดย {} · เหตุผล: {}</p><p class='muted'>ตรวจคำกับประวัติด้านล่าง แล้วโหวตว่าผิดกติกาหรือไม่</p>",name_of(r,target),esc(picked),name_of(r,val(c,"by")),esc(val(c,"reason")));
   if val(c,"reason").is_empty(){if me==val(c,"by"){h+="<p>เกมหยุดแล้ว เลือกเหตุผลของคุณ</p><div class='dialogChoices'>";for reason in ["ไม่เชื่อม","คำซ้ำ","ไม่ใช่คำนาม"]{h+=&target_btn(reason,"challenge_reason",reason,"secondary wide",a.busy)}h+="</div>";h+=&btn("ยกเลิกชาเลนจ์","challenge_cancel","textbutton",a.busy)}else{h+="<p class='muted'>รอผู้ชาเลนจ์เลือกเหตุผล</p>"}}else if is_dead{h+="<p class='muted'>รอผลชาเลนจ์</p>"}else if me==target{h+="<p class='muted'>คุณถูกชาเลนจ์ รอผลโหวต</p>";h+=&btn("ยอมรับว่าผิดกติกา","challenge_accept","danger wide",a.busy)}else if c["voted"]==true{h+="<p>โหวตแล้ว รอผล</p>"}else{h+="<div class='actions localActions'>";h+=&btn("ผิดกติกา","challenge_yes","danger",a.busy);h+=&btn("ไม่ผิด","challenge_no","secondary",a.busy);h+="</div>"}
   h+=&format!("<p class='muted'>โหวต {}/{} คน</p>",num(c,"voteCount"),alive.saturating_sub(1));
  }else{
   let latest=arr(r,"words").iter().rev().find(|w|w["rejected"]!=true).map(|w|val(w,"word")).unwrap_or(val(r,"prompt"));
   h+=&format!("<p class='muted'>คำล่าสุด</p><div class='bigWord lime'>{}</div><h2>{}</h2><p class='muted'>พิมพ์คำนามเชื่อมคำล่าสุด • ตรวจคำซ้ำจากประวัติด้วยตัวเอง</p>",esc(latest),if is_dead{"คุณตุยแล้ว รอดูการแข่งขัน".into()}else if myturn{"ตาคุณแล้ว! พิมพ์คำเลย".into()}else{format!("ตาของ {}",esc(val(turn,"name")))});
   h+=&input_form("word",&a.word,"พิมพ์คำเชื่อม","word","ส่ง",a.busy||!myturn||is_dead);
  }
  h+=&chain_history(a,r,phase=="playing");
  h+="<div class='turnList'>";for (i,p) in players.iter().enumerate(){let id=val(p,"id");h+=&format!("<div class='turnItem {}'>{}<span>{}</span><small>{}</small></div>",if dead(r,id){"eliminated"}else if id==turn_id{"current"}else{""},avatar(p,i),esc(val(p,"name")),if dead(r,id){format!("☠ {}",esc(r["kills"][id].as_str().unwrap_or("ตุย")))}else if id==turn_id{"กำลังเล่น".into()}else{"รอคิว".into()})}h+="</div>";
 },
 "spy"=>{
  h+=&format!("<p class='muted'>{}</p><div class='bigWord purple'>{}</div>",if is_spy{"บทบาทของคุณ (อย่าให้เพื่อนเห็น)"}else{"คำลับของคุณ"},if is_spy{"คุณคือสายลับ".into()}else{esc(r["secrets"][me].as_str().unwrap_or(""))});
  if phase=="playing"{let round=arr(r,"words").len()/players.len().max(1)+1;h+=&format!("<h2>{}</h2><p class='muted'>รอบคีย์เวิร์ด {}/{} • พิมพ์ใบ้โดยไม่บอกคำลับตรง ๆ</p>",if myturn{"ตาคุณแล้ว!".into()}else{format!("ตาของ {}",esc(val(turn,"name")))},round,num(r,"clue_rounds"));h+=&input_form("word",&a.word,"พิมพ์คีย์เวิร์ด","clue","ส่ง",a.busy||!myturn);}
  if phase=="vote"{h+=&format!("<h2>เลือกคนที่คิดว่าเป็นสายลับ</h2><p>{}/{} คนโหวตแล้ว</p><div class='targetGrid'>",num(r,"voteCount"),players.len());for (i,p) in players.iter().enumerate().filter(|(_,p)|val(p,"id")!=me){h+=&target_btn(&format!("{}{}",avatar(p,i),esc(val(p,"name"))),"vote",val(p,"id"),"secondary vote",a.busy||r["voted"]==true)}h+="</div>";if r["voted"]==true{h+="<p class='muted'>โหวตแล้ว รอเพื่อนคนอื่น</p>"}}
  if is_spy{h+="<div class='spyGuess'><h3>ทายคำลับเพื่อชนะทันที</h3>";h+=&input_form("spy_guess",&a.spy_guess,"พิมพ์คำที่คิดว่าใช่","spy_guess","ทาย",a.busy);if r["spy_guess_wrong"]==true{h+="<p class='muted'>ยังไม่ถูก ลองใหม่ได้ (เว้น 3 วินาที)</p>"}h+="</div>"}
  h+="<div class='clueList'><h3>คีย์เวิร์ดของทุกคน</h3>";for (i,w) in arr(r,"words").iter().enumerate(){h+=&format!("<div><small>รอบ {} · {}</small><b>{}</b></div>",i/players.len().max(1)+1,name_of(r,val(w,"by")),esc(val(w,"word")))}h+="</div>";
 },_=>{}
 }}
 h+="</section><section class='panel score'><div class='sectionHead'><h2>🏆 ตารางคะแนน</h2></div>";let mut sort:Vec<_>=players.iter().collect();sort.sort_by_key(|p|std::cmp::Reverse(num(p,"score")));for (i,p) in sort.iter().enumerate(){let id=val(p,"id");h+=&format!("<div class='player'>{}<div><b>{}{}</b>{}</div><strong>{} คะแนน</strong></div>",avatar(p,i),esc(val(p,"name")),if id==me{" (คุณ)"}else{""},if dead(r,id){"<small>☠ ตุยแล้ว</small>"}else{""},num(p,"score"))}h+"</section>"
}
fn render(){APP.with(|ar|{let a=ar.borrow();let r=&a.room;let mut h=header(&a);if r.is_null(){h+=&home(&a)}else{h+=&format!("<div class='roomTop'>{}<span>ห้อง <strong>{}</strong></span></div>",btn("‹ ออกจากห้อง","leave","textbutton",a.busy),esc(val(r,"code")));let host=val(r,"me")==val(r,"host");h+=&if val(r,"phase")=="lobby"{lobby(&a,r,host)}else{active(&a,r,host)};if !a.error.is_empty(){h+=&format!("<p role='alert' class='error'>{}</p>",esc(&a.error))}}h+="<footer>Party Play <span>·</span> เล่นด้วยกัน สนุกกว่า</footer>";if !a.detail.is_empty(){let g=game(&a.detail);h+=&format!("<div class='overlay'><section class='modal'><div class='sectionHead'><div class='modeLogo {}' style='font-size:32px'>{}</div>{}</div><h2>{}</h2><p class='muted'>{}–20 คน</p><p>{}</p>{}</section></div>",g.color,g.icon,btn("×","close","iconBtn",false),g.name,g.min,g.rules,btn("เข้าใจแล้ว","close","primary wide",false))}
 if a.dialog=="death"&&val(r,"phase")=="playing"&&!dead(r,val(r,"me")){h+="<div class='overlay'><section class='modal'><h2>ใครทำให้คุณตุย?</h2><p>เลือกผู้เล่นที่ทำให้คุณพูดคำของตัวเอง คนคิลได้ 2 คะแนน</p><div class='dialogChoices'>";for (i,p) in arr(r,"players").iter().enumerate().filter(|(_,p)|val(p,"id")!=val(r,"me")){h+=&target_btn(&format!("{}{}",avatar(p,i),esc(val(p,"name"))),"death_confirm",val(p,"id"),"secondary vote",a.busy)}h+="</div>";h+=&btn("ตุยเอง ไม่มีคนคิล","death_self","danger wide",a.busy);h+=&btn("ยกเลิก","dialog_close","textbutton",a.busy);h+="</section></div>"}
 if a.dialog=="challenge"&&val(r,"phase")=="playing"&&val(r,"mode")=="chain"{h+=&format!("<div class='overlay'><section class='modal'><h2>ชาเลนจ์ {}</h2><p>เลือกเหตุผล เกมจะหยุดทันทีเพื่อโหวต</p><div class='dialogChoices'>",name_of(r,&a.dialog_target));for reason in ["ไม่เชื่อม","คำซ้ำ","ไม่ใช่คำนาม"]{h+=&target_btn(reason,"challenge_confirm",reason,"secondary wide",a.busy)}h+="</div>";h+=&btn("ยกเลิก","dialog_close","textbutton",a.busy);h+="</section></div>"}
 let d=doc();let focus=d.active_element().and_then(|e|e.get_attribute("id"));let cursor=d.active_element().and_then(|e|e.dyn_into::<HtmlInputElement>().ok()).and_then(|e|e.selection_start().ok().flatten());d.get_element_by_id("app").unwrap().set_inner_html(&h);if let Some(id)=focus{if let Some(e)=d.get_element_by_id(&id).and_then(|e|e.dyn_into::<HtmlInputElement>().ok()){let _=e.focus();if let Some(pos)=cursor{let _=e.set_selection_range(pos,pos);}}}
})}
fn store(k:&str,v:&str){if let Ok(Some(s))=window().unwrap().local_storage(){let _=s.set_item(k,v);}}
fn get(k:&str)->String{window().unwrap().local_storage().ok().flatten().and_then(|s|s.get_item(k).ok().flatten()).unwrap_or_default()}
fn remove(k:&str){if let Ok(Some(s))=window().unwrap().local_storage(){let _=s.remove_item(k);}}
fn schedule(action:String,params:Value){let cb=Closure::once(move||call(&action,params,false));let _=window().unwrap().set_timeout_with_callback_and_timeout_and_arguments_0(cb.as_ref().unchecked_ref(),75);cb.forget();}
fn call(action:&str,params:Value,quiet:bool){
 let req=APP.with(|ar|{let mut a=ar.borrow_mut();if a.pending{return None}a.pending=true;if !quiet{a.busy=true;a.error.clear()}let mut body=json!({"action":action,"name":a.name,"code":a.code,"token":a.token});if let Some(o)=params.as_object(){for (k,v) in o{body[k]=v.clone()}}Some(body)});
 let Some(body)=req else{if !quiet{schedule(action.into(),params)}return};if !quiet{render()}
 let act=action.to_string();spawn_local(async move{
 let sent=js_sys::Date::now();
 let outcome:Result<(u16,Value),JsValue>=async{let url=API;let init=RequestInit::new();init.set_method("POST");init.set_body(&JsValue::from_str(&body.to_string()));let req=Request::new_with_str_and_init(url,&init)?;req.headers().set("Content-Type","application/json")?;let response:Response=JsFuture::from(window().unwrap().fetch_with_request(&req)).await?.dyn_into()?;let status=response.status();let text=JsFuture::from(response.text()?).await?.as_string().unwrap_or_default();let data=serde_json::from_str(&text).map_err(|e|JsValue::from_str(&e.to_string()))?;Ok((status,data))}.await;
 let redraw=APP.with(|ar|{let mut a=ar.borrow_mut();a.pending=false;a.busy=false;let mut redraw=!quiet;match outcome{
 Ok((status,data)) if status>=200&&status<300=>{if data["left"]==true{a.room=Value::Null;a.token.clear();a.code.clear();a.join=false;remove("wongkham-session");redraw=true}else if data["room"].is_object(){let mut r=data["room"].clone();a.offset=num(&r,"now") as f64-(sent+js_sys::Date::now())/2.0;r.as_object_mut().unwrap().remove("now");if let Some(t)=data["token"].as_str(){a.token=t.into()}a.code=val(&r,"code").into();store("wongkham-session",&json!({"code":a.code,"token":a.token}).to_string());let changed=a.room!=r||!a.online;redraw|=changed;if val(&r,"mode")=="chain"&&num(&a.room,"turn")!=num(&r,"turn"){a.word.clear();}if val(&a.room,"phase")!=val(&r,"phase")||num(&a.room,"round")!=num(&r,"round"){a.dialog.clear();a.dialog_target.clear();a.word.clear();a.spy_guess.clear()}a.room=r;a.online=true;if ["word","clue","guess","guess_skip"].contains(&act.as_str()){a.word.clear()}if act=="spy_guess"{a.spy_guess.clear()}if ["death","challenge","lobby","next","start"].contains(&act.as_str()){a.dialog.clear();a.dialog_target.clear();a.word.clear();a.spy_guess.clear()}}}
 Ok((status,data))=>{if quiet&&[403,404].contains(&status){a.room=Value::Null;a.token.clear();a.code.clear();remove("wongkham-session");a.error=val(&data,"error").into();redraw=true}else if !quiet{a.error=val(&data,"error").into()}else{redraw|=a.online;a.online=false}}
 Err(_)=>{if !quiet{a.error="เชื่อมต่อไม่ได้ ลองใหม่อีกครั้ง".into()}else{redraw|=a.online;a.online=false}}
 }redraw});if redraw{render()}
 });
}
fn beep(){if !APP.with(|a|a.borrow().sound){return}if let Ok(c)=web_sys::AudioContext::new(){if let (Ok(o),Ok(g))=(c.create_oscillator(),c.create_gain()){o.set_type(web_sys::OscillatorType::Sine);o.frequency().set_value(520.);g.gain().set_value(0.06);let _=o.connect_with_audio_node(&g);let _=g.connect_with_audio_node(&c.destination());let _=o.start();let _=o.stop_with_when(c.current_time()+0.14);let cl=c.clone();let cb=Closure::once(move||{let _=cl.close();});let _=window().unwrap().set_timeout_with_callback_and_timeout_and_arguments_0(cb.as_ref().unchecked_ref(),300);cb.forget();}}}
fn action(act:&str,target:&str){
 if !["sound","help","detail","close"].contains(&act){beep();}
 match act{
 "home"|"back"|"joinform"=>{APP.with(|ar|{let mut a=ar.borrow_mut();if a.room.is_null(){a.join=act=="joinform";a.detail.clear();a.error.clear()}});render()}
 "help"|"detail"=>{APP.with(|ar|{let mut a=ar.borrow_mut();a.detail=if act=="detail"{target.into()}else{game(val(&a.room,"mode")).id.into()}});render()}
 "close"=>{APP.with(|a|a.borrow_mut().detail.clear());render()}
 "sound"=>{APP.with(|a|{let mut a=a.borrow_mut();a.sound=!a.sound});beep();render()}
 "create"|"join"=>{let valid=APP.with(|ar|{let mut a=ar.borrow_mut();if a.name.trim().is_empty(){a.error="ตั้งชื่อเล่นก่อนนะ".into();false}else if act=="join"&&a.code.len()!=6{a.error="กรุณาใส่รหัสห้อง 6 ตัว".into();false}else{a.name=a.name.trim().into();store("wongkham-name",&a.name);true}});if valid{call(act,json!({}),false)}else{render()}}
 "copy"=>{let code=APP.with(|a|a.borrow().code.clone());let url=invite_url(&code);spawn_local(async move{let result=JsFuture::from(window().unwrap().navigator().clipboard().write_text(&url)).await;APP.with(|a|{let mut a=a.borrow_mut();a.copied=result.is_ok();if !a.copied{a.error=format!("คัดลอกไม่สำเร็จ ใช้รหัสห้อง {code} แทนได้")}});render();});}
 "mode"=>call("settings",json!({"mode":target}),false),
 "word"=>{let (word,until)=APP.with(|a|{let a=a.borrow();(a.word.clone(),num(&a.room,"until"))});if !word.trim().is_empty(){call("word",json!({"word":word,"turn_until":until}),false)}},
 "clue"|"guess"=>{let word=APP.with(|a|a.borrow().word.clone());if !word.trim().is_empty(){call(act,json!({"word":word}),false)}}
 "guess_skip"=>call("guess",json!({"word":""}),false),
 "spy_guess"=>{let word=APP.with(|a|a.borrow().spy_guess.clone());if !word.trim().is_empty(){call(act,json!({"word":word}),false)}}
 "leave"=>{if window().unwrap().confirm_with_message("ออกจากห้องนี้หรือไม่?").unwrap_or(false){call("leave",json!({}),false)}}
 "death_open"=>{APP.with(|a|a.borrow_mut().dialog="death".into());render()}
 "death_confirm"|"death_self"=>call("death",json!({"target":if act=="death_self"{""}else{target}}),false),
 "challenge_open"=>{let until=APP.with(|a|num(&a.borrow().room,"until"));if let Ok(i)=target.parse::<usize>(){call("challenge",json!({"word_index":i,"turn_until":until}),false)}}
 "challenge_reason"=>call("challenge_reason",json!({"reason":target}),false),
 "challenge_cancel"=>call("challenge_cancel",json!({}),false),
 "challenge_confirm"=>{let t=APP.with(|a|a.borrow().dialog_target.clone());call("challenge",json!({"target":t,"reason":target}),false)}
 "dialog_close"=>{APP.with(|a|a.borrow_mut().dialog.clear());render()}
 "challenge_yes"|"challenge_no"=>call("challenge_vote",json!({"agree":act=="challenge_yes"}),false),
 "challenge_accept"=>call("challenge_accept",json!({}),false),
 "order_up"|"order_down"=>call("order",json!({"target":target,"direction":if act=="order_up"{"up"}else{"down"}}),false),
 "kick"|"vote"=>call(act,json!({"target":target}),false),
 "pass"=>{let until=APP.with(|a|num(&a.borrow().room,"until"));call("pass",json!({"turn_until":until}),false)},
 "switch_game"=>{if window().unwrap().confirm_with_message("เปลี่ยนเกมตอนนี้หรือไม่? เกมนี้จะจบและคะแนนจะเริ่มใหม่ แต่ทุกคนยังอยู่ในห้องเดิม").unwrap_or(false){call("switch_game",json!({}),false)}},
 "request_switch"|"dismiss_switch"=>call(act,json!({}),false),
 "start"|"next"|"lobby"=>call(act,json!({}),false),
 _=>{}
 }
}
#[wasm_bindgen(start)]
pub fn start()->Result<(),JsValue>{
 let d=doc();let root=d.get_element_by_id("app").unwrap();APP.with(|ar|{let mut a=ar.borrow_mut();a.name=get("wongkham-name");let q=web_sys::UrlSearchParams::new_with_str(&window().unwrap().location().search().unwrap_or_default()).ok().and_then(|x|x.get("room"));if let Some(c)=&q{a.code=c.to_uppercase().chars().take(6).collect();a.join=true}if let Ok(v)=serde_json::from_str::<Value>(&get("wongkham-session")){if q.is_none()||q.as_deref()==Some(val(&v,"code")){a.code=val(&v,"code").into();a.token=val(&v,"token").into();}}});render();
 let click=Closure::<dyn FnMut(Event)>::new(move|e:Event|{if let Some(el)=e.target().and_then(|t|t.dyn_into::<Element>().ok()).and_then(|x|x.closest("[data-act]").ok().flatten()){let act=el.get_attribute("data-act").unwrap_or_default();let target=el.get_attribute("data-target").unwrap_or_default();action(&act,&target)}});root.add_event_listener_with_callback("click",click.as_ref().unchecked_ref())?;click.forget();
 let input=Closure::<dyn FnMut(Event)>::new(move|e:Event|{if let Some(el)=e.target().and_then(|t|t.dyn_into::<HtmlInputElement>().ok()){APP.with(|a|{let mut a=a.borrow_mut();match el.id().as_str(){"name"=>a.name=el.value(),"code"=>{let c:String=el.value().to_uppercase().chars().filter(|x|x.is_ascii_alphanumeric()).take(6).collect();el.set_value(&c);a.code=c},"word"=>a.word=el.value(),"spy_guess"=>a.spy_guess=el.value(),_=>{}}})}});root.add_event_listener_with_callback("input",input.as_ref().unchecked_ref())?;input.forget();
 let key=Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move|e:web_sys::KeyboardEvent|{if e.key()=="Enter"{if let Some(el)=e.target().and_then(|t|t.dyn_into::<HtmlInputElement>().ok()){if el.id()=="word"{e.prevent_default();let act=APP.with(|a|match val(&a.borrow().room,"mode"){"taboo"=>"guess","chain"=>"word",_=>"clue"});action(act,"")}else if el.id()=="spy_guess"{e.prevent_default();action("spy_guess","")}else if el.id()=="name"||el.id()=="code"{e.prevent_default();let join=APP.with(|a|a.borrow().join);action(if join{"join"}else{"create"},"");}}}});root.add_event_listener_with_callback("keydown",key.as_ref().unchecked_ref())?;key.forget();
 let change=Closure::<dyn FnMut(Event)>::new(move|e:Event|{if let Some(el)=e.target().and_then(|t|t.dyn_into::<HtmlInputElement>().ok()){let id=el.id();let key=match id.as_str(){"seconds"=>"seconds","rounds"=>"max","chain_seconds"=>"chain_seconds","clue_rounds"=>"clue_rounds",_=>return};if let Ok(n)=el.value().parse::<u32>(){let (min,max)=match key{"seconds"=>(15,3600),"max"=>(1,20),"chain_seconds"=>(2,60),_=>(1,10)};let mut b=json!({});b[key]=json!(n.clamp(min,max));call("settings",b,false)}else{render()}}});root.add_event_listener_with_callback("change",change.as_ref().unchecked_ref())?;change.forget();
 let poll=Closure::<dyn FnMut()>::new(move||{let active=APP.with(|a|!a.borrow().token.is_empty());if active{call("state",json!({}),true)}});window().unwrap().set_interval_with_callback_and_timeout_and_arguments_0(poll.as_ref().unchecked_ref(),1200)?;poll.forget();
 let tick=Closure::<dyn FnMut()>::new(move||{if let Some(el)=doc().get_element_by_id("timer"){let secs=APP.with(|a|remaining(&a.borrow()));el.set_text_content(Some(&format!("◷ {}:{:02}",secs/60,secs%60)));el.set_class_name(if secs<=10{"timer urgent"}else{"timer"});}});window().unwrap().set_interval_with_callback_and_timeout_and_arguments_0(tick.as_ref().unchecked_ref(),250)?;tick.forget();
 if APP.with(|a|!a.borrow().token.is_empty()){call("state",json!({}),true)}Ok(())
}
