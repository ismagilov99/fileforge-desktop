/* Mock-контракт мостов. Это НЕ Tauri IPC и не реальный WebView. */
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import vm from 'node:vm';

const encoder = new TextEncoder();
const decoder = new TextDecoder();
const payload = encoder.encode('FileForge streaming contract test: 0123456789');

function makeDocument() {
const elements = { bAdd: { onclick: null }, bDir: { onclick: null } };
const body = { children: [], appendChild(node) { this.children.push(node); } };
return {
readyState: 'complete', body,
getElementById(id) { return elements[id] ?? null; },
createElement(tag) { return { tagName: tag, style: { cssText: '' }, children: [], appendChild(n) { this.children.push(n); } }; },
addEventListener() {},
};
}

function makeContext(window, userAgent) {
return {
window, document: window.__document, navigator: { userAgent }, S: window.S,
ReadableStream, Uint8Array, TextDecoder, TextEncoder, Blob, File,
btoa: (s) => Buffer.from(s, 'binary').toString('base64'),
atob: (s) => Buffer.from(s, 'base64').toString('binary'),
Date, Map, Array, String, Number, Math, Error, Promise, Object, JSON,
renumber() {}, render() {}, toast() {}, console,
};
}

async function collect(readable) {
assert.ok(readable instanceof ReadableStream, 'stream() must return a web ReadableStream');
const reader = readable.getReader();
const chunks = [];
try {
for (;;) { const item = await reader.read(); if (item.done) break; chunks.push(item.value); }
} finally { reader.releaseLock(); }
const size = chunks.reduce((n, c) => n + c.byteLength, 0);
const out = new Uint8Array(size);
let offset = 0;
for (const chunk of chunks) { out.set(chunk, offset); offset += chunk.byteLength; }
return out;
}

async function testDesktop() {
const readSessions = new Map();
let saveChunks = [], saveSeq = 0, saveBegun = false, saveFinished = false, saveAborted = false;
let saveCalls = 0, failFinish = false;
let delayNextRead = false, releaseDelayedRead = null, pickCount = 0;
let reconcileConfirm = null;

const document = makeDocument();
const S = { files: [], uid: 1 };
const window = { S, __document: document };
window.__TAURI__ = { core: { invoke: async (command, args = {}) => {
switch (command) {
case 'native_pick_files': {
const index = pickCount++;
return [{ path: `/picked/sample-${index}.txt`, name: `sample-${index}.txt`,
rel: `docs/sample-${index}.txt`, size: payload.length, last_modified: 1 }];
}
case 'native_begin_read': {
const id = `read-${readSessions.size + 1}`;
readSessions.set(id, { offset: 0 });
return { id, size: payload.length };
}
case 'native_read_next': {
const session = readSessions.get(args.id);
assert.ok(session, 'read session must exist');
const reply = () => {
const part = payload.subarray(session.offset, Math.min(session.offset + args.len, payload.length));
session.offset += part.length;
return { data: Buffer.from(part).toString('base64'), eof: session.offset >= payload.length,
size: payload.length, offset: session.offset };
};
if (delayNextRead) { delayNextRead = false; return new Promise((r) => { releaseDelayedRead = () => r(reply()); }); }
return reply();
}
case 'native_end_read': readSessions.delete(args.id); return true;
case 'save_begin':
saveCalls++; saveBegun = true; saveFinished = false; saveAborted = false; saveChunks = []; saveSeq = 0;
return { id: 'save-1', target: '/tmp/out.bin' };
case 'save_chunk': {
assert.equal(args.seq, saveSeq, 'chunks must be sent strictly in order');
saveSeq += 1;
saveChunks.push(Buffer.from(args.dataB64, 'base64'));
return saveChunks.reduce((n, b) => n + b.length, 0);
}
case 'save_finish':
if (failFinish) throw new Error('ambiguous commit');
saveFinished = true;
return { path: '/tmp/out.bin', size: saveChunks.reduce((n, b) => n + b.length, 0), sha256: '0'.repeat(64) };
case 'save_abort': saveAborted = true; return true;
case 'recovery_reconcile': reconcileConfirm = args.confirm; return { confirmed: args.confirm === true, items: [] };
case 'recovery_plan': return [];
case 'journal_list': return [];
case 'native_selftest': return 'ok';
default: throw new Error('unexpected command: ' + command);
}
} } };

const source = await readFile(new URL('../ui/ff_bridge.js', import.meta.url), 'utf8');
vm.runInNewContext(source, makeContext(window, 'Windows WebView'), { filename: 'ff_bridge.js' });

assert.equal(typeof window.ffNative, 'object');
assert.equal(window.ffNative.shred, undefined, 'destructive shred must not be exposed');

await window.ffNative.pickFiles(true);
assert.equal(S.files.length, 1);
assert.equal(S.files[0].dir, 'docs');
assert.equal(decoder.decode(await collect(S.files[0].f.stream())), decoder.decode(payload));
assert.equal(readSessions.size, 0, 'read session must close at EOF');
assert.equal(decoder.decode(await S.files[0].f.arrayBuffer()), decoder.decode(payload));
assert.equal(readSessions.size, 0);

const saved = await window.ffNative.save(new Blob([payload]), 'out.bin');
assert.ok(saveBegun && saveFinished, 'streaming save must begin and finish');
assert.equal(Buffer.concat(saveChunks).toString(), decoder.decode(payload));
assert.equal(saved.size, payload.length);
assert.equal(saved.sha256.length, 64);

// Пустой Blob: ноль чанков, но finish обязателен.
await window.ffNative.save(new Blob([]), 'empty.bin');
assert.equal(saveChunks.length, 0);
assert.ok(saveFinished);

// Отказ finish -> abort, и никакого браузерного дубля.
failFinish = true;
const before = saveCalls;
window.dl(new Blob([payload]), 'dup.bin');
await new Promise((r) => setTimeout(r, 20));
assert.equal(saveCalls, before + 1, 'save attempted exactly once');
assert.ok(saveAborted, 'failed finish must trigger abort');
failFinish = false;

// Reconcile по умолчанию dry-run.
const scan = await window.ffNative.reconcile();
assert.equal(reconcileConfirm, false, 'reconcile must default to dry-run');
assert.equal(scan.confirmed, false);
await window.ffNative.reconcile(true);
assert.equal(reconcileConfirm, true);

// Отмена во время незавершённого IPC.
await window.ffNative.pickFiles(true);
delayNextRead = true;
const reader = S.files[1].f.stream().getReader();
const pending = reader.read();
await new Promise((r) => setImmediate(r));
const cancelling = reader.cancel();
assert.equal(typeof releaseDelayedRead, 'function');
releaseDelayedRead();
await Promise.all([pending, cancelling]);
assert.equal(readSessions.size, 0, 'cancelled read session must close');
}

async function testAndroidInactiveOnDesktop() {
const document = makeDocument();
const S = { files: [], uid: 1 };
const window = { S, __document: document };
window.__TAURI__ = { core: { invoke: async () => { throw new Error('must not be called'); } } };
const source = await readFile(new URL('../ui/ff_android.js', import.meta.url), 'utf8');
vm.runInNewContext(source, makeContext(window, 'Windows WebView'), { filename: 'ff_android.js' });
assert.equal(window.ffSaf, undefined, 'Android bridge must self-disable off Android');
}

await testDesktop();
await testAndroidInactiveOnDesktop();
console.log('bridge-contract: PASS (streaming save/order/empty/abort/no-fallback; read cancel; reconcile dry-run)');