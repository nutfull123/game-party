# Party Play · ปาร์ตี้เกม (Rust)

เกมปาร์ตี้ภาษาไทยสำหรับ 2–20 คน รองรับคำต้องห้าม คำต้องเชื่อม และจับสายลับ

สร้างห้องพร้อมรหัสตัวเลข 6 หลักและ QR Code ที่สร้างใน Rust สำหรับลิงก์เชิญเพื่อนเข้าห้อง

- `frontend/src/lib.rs` — Rust browser UI, WebAssembly, การเชื่อมต่อห้อง
- `backend/src/lib.rs` — Rust game engine: การสุ่มคำลับ กติกา คะแนน การโหวต สลับตา และการตรวจสิทธิ์
- `backend/worker/index.js` — ตัวเชื่อม Cloudflare D1 / HTTP ขนาดเล็กสำหรับ Rust WASM
- `docs/` — ผลคอมไพล์สำหรับ Vercel; JavaScript glue สร้างจาก wasm-bindgen ไม่ใช่ React/TypeScript

## กติกา
- คำต้องห้าม: พูดจริง 5 นาที x 3 เกม (ปรับได้) รายงานตัวเองตุยและเลือกคนคิล +2; รอดและทายคำถูก +1; คะแนนรวมสูงสุดชนะ
- คำต้องเชื่อม: พูดคำนามจริง ไม่พิมพ์คำ; 5 วินาทีต่อคน (ปรับได้), เรียงลำดับได้, กดผ่านเมื่อพูดแล้ว, ชาเลนจ์หยุดเวลาทันทีและให้คนที่รอดโหวต, คนรอดสุดท้ายชนะ
- จับสายลับ: คนปกติเห็นคำเหมือนกัน สายลับไม่เห็นคำ; พิมพ์คีย์เวิร์ดตามรอบที่กำหนด โหวตผู้ต้องสงสัย สายลับทายถูกชนะทันที

คำต้องเชื่อมใช้การฟังและการโหวตของผู้เล่น ไม่ใช้การจับคำพูดอัตโนมัติ; กรณีโหวตสายลับเสมอ สายลับชนะ

ผู้เล่นขอเปลี่ยนเกมระหว่างเล่นได้ เจ้าของห้องยืนยันเพื่อกลับหน้ารอ โดยคงรหัสและผู้เล่นเดิม คะแนนเริ่มใหม่

## Build
ติดตั้ง Rust และ wasm-bindgen-cli เวอร์ชันตรงกับ Cargo.lock, แล้วใช้:
```bash
rustup target add wasm32-unknown-unknown
cargo test -p party-play-core
cargo build --release --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir docs/pkg target/wasm32-unknown-unknown/release/party_play_ui.wasm
wasm-bindgen --target web --out-dir backend/worker target/wasm32-unknown-unknown/release/party_play_core.wasm
```
Vercel serve `docs/` และ Rust frontend เรียก API Worker ที่ใช้ D1 ฐานเดิมโดยตรงผ่าน CORS

ไม่มีระบบเสียงคุยกันในแอป ผู้เล่นคุยผ่านช่องทางอื่นได้
