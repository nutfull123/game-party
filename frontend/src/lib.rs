use wasm_bindgen::{prelude::*,JsCast};
use wasm_bindgen_futures::{spawn_local,JsFuture};
use serde_json::{json,Value};
use qrcode::{QrCode, Color, EcLevel};
use std::cell::RefCell;
use web_sys::{window,Document,Element,Event,HtmlInputElement,HtmlSelectElement,Request,RequestInit,Response};
const API:&str="https://wong-kham-party.ochreigloo16.chatgpt.site/api/room";
struct Game {id:&'static str,name:&'static str,icon:&'static str,color:&'static str,desc:&'static str,min:usize,rules:&'static str}
const GAMES:[Game;4]=[
 Game{id:"taboo",name:"คำต้องห้าม",icon:"◉",color:"pink",desc:"ชวนเพื่อนพูดคำที่เจ้าตัวไม่รู้ ห้ามหลุดปาก!",min:2,rules:"ทุกคนได้รับคำต้องห้ามของตัวเองที่มองไม่เห็น แต่เห็นคำของเพื่อน ชวนคุยให้เพื่อนพูดคำนั้นแล้วกดจับได้ ผู้จับได้ +1 และคนที่ไม่หลุดจนจบรอบได้ +1 ใช้เสียงจากภายนอกเกมหรืออยู่ด้วยกัน"},
 Game{id:"chain",name:"คำต้องเชื่อม",icon:"∞",color:"lime",desc:"ต่อคำให้เกี่ยวข้องกัน อย่าซ้ำคำเดิม",min:2,rules:"ผลัดกันพิมพ์คำที่เกี่ยวข้องกับคำล่าสุด เช่น ทะเล → ปลา → ตู้ปลา คำที่ส่งสำเร็จได้ +1 เจ้าของห้องสามารถตัดคำล่าสุดที่ไม่เกี่ยวข้องออกได้"},
 Game{id:"category",name:"ตอบตามหมวด",icon:"▤",color:"blue",desc:"คิดคำในหมวดที่กำหนดให้ไวที่สุด",min:2,rules:"ต่อคิวตอบคำที่อยู่ในหมวด เช่น ผลไม้ → มะม่วง → ส้ม ห้ามตอบซ้ำ ทุกคำที่ส่งได้ +1 เจ้าของห้องตรวจคำตอบและตัดคำล่าสุดที่ผิดได้"},
 Game{id:"spy",name:"จับสายลับ",icon:"◎",color:"purple",desc:"ใครได้คำต่างจากเพื่อน? สังเกตดี ๆ แล้วโหวต",min:3,rules:"ทุกคนได้รับคำลับ ส่วนสายลับหนึ่งคนได้รับคำที่คล้ายกันแต่ต่างจากคนอื่น ผลัดกันพูดใบ้โดยไม่บอกคำตรง ๆ โหวตคนที่น่าสงสัย ถ้าจับได้ทีมผู้เล่นได้ +2 ถ้ารอดสายลับได้ +2"},
];
const COLORS:[&str;6]=["#f7a8da","#c4f16a","#9bb9ff","#ffb575","#c6b2ff","#f8dc63"];
#[derive(Default)]struct App {room:Value,token:String,code:String,name:String,word:String,error:String,detail:String,join:bool,pending:bool,busy:bool,online:bool,copied:bool,sound:bool,offset:f64}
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
 h+="<div class='actions'>";if a.join{h+=&btn("เข้าห้อง","join","primary",a.busy);h+=&btn("กลับ","back","secondary",false)}else{h+=&btn("＋ สร้างห้องใหม่","create","primary",a.busy);h+=&btn("เข้าห้องเพื่อน","joinform","secondary",a.busy)}h+="</div></section><section class='games'><div class='sectionHead'><h2>เลือกเกมที่อยากเล่น</h2><span>4 เกม</span></div><div class='gameGrid'>";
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
 for (i,p) in players.iter().enumerate(){let id=val(p,"id");h+=&format!("<div class='player'>{}<div><b>{}{}</b><small>{}</small></div>{}</div>",avatar(p,i),esc(val(p,"name")),if id==val(r,"me"){" (คุณ)"}else{""},if id==val(r,"host"){"เจ้าของห้อง"}else{"พร้อมเล่น"},if id==val(r,"host"){"<span style='color:#f9d84e'>♛</span>".into()}else if host{target_btn("×","kick",id,"iconBtn",a.busy)}else{String::new()})}
 h+="</div></section><section class='panel'><div class='sectionHead'><h2>ตั้งค่าเกม</h2></div><div class='selectGames'>";
 for x in &GAMES {let sel=x.id==g.id;h+=&format!("<button class='choice {}' data-act='mode' data-target='{}'{}><strong>{}</strong><span>{}</span>{}</button>",if sel{format!("chosen {}",x.color)}else{String::new()},x.id,disabled(!host||a.busy),x.icon,x.name,if sel{"✓"}else{""})}
 h+="</div><div class='options'><label>เวลา / รอบ";h+=&format!("<select id='seconds'{}>",disabled(!host||a.busy));for x in [30,60,90,120,180]{h+=&format!("<option value='{x}'{}>{x} วินาที</option>",if num(r,"seconds")==x{" selected"}else{""})}h+="</select></label><label>จำนวนรอบ";h+=&format!("<select id='rounds'{}>",disabled(!host||a.busy));for x in [1,3,5,10]{h+=&format!("<option value='{x}'{}>{x} รอบ</option>",if num(r,"max")==x{" selected"}else{""})}
 h+=&format!("</select></label></div></section></div><div class='bottomAction'><p>{}</p>{}</div>",if players.len()<g.min{format!("ต้องมีอย่างน้อย {} คนเพื่อเริ่มเกม",g.min)}else if host{"พร้อมแล้ว เริ่มเกมได้เลย!".into()}else{"รอเจ้าของห้องเริ่มเกม".into()},if host{btn("▶ เริ่มเกม","start","primary large",a.busy||players.len()<g.min)}else{String::new()});h
}
fn active(a:&App,r:&Value,host:bool)->String{
 let g=game(val(r,"mode"));let phase=val(r,"phase");let me=val(r,"me");let players=arr(r,"players");let turn=players.get(num(r,"turn").max(0) as usize).unwrap_or(&Value::Null);let myturn=val(turn,"id")==me;let secs=remaining(a);
 let mut h=format!("<section class='gameHeader'><div class='modeLogo {}' style='font-size:32px'>{}</div><div><span class='muted'>รอบ {}/{}</span><h2>{}</h2></div>{}</section><section class='playPanel'>",g.color,g.icon,num(r,"round"),num(r,"max"),g.name,if phase!="result"{format!("<div id='timer' class='timer {}'>◷ {}:{:02}</div>",if secs<=10{"urgent"}else{""},secs/60,secs%60)}else{String::new()});
 if phase=="playing"{match g.id{
 "taboo"=>{h+="<h2>อย่าหลุดคำของตัวเอง!</h2><p class='muted'>ชวนเพื่อนคุยแล้วกดจับเมื่อเขาหลุดคำ</p><div class='secret mine'><strong>◉ คำของคุณถูกซ่อน</strong></div><div class='targetGrid'>";let hits=arr(r,"hits");for (i,p) in players.iter().enumerate().filter(|(_,p)|val(p,"id")!=me){let id=val(p,"id");let hit=hits.iter().any(|x|x.as_str()==Some(id));h+=&format!("<div class='secret {}'><div class='targetName'>{}{}</div><strong>{}</strong>{}</div>",if hit{"caught"}else{""},avatar(p,i),esc(val(p,"name")),esc(r["secrets"][id].as_str().unwrap_or("")),target_btn(if hit{"จับได้แล้ว"}else{"จับได้!"},"hit",id,"secondary",a.busy||hit||hits.iter().any(|x|x.as_str()==Some(me))));}h+="</div>";if hits.iter().any(|x|x.as_str()==Some(me)){h+="<p class='error'>คุณหลุดคำแล้ว! รอจบรอบ</p>"}}
 "spy"=>h+=&format!("<p class='muted'>คำลับของคุณ</p><div class='bigWord purple'>{}</div><h2>ใครกันนะที่ไม่เข้าพวก?</h2><p>ผลัดกันบอกใบ้เกี่ยวกับคำของตัวเอง อย่าพูดคำตรง ๆ พอหมดเวลาจะเปิดให้โหวต</p>",esc(r["secrets"][me].as_str().unwrap_or(""))),
 _=>{let words=arr(r,"words");let prompt=if g.id=="chain"{words.last().map(|w|val(w,"word")).unwrap_or("")}else{val(r,"prompt")};h+=&format!("<p class='muted'>{}</p><div class='bigWord {}'>{}</div><h2>{}</h2><p class='muted'>{}</p><div class='wordForm'><input id='word' value='{}' placeholder='พิมพ์คำตอบ...' maxlength='45'{}>{}</div><div class='wordHistory'>",if g.id=="chain"{"เชื่อมคำนี้"}else{"หมวดหมู่"},g.color,esc(prompt),if myturn{"ตาคุณแล้ว!".into()}else{format!("ตาของ {}",esc(val(turn,"name")))},if g.id=="chain"{"พิมพ์คำที่เกี่ยวข้องกับคำล่าสุด"}else{"พิมพ์คำที่อยู่ในหมวดนี้"},esc(&a.word),disabled(!myturn||a.busy),btn("ส่ง","word","primary",!myturn||a.busy));for w in words{h+=&format!("<span>{}</span>",esc(val(w,"word")))}h+="</div>";if host&&words.iter().any(|w|!val(w,"by").is_empty()){h+=&btn("ตัดคำล่าสุด (ไม่ตรงกติกา)","reject","textbutton",a.busy)}}
 }if host{h+=&btn(if g.id=="spy"{"เปิดโหวต"}else{"จบรอบ"},"end","secondary wide",a.busy)}}
 else if phase=="vote"{h+=&format!("<h2>โหวตสายลับ!</h2><p>โหวตแล้วแก้ไม่ได้ • {}/{} คนโหวตแล้ว</p><div class='targetGrid'>",num(r,"voteCount"),players.len());for (i,p) in players.iter().enumerate().filter(|(_,p)|val(p,"id")!=me){h+=&target_btn(&format!("{}{}",avatar(p,i),esc(val(p,"name"))),"vote",val(p,"id"),"secondary vote",a.busy||r["voted"].as_bool().unwrap_or(false))}h+="</div>";if r["voted"].as_bool()==Some(true){h+="<p class='muted'>โหวตแล้ว รอเพื่อนคนอื่น</p>"}if host{h+=&btn("ปิดโหวต","end","secondary wide",a.busy)}}
 else{h+=&format!("<div style='font-size:54px;color:#f9d84e'>🏆</div><h1 style='color:#f9d84e'>{}</h1><h2>{}</h2><p>{}</p>",if num(r,"round")>=num(r,"max"){"จบเกม!"}else{"จบรอบ!"},if val(r,"winner").is_empty(){String::new()}else{format!("{} ชนะ!",esc(val(r,"winner")))},esc(val(r,"verdict")));if g.id=="spy"{let spy=val(r,"spy");let others=r["secrets"].as_object().and_then(|o|o.iter().find(|(k,_)|k.as_str()!=spy)).and_then(|(_,v)|v.as_str()).unwrap_or("");h+=&format!("<div class='secret'><span>สายลับคือ</span><strong>{}</strong><small>คำของสายลับ: {} • คำของเพื่อน: {}</small></div>",name_of(r,spy),esc(r["secrets"][spy].as_str().unwrap_or("")),esc(others))}if g.id=="taboo"{h+="<div class='wordHistory'>";for p in players{h+=&format!("<span>{}: {}</span>",esc(val(p,"name")),esc(r["secrets"][val(p,"id")].as_str().unwrap_or("")))}h+="</div>"}if host{let end=num(r,"round")>=num(r,"max");h+=&btn(if end{"กลับห้องรอ"}else{"รอบถัดไป"},if end{"lobby"}else{"next"},"primary wide",a.busy)}else{h+="<p class='muted'>รอเจ้าของห้องดำเนินการ</p>"}}
 h+="</section><section class='panel score'><div class='sectionHead'><h2>🏆 ตารางคะแนน</h2></div>";let mut sort:Vec<_>=players.iter().collect();sort.sort_by_key(|p|std::cmp::Reverse(num(p,"score")));for (i,p) in sort.iter().enumerate(){h+=&format!("<div class='player'>{}<div><b>{}{}</b></div><strong>{} คะแนน</strong></div>",avatar(p,i),esc(val(p,"name")),if val(p,"id")==me{" (คุณ)"}else{""},num(p,"score"))}h+"</section>"
}
fn render(){APP.with(|ar|{let a=ar.borrow();let r=&a.room;let mut h=header(&a);if r.is_null(){h+=&home(&a)}else{h+=&format!("<div class='roomTop'>{}<span>ห้อง <strong>{}</strong></span></div>",btn("‹ ออกจากห้อง","leave","textbutton",a.busy),esc(val(r,"code")));let host=val(r,"me")==val(r,"host");h+=&if val(r,"phase")=="lobby"{lobby(&a,r,host)}else{active(&a,r,host)};if !a.error.is_empty(){h+=&format!("<p role='alert' class='error'>{}</p>",esc(&a.error))}}h+="<footer>Party Play <span>·</span> เล่นด้วยกัน สนุกกว่า</footer>";if !a.detail.is_empty(){let g=game(&a.detail);h+=&format!("<div class='overlay'><section class='modal'><div class='sectionHead'><div class='modeLogo {}' style='font-size:32px'>{}</div>{}</div><h2>{}</h2><p class='muted'>{}–20 คน</p><p>{}</p>{}</section></div>",g.color,g.icon,btn("×","close","iconBtn",false),g.name,g.min,g.rules,btn("เข้าใจแล้ว","close","primary wide",false))}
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
 let outcome:Result<(u16,Value),JsValue>=async{let url=API;let init=RequestInit::new();init.set_method("POST");init.set_body(&JsValue::from_str(&body.to_string()));let req=Request::new_with_str_and_init(url,&init)?;req.headers().set("Content-Type","application/json")?;let response:Response=JsFuture::from(window().unwrap().fetch_with_request(&req)).await?.dyn_into()?;let status=response.status();let text=JsFuture::from(response.text()?).await?.as_string().unwrap_or_default();let data=serde_json::from_str(&text).map_err(|e|JsValue::from_str(&e.to_string()))?;Ok((status,data))}.await;
 let redraw=APP.with(|ar|{let mut a=ar.borrow_mut();a.pending=false;a.busy=false;let mut redraw=!quiet;match outcome{
 Ok((status,data)) if status>=200&&status<300=>{if data["left"]==true{a.room=Value::Null;a.token.clear();a.code.clear();a.join=false;remove("wongkham-session");redraw=true}else if data["room"].is_object(){let mut r=data["room"].clone();a.offset=num(&r,"now") as f64-js_sys::Date::now();r.as_object_mut().unwrap().remove("now");if let Some(t)=data["token"].as_str(){a.token=t.into()}a.code=val(&r,"code").into();store("wongkham-session",&json!({"code":a.code,"token":a.token}).to_string());let changed=a.room!=r||!a.online;redraw|=changed;a.room=r;a.online=true;if act=="word"{a.word.clear()}}}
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
 "word"=>{let word=APP.with(|a|a.borrow().word.clone());if !word.trim().is_empty(){call("word",json!({"word":word}),false)}}
 "leave"=>{if window().unwrap().confirm_with_message("ออกจากห้องนี้หรือไม่?").unwrap_or(false){call("leave",json!({}),false)}}
 "hit"=>{if window().unwrap().confirm_with_message("เพื่อนพูดคำต้องห้ามแล้วใช่ไหม?").unwrap_or(false){call("hit",json!({"target":target}),false)}}
 "kick"|"vote"=>call(act,json!({"target":target}),false),
 "start"|"next"|"end"|"lobby"|"reject"=>call(act,json!({}),false),
 _=>{}
 }
}
#[wasm_bindgen(start)]
pub fn start()->Result<(),JsValue>{
 let d=doc();let root=d.get_element_by_id("app").unwrap();APP.with(|ar|{let mut a=ar.borrow_mut();a.name=get("wongkham-name");let q=web_sys::UrlSearchParams::new_with_str(&window().unwrap().location().search().unwrap_or_default()).ok().and_then(|x|x.get("room"));if let Some(c)=&q{a.code=c.to_uppercase().chars().take(6).collect();a.join=true}if let Ok(v)=serde_json::from_str::<Value>(&get("wongkham-session")){if q.is_none()||q.as_deref()==Some(val(&v,"code")){a.code=val(&v,"code").into();a.token=val(&v,"token").into();}}});render();
 let click=Closure::<dyn FnMut(Event)>::new(move|e:Event|{if let Some(el)=e.target().and_then(|t|t.dyn_into::<Element>().ok()).and_then(|x|x.closest("[data-act]").ok().flatten()){let act=el.get_attribute("data-act").unwrap_or_default();let target=el.get_attribute("data-target").unwrap_or_default();action(&act,&target)}});root.add_event_listener_with_callback("click",click.as_ref().unchecked_ref())?;click.forget();
 let input=Closure::<dyn FnMut(Event)>::new(move|e:Event|{if let Some(el)=e.target().and_then(|t|t.dyn_into::<HtmlInputElement>().ok()){APP.with(|a|{let mut a=a.borrow_mut();match el.id().as_str(){"name"=>a.name=el.value(),"code"=>{let c:String=el.value().to_uppercase().chars().filter(|x|x.is_ascii_alphanumeric()).take(6).collect();el.set_value(&c);a.code=c},"word"=>a.word=el.value(),_=>{}}})}});root.add_event_listener_with_callback("input",input.as_ref().unchecked_ref())?;input.forget();
 let key=Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move|e:web_sys::KeyboardEvent|{if e.key()=="Enter"{if let Some(el)=e.target().and_then(|t|t.dyn_into::<HtmlInputElement>().ok()){if el.id()=="word"{e.prevent_default();action("word","")}else if el.id()=="name"||el.id()=="code"{e.prevent_default();let join=APP.with(|a|a.borrow().join);action(if join{"join"}else{"create"},"");}}}});root.add_event_listener_with_callback("keydown",key.as_ref().unchecked_ref())?;key.forget();
 let change=Closure::<dyn FnMut(Event)>::new(move|e:Event|{if let Some(el)=e.target().and_then(|t|t.dyn_into::<HtmlSelectElement>().ok()){let n=el.value().parse::<u32>().unwrap_or(60);match el.id().as_str(){"seconds"=>call("settings",json!({"seconds":n}),false),"rounds"=>call("settings",json!({"max":n}),false),_=>{}}}});root.add_event_listener_with_callback("change",change.as_ref().unchecked_ref())?;change.forget();
 let poll=Closure::<dyn FnMut()>::new(move||{let active=APP.with(|a|!a.borrow().token.is_empty());if active{call("state",json!({}),true)}});window().unwrap().set_interval_with_callback_and_timeout_and_arguments_0(poll.as_ref().unchecked_ref(),1200)?;poll.forget();
 let tick=Closure::<dyn FnMut()>::new(move||{if let Some(el)=doc().get_element_by_id("timer"){let secs=APP.with(|a|remaining(&a.borrow()));el.set_text_content(Some(&format!("◷ {}:{:02}",secs/60,secs%60)));el.set_class_name(if secs<=10{"timer urgent"}else{"timer"});}});window().unwrap().set_interval_with_callback_and_timeout_and_arguments_0(tick.as_ref().unchecked_ref(),250)?;tick.forget();
 if APP.with(|a|!a.borrow().token.is_empty()){call("state",json!({}),true)}Ok(())
}
