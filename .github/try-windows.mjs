// Starts the built app, opens a video, encodes it and closes the app: node try-windows.mjs FOLDER
// The page has to listen on port 9333, release.yml sets it in the registry.
import { spawn, execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, basename } from 'node:path';

const folder = process.argv[2], port = 9333, wait = ms => new Promise(r => setTimeout(r, ms));
const work = mkdtempSync(join(tmpdir(), 'try-')), video = join(work, 'Žluťoučký kůň.mp4');
const check = (what, ok) => { console.log(ok ? 'OK  ' : 'FAIL', what); if (!ok) process.exitCode = 1; };
execFileSync('ffmpeg', ['-v', 'error', '-f', 'lavfi', '-i', 'testsrc2=s=640x360:d=5', '-f', 'lavfi', '-i', 'sine=d=5', '-c:v', 'libx264', '-pix_fmt', 'yuv420p', '-c:a', 'aac', video]);

const app = spawn(join(folder, 'HandBrake Modern.exe'));
let page;
for (let i = 0; i < 60 && !page; i++) {
  await wait(500);
  page = await fetch(`http://127.0.0.1:${port}/json`).then(r => r.json()).then(l => l.find(p => p.type === 'page' && p.url.includes('app.html')), () => null);
}
check('window opened', page);
if (!page) {
  const show = (...c) => { try { console.log(execFileSync(...c, { encoding: 'utf8' })); } catch (e) { console.log(e.message); } };
  console.log('exit code', app.exitCode, 'pages', await fetch(`http://127.0.0.1:${port}/json`).then(r => r.text(), e => String(e.cause ?? e)));
  show('powershell', ['-Command', `Get-CimInstance Win32_Process -Filter "Name like 'msedgewebview2%' or Name like 'HandBrake%'" | Select-Object -Expand CommandLine; Get-Process 'HandBrake*' | Format-List Id,MainWindowTitle,Responding`]);
  for (const f of [join(folder, 'Data'), join(process.env.LOCALAPPDATA, 'HandBrakeModern')]) show('powershell', ['-Command', `Get-ChildItem '${f}' -File -ErrorAction Ignore | ForEach-Object { $_.Name; Get-Content $_.FullName -Tail 20 -Encoding utf8 }`]);
  show('powershell', ['-Command', `Add-Type -AssemblyName System.Windows.Forms,System.Drawing; $s=[Windows.Forms.Screen]::PrimaryScreen.Bounds; $b=New-Object Drawing.Bitmap $s.Width,$s.Height; [Drawing.Graphics]::FromImage($b).CopyFromScreen(0,0,0,0,$b.Size); $b.Save("$pwd\\shot-screen.png")`]);
  app.kill(); process.exit(1);
}
const ws = new WebSocket(page.webSocketDebuggerUrl), waiting = {};
await new Promise(r => ws.onopen = r);
ws.onmessage = e => { const m = JSON.parse(e.data); waiting[m.id]?.(m); };
let n = 0;
const send = (method, params) => new Promise(r => { waiting[++n] = r; ws.send(JSON.stringify({ id: n, method, params })); });
const run = async code => {
  const { result: r } = await Promise.race([send('Runtime.evaluate', { expression: `(async()=>{${code}})()`, awaitPromise: true, returnByValue: true }), wait(90000).then(() => { throw Error('timeout: ' + code); })]);
  if (r.exceptionDetails) throw Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
  return r.result.value;
};
try {
  await wait(3000);
  const s = await run(`await openPaths([${JSON.stringify(video)}]);return {n:SOURCES.length,w:SOURCES[0]?.w,pics:!!SOURCES[0]?.pics}`);
  console.log(s);
  check('video opened with previews', s.n === 1 && s.w === 640 && s.pics);
  const pic = `new Promise(r=>{const i=new Image;i.onload=()=>r(i.naturalWidth);i.onerror=()=>r(0);i.src=picture(src(),1)})`;
  check('preview picture loads', await run(`return await ${pic}`) > 0);
  for (const codec of ['x264', 'x265']) {
    const j = await run(`UI.note=false;S.v.codec='${codec}';S.v.speed=7;S.dir=${JSON.stringify(work + '\\')};render();const j=jobFromCurrent();S.q=[j];await startEncode();return {status:j.status,out:j.out}`);
    console.log(j);
    check(codec + ' encoded', j.status === 'done' && existsSync(j.out) && statSync(j.out).size > 1000);
  }
  const f = await run(`const u=src().pics;await api('forget',{url:u});return await ${pic.replace('picture(src(),1)', "picture(src(),1)+'?again'")}`);
  check('forgotten pictures are gone', f === 0);
  const shot = await send('Page.captureScreenshot', { format: 'png' });
  writeFileSync(`shot-${basename(join(folder, '..'))}.png`, Buffer.from(shot.result.data, 'base64'));
  await run(`S.q=[];renderQueue()`);
} catch (e) { check(e.stack, false); }
const files = readdirSync(work);
console.log(files);
check('nothing unfinished left', !files.some(x => x.includes('.cast')));
const closed = new Promise(r => app.on('exit', () => r(true)));
execFileSync('taskkill', ['/PID', String(app.pid)]); // asks the window to close
check('closed by itself', await Promise.race([closed, wait(10000)]));
check('temporary folder removed', !existsSync(join(tmpdir(), 'HandBrakeModern', String(app.pid))));
app.kill();
process.exit();
