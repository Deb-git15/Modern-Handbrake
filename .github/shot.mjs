// Takes a picture of a page in Chrome after a while: node shot.mjs URL FILE
import { spawn } from 'node:child_process';
import { mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const [url, file] = process.argv.slice(2), wait = ms => new Promise(r => setTimeout(r, ms));
const chrome = spawn('google-chrome', ['--headless=new', '--no-sandbox', '--window-size=1400,900', '--remote-debugging-port=9444', `--user-data-dir=${mkdtempSync(join(tmpdir(), 'chrome-'))}`, url], { stdio: 'ignore' });
let page;
for (let i = 0; i < 40 && !page; i++) {
  await wait(500);
  page = await fetch('http://127.0.0.1:9444/json').then(r => r.json()).then(l => l.find(p => p.type === 'page'), () => null);
}
await wait(8000); // the page connects to the screen of the container
const ws = new WebSocket(page.webSocketDebuggerUrl);
await new Promise(r => ws.onopen = r);
const shot = new Promise(r => ws.onmessage = e => r(JSON.parse(e.data).result.data));
ws.send(JSON.stringify({ id: 1, method: 'Page.captureScreenshot', params: { format: 'png' } }));
writeFileSync(file, Buffer.from(await shot, 'base64'));
chrome.kill();
process.exit();
