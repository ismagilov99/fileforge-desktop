/* Desktop bridge. Только команды, реально зарегистрированные в invoke_handler. */
(function () {
"use strict";
var T = window.__TAURI__;
if (/Android/i.test(navigator.userAgent)) return;
if (!T || !T.core || typeof T.core.invoke !== "function") return;
var invoke = T.core.invoke;
var CHUNK = 256 * 1024;
var MAX_MATERIALIZED_IMAGE = 64 * 1024 * 1024;
var MAX_TOTAL_IMAGES = 256 * 1024 * 1024;
var MAX_FULL_BUFFER = 256 * 1024 * 1024;
var MAX_IMPORTED_FILES = 20000;
var saveInProgress = false;

function toBase64(bytes) {
var parts = [];
for (var i = 0; i < bytes.length; i += 8192) {
parts.push(String.fromCharCode.apply(null, bytes.subarray(i, Math.min(i + 8192, bytes.length))));
}
return btoa(parts.join(""));
}
function fromBase64(value) {
var binary = atob(value), out = new Uint8Array(binary.length);
for (var i = 0; i < binary.length; i++) out[i] = binary.charCodeAt(i);
return out;
}
function extension(name) {
var m = /\.([a-z0-9]+)$/i.exec(name || "");
return m ? m[1].toLowerCase() : "";
}
var IMAGE_EXT = ["png", "jpg", "jpeg", "webp", "gif", "bmp"];

function NativeFile(meta) {
this.name = String(meta.name || "file");
this.size = Number(meta.size);
if (!Number.isSafeInteger(this.size) || this.size < 0) {
throw new Error("размер файла выходит за безопасный диапазон JavaScript");
}
this.lastModified = Number(meta.last_modified || 0) * 1000;
this.ffPath = String(meta.path);
this.ffRel = String(meta.rel || meta.name || "file");
this.type = "";
}

NativeFile.prototype.stream = function () {
var self = this, offset = 0, closed = false, sessionId = null, closing = null;
if (typeof ReadableStream !== "function") throw new Error("ReadableStream недоступен в этом WebView");
async function closeSession() {
if (sessionId && !closing) {
var id = sessionId; sessionId = null;
closing = invoke("native_end_read", { id: id }).catch(function () {});
}
if (closing) await closing;
}
return new ReadableStream({
pull: async function (controller) {
if (closed) return;
try {
if (!sessionId) {
var opened = await invoke("native_begin_read", { path: self.ffPath });
if (closed) { await invoke("native_end_read", { id: opened.id }).catch(function () {}); return; }
sessionId = opened.id;
if (Number(opened.size) !== self.size) throw new Error("файл изменился до начала потокового чтения");
}
var result = await invoke("native_read_next", { id: sessionId, len: CHUNK });
if (closed) { await closeSession(); return; }
var bytes = result.data ? fromBase64(result.data) : new Uint8Array(0);
if (Number(result.size) !== self.size || Number(result.offset) !== offset + bytes.length) {
throw new Error("нарушен контракт последовательного чтения файла");
}
if (!bytes.length && !result.eof) throw new Error("неожиданный пустой чанк " + self.name);
offset += bytes.length;
if (bytes.length) controller.enqueue(bytes);
if (result.eof) {
if (offset !== self.size) throw new Error("файл усечён во время чтения");
closed = true; await closeSession(); controller.close();
}
} catch (error) {
if (closed) { await closeSession(); return; }
closed = true; await closeSession(); controller.error(error);
}
},
cancel: async function () { closed = true; await closeSession(); }
});
};

NativeFile.prototype.arrayBuffer = async function () {
if (this.size > MAX_FULL_BUFFER) throw new Error("arrayBuffer ограничен 256 МиБ; используйте потоковый движок");
var reader = this.stream().getReader(), parts = [], total = 0;
try {
for (;;) { var r = await reader.read(); if (r.done) break; total += r.value.byteLength; parts.push(r.value); }
} catch (error) {
try { await reader.cancel(error); } catch (_) {}
throw error;
} finally { reader.releaseLock(); }
var out = new Uint8Array(total), at = 0;
for (var part of parts) { out.set(part, at); at += part.byteLength; }
return out.buffer;
};
NativeFile.prototype.text = async function () { return new TextDecoder().decode(await this.arrayBuffer()); };

async function readImage(path, size) {
if (size > MAX_MATERIALIZED_IMAGE) throw new Error("изображение превышает лимит материализации 64 МиБ");
var file = new NativeFile({ path: path, name: "image", size: size, last_modified: 0 });
var reader = file.stream().getReader(), parts = [], total = 0;
try {
for (;;) {
var item = await reader.read();
if (item.done) break;
total += item.value.byteLength;
if (total > MAX_MATERIALIZED_IMAGE) throw new Error("изображение превысило лимит материализации 64 МиБ");
parts.push(item.value);
}
} catch (error) {
try { await reader.cancel(error); } catch (_) {}
throw error;
} finally { reader.releaseLock(); }
if (total !== size) throw new Error("неполное чтение изображения");
return new Blob(parts);
}

async function materialize(entries) {
if (entries.length > MAX_IMPORTED_FILES) throw new Error("выбрано более 20000 файлов; разделите импорт");
var items = [], imageBytes = 0;
for (var entry of entries) {
var name = String(entry.name || "file");
if (IMAGE_EXT.indexOf(extension(name)) >= 0) {
imageBytes += Number(entry.size);
if (imageBytes > MAX_TOTAL_IMAGES) throw new Error("суммарный объём изображений превышает 256 МиБ");
var blob = await readImage(entry.path, Number(entry.size));
var file = new File([blob], name, { lastModified: Number(entry.last_modified || 0) * 1000 });
file.ffPath = entry.path;
items.push({ file: file, rel: entry.rel });
} else {
items.push({ file: new NativeFile(entry), rel: entry.rel });
}
}
return items;
}

function addEntries(items) {
if (!window.S || !Array.isArray(S.files) || typeof S.uid !== "number") {
throw new Error("UI-контракт S.files/S.uid отсутствует; picker не подключён");
}
var added = 0;
for (var item of items) {
var rel = String(item.rel || item.file.name), slash = rel.lastIndexOf("/");
S.files.push({ id: S.uid++, f: item.file, name: item.file.name, size: item.file.size,
mt: item.file.lastModified || Date.now(), dir: slash >= 0 ? rel.slice(0, slash) : "",
hash: null, hs: "none", u: null });
added++;
}
if (added) {
if (typeof renumber === "function") renumber();
if (typeof render === "function") render();
if (typeof toast === "function") toast("Добавлено файлов: " + added, "ok");
}
return added;
}

window.ffNative = {
pickFiles: async function (multiple) {
return addEntries(await materialize(await invoke("native_pick_files", { multiple: !!multiple })));
},
pickFolder: async function () {
return addEntries(await materialize(await invoke("native_pick_folder")));
},
save: async function (blob, name, onProgress) {
if (saveInProgress) throw new Error("Другое нативное сохранение уже выполняется");
if (!blob || typeof blob.stream !== "function") throw new TypeError("save ожидает Blob/File");
saveInProgress = true;
try {
var begun = await invoke("save_begin", { name: String(name || "file") });
var id = begun.id, seq = 0, sent = 0;
try {
var reader = blob.stream().getReader();
try {
for (;;) {
var r = await reader.read();
if (r.done) break;
var u = r.value;
for (var off = 0; off < u.length; off += CHUNK) {
var part = u.subarray(off, Math.min(off + CHUNK, u.length));
sent = await invoke("save_chunk", { id: id, seq: seq, dataB64: toBase64(part) });
seq += 1;
if (onProgress) onProgress(sent, blob.size);
}
}
} finally { reader.releaseLock(); }
var finished = await invoke("save_finish", { id: id });
return { path: finished.path, size: Number(finished.size), sha256: String(finished.sha256) };
} catch (error) {
try { await invoke("save_abort", { id: id }); } catch (_) {}
throw error;
}
} finally { saveInProgress = false; }
},
hash: function (path) { return invoke("native_hash", { path: String(path) }); },
journal: function () { return invoke("journal_list"); },
recovery: function () { return invoke("recovery_plan"); },
reconcile: function (confirm) { return invoke("recovery_reconcile", { confirm: confirm === true }); },
selftest: function () { return invoke("native_selftest"); }
};

// Путь выбранного исходника НЕ является путём созданного .ffenv.
var originalDestroy = window.destroyEnvelope;
if (typeof originalDestroy === "function") {
window.destroyEnvelope = function (session, reason) { return originalDestroy(session, reason); };
}

window.dl = function (blob, name) {
window.ffNative.save(blob, name).then(function (result) {
if (typeof toast === "function") {
toast("Сохранено: " + result.path + " · SHA-256 " + result.sha256.slice(0, 12) + "…", "ok");
}
}).catch(function (error) {
if (typeof toast === "function") {
toast("Нативное сохранение не подтверждено: " + error + ". Проверь журнал перед повтором.", "wa");
}
// Без браузерного fallback: после неоднозначного commit он создаёт дубликат.
});
};

function addSettingsBlock() {
var box = document.getElementById("shB");
if (!box || box.querySelector("#ffNativeBlock")) return;
var panel = document.createElement("div");
panel.id = "ffNativeBlock";
panel.style.cssText = "margin-top:14px;border-top:1px solid var(--ln);padding-top:12px";
panel.innerHTML = '<div class="fl"><label>Нативный слой (desktop)</label></div>' +
'<div class="g2"><button class="btn sm rip" id="ffSelf">Самотест ядра</button>' +
'<button class="btn sm rip" id="ffRec">Незавершённые</button></div>' +
'<div class="g2" style="margin-top:8px"><button class="btn sm rip" id="ffScan">Проверить сирот</button>' +
'<button class="btn sm dg rip" id="ffFix">Закрыть безопасные</button></div>' +
'<pre id="ffOut" style="margin-top:10px;font:11px/1.5 var(--m);white-space:pre-wrap;background:var(--s2);border:1px solid var(--ln);border-radius:8px;padding:10px">—</pre>';
box.appendChild(panel);
var out = document.getElementById("ffOut");
document.getElementById("ffSelf").onclick = function () {
window.ffNative.selftest().then(function (v) { out.textContent = v; })
.catch(function (e) { out.textContent = "ОШИБКА: " + e; });
};
document.getElementById("ffRec").onclick = function () {
window.ffNative.recovery().then(function (v) {
out.textContent = v.length ? JSON.stringify(v, null, 2) : "Незавершённых операций нет.";
}).catch(function (e) { out.textContent = "ОШИБКА: " + e; });
};
document.getElementById("ffScan").onclick = function () {
window.ffNative.reconcile(false).then(function (v) { out.textContent = JSON.stringify(v, null, 2); })
.catch(function (e) { out.textContent = "ОШИБКА: " + e; });
};
document.getElementById("ffFix").onclick = function () {
if (typeof confirm === "function" && !confirm("Удалить только доказуемо-сиротские staging-файлы? Цель операции не должна существовать.")) return;
window.ffNative.reconcile(true).then(function (v) {
out.textContent = JSON.stringify(v, null, 2);
if (typeof toast === "function") toast("Reconciliation выполнен", "ok");
}).catch(function (e) { out.textContent = "ОШИБКА: " + e; });
};
}

var oldSettings = window.openSettings;
if (typeof oldSettings === "function") {
window.openSettings = function () { oldSettings(); addSettingsBlock(); };
}

function boot() {
if (!document.body || document.getElementById("ffDesktopBadge")) return;
var badge = document.createElement("div");
badge.id = "ffDesktopBadge";
badge.textContent = "desktop · streaming save";
badge.style.cssText = "position:fixed;left:10px;bottom:8px;z-index:99;font:10px/1 monospace;color:#7ce7c8;background:rgba(6,12,22,.72);border:1px solid #2a4a6b;border-radius:6px;padding:4px 7px;pointer-events:none";
document.body.appendChild(badge);
var add = document.getElementById("bAdd"), folder = document.getElementById("bDir");
if (add) add.onclick = function () {
window.ffNative.pickFiles(true).catch(function (e) { if (typeof toast === "function") toast(String(e), "wa"); });
};
if (folder) folder.onclick = function () {
window.ffNative.pickFolder().catch(function (e) { if (typeof toast === "function") toast(String(e), "wa"); });
};
window.ffNative.recovery().then(function (v) {
if (v.length && typeof toast === "function") toast("Найдено незавершённых операций: " + v.length, "wa");
}).catch(function () {});
}
if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", boot, { once: true });
else boot();
})();