/* Android SAF bridge. Самоотключается вне Android.
   Работает с Rust-командами saf_* из app/src/mobile_saf.rs.
   SAF не даёт атомарного no-clobber publish: фактическое имя возвращает
   create_document/finish_write. При обрыве частичный документ остаётся. */
(function () {
"use strict";
var T = window.__TAURI__;
if (!T || !T.core || typeof T.core.invoke !== "function") return;
if (!/Android/i.test(navigator.userAgent)) return;
var invoke = T.core.invoke;
var CHUNK = 256 * 1024;
var MAX_IMAGE = 64 * 1024 * 1024;
var MAX_TOTAL_IMAGES = 256 * 1024 * 1024;
var MAX_FULL_BUFFER = 256 * 1024 * 1024;
var MAX_IMPORTED_FILES = 20000;

function toBase64(bytes) {
  var pieces = [];
  for (var i = 0; i < bytes.length; i += 8192) {
    pieces.push(String.fromCharCode.apply(null, bytes.subarray(i, Math.min(i + 8192, bytes.length))));
  }
  return btoa(pieces.join(""));
}
function fromBase64(value) {
  var binary = atob(value), out = new Uint8Array(binary.length);
  for (var i = 0; i < binary.length; i++) out[i] = binary.charCodeAt(i);
  return out;
}
function ext(name) { var m = /\.([a-z0-9]+)$/i.exec(name || ""); return m ? m[1].toLowerCase() : ""; }
var IMAGE_EXT = ["png", "jpg", "jpeg", "webp", "gif", "bmp"];

function SafFile(entry) {
  this.name = String(entry.name || "file");
  this.size = Number(entry.size == null ? -1 : entry.size);
  if (!Number.isSafeInteger(this.size) || this.size < -1) {
    throw new Error("SAF size вне безопасного диапазона JavaScript");
  }
  this.lastModified = Number(entry.lastModified || 0) * 1000;
  this.ffUri = String(entry.uri);
  this.ffRel = String(entry.rel || entry.name || "file");
  this.type = "";
}

SafFile.prototype.stream = function () {
  var self = this, sessionId = null, offset = 0, closed = false;
  async function closeSession() {
    if (sessionId) {
      var id = sessionId; sessionId = null;
      try { await invoke("saf_end_read", { id: id }); } catch (_) {}
    }
  }
  return new ReadableStream({
    pull: async function (controller) {
      if (closed) return;
      try {
        if (!sessionId) {
          var opened = await invoke("saf_begin_read", { uri: self.ffUri });
          if (closed) {
            try { await invoke("saf_end_read", { id: opened.id }); } catch (_) {}
            return;
          }
          sessionId = opened.id;
          if (self.size >= 0 && Number(opened.size) >= 0 && self.size !== Number(opened.size)) {
            throw new Error("SAF document size changed after picker selection");
          }
          self.size = Number(opened.size);
        }
        var result = await invoke("saf_read_next", { id: sessionId, len: CHUNK });
        if (closed) { await closeSession(); return; }
        var bytes = result.data ? fromBase64(result.data) : new Uint8Array(0);
        offset += bytes.length;
        if (self.size >= 0 && offset > self.size) throw new Error("SAF документ вырос во время чтения");
        if (bytes.length) controller.enqueue(bytes);
        if (result.eof) {
          if (self.size >= 0 && offset !== self.size) {
            throw new Error("SAF документ усечён во время чтения");
          }
          if (self.size < 0) {
            self.size = offset;
            if (window.S && Array.isArray(S.files)) {
              var row = S.files.find(function (entry) { return entry.f === self; });
              if (row) { row.size = offset; if (typeof render === "function") render(); }
            }
          }
          closed = true;
          await closeSession();
          controller.close();
        } else if (!bytes.length) {
          throw new Error("SAF вернул пустой не-EOF чанк");
        }
      } catch (error) {
        if (closed) { await closeSession(); return; }
        closed = true;
        await closeSession();
        controller.error(error);
      }
    },
    cancel: async function () { closed = true; await closeSession(); }
  });
};

SafFile.prototype.arrayBuffer = async function () {
  if (this.size > MAX_FULL_BUFFER) throw new Error("arrayBuffer ограничен 256 МиБ");
  var reader = this.stream().getReader(), parts = [], total = 0;
  try {
    for (;;) {
      var r = await reader.read();
      if (r.done) break;
      total += r.value.byteLength;
      if (total > MAX_FULL_BUFFER) throw new Error("arrayBuffer превысил 256 МиБ");
      parts.push(r.value);
    }
  } catch (error) {
    try { await reader.cancel(error); } catch (_) {}
    throw error;
  } finally { reader.releaseLock(); }
  var out = new Uint8Array(total), at = 0;
  for (var part of parts) { out.set(part, at); at += part.byteLength; }
  return out.buffer;
};
SafFile.prototype.text = async function () {
  return new TextDecoder().decode(await this.arrayBuffer());
};

async function materializeImage(entry) {
  if (Number(entry.size) > MAX_IMAGE) throw new Error("изображение превышает лимит 64 МиБ");
  var file = new SafFile(entry), reader = file.stream().getReader(), parts = [], total = 0;
  try {
    for (;;) {
      var r = await reader.read();
      if (r.done) break;
      total += r.value.byteLength;
      if (total > MAX_IMAGE) throw new Error("изображение превысило лимит 64 МиБ");
      parts.push(r.value);
    }
  } catch (error) {
    try { await reader.cancel(error); } catch (_) {}
    throw error;
  } finally { reader.releaseLock(); }
  return new File([new Blob(parts)], file.name, { lastModified: file.lastModified });
}

async function materialize(entries) {
  if (entries.length > MAX_IMPORTED_FILES) throw new Error("слишком много файлов; лимит 20000 за импорт");
  var out = [], imageBytes = 0;
  for (var entry of entries) {
    var name = String(entry.name || "file");
    if (IMAGE_EXT.indexOf(ext(name)) >= 0) {
      var image = await materializeImage(entry);
      imageBytes += image.size;
      if (imageBytes > MAX_TOTAL_IMAGES) throw new Error("суммарная материализация изображений превышает 256 МиБ");
      image.ffUri = entry.uri;
      out.push({ file: image, rel: entry.rel });
    } else {
      out.push({ file: new SafFile(entry), rel: entry.rel });
    }
  }
  return out;
}

function addEntries(items) {
  if (!window.S || !Array.isArray(S.files) || typeof S.uid !== "number") {
    throw new Error("UI-контракт списка файлов недоступен");
  }
  var count = 0;
  for (var item of items) {
    var rel = String(item.rel || item.file.name), slash = rel.lastIndexOf("/");
    S.files.push({
      id: S.uid++, f: item.file, name: item.file.name, size: item.file.size,
      mt: item.file.lastModified || Date.now(), dir: slash >= 0 ? rel.slice(0, slash) : "",
      hash: null, hs: "none", u: null
    });
    count++;
  }
  if (count) {
    if (typeof renumber === "function") renumber();
    if (typeof render === "function") render();
    if (typeof toast === "function") toast("Добавлено файлов: " + count, "ok");
  }
  return count;
}

window.ffSaf = {
  pickFiles: async function (multiple) {
    return addEntries(await materialize(await invoke("saf_pick_files", { multiple: !!multiple })));
  },
  pickTree: async function () {
    return addEntries(await materialize(await invoke("saf_pick_tree")));
  },
  ping: function () { return invoke("saf_ping"); },
  save: async function (blob, name) {
    var created = await invoke("saf_create_document", {
      name: String(name || "file"),
      mime: blob.type || "application/octet-stream"
    });
    var sequence = 0;
    try {
      var reader = blob.stream().getReader();
      try {
        for (;;) {
          var r = await reader.read();
          if (r.done) break;
          for (var off = 0; off < r.value.length; off += CHUNK) {
            var chunk = r.value.subarray(off, Math.min(off + CHUNK, r.value.length));
            await invoke("saf_write_chunk", {
              id: created.id, seq: sequence++, dataB64: toBase64(chunk)
            });
          }
        }
      } finally { reader.releaseLock(); }
      var finished = await invoke("saf_finish_write", { id: created.id });
      return {
        uri: finished.uri,
        // SAF мог переименовать файл при коллизии — берём фактическое имя
        name: String(finished.name || created.name),
        size: Number(finished.size),
        sha256: String(finished.sha256)
      };
    } catch (error) {
      var deleted = false;
      try { deleted = await invoke("saf_abort_write", { id: created.id }); }
      catch (abortError) {
        throw new Error(String(error) + "; abort не удался: " + String(abortError) +
          "; частичный SAF-документ " + created.name + " мог остаться");
      }
      if (!deleted) {
        throw new Error(String(error) + "; провайдер не подтвердил удаление частичного документа " + created.name);
      }
      throw error;
    }
  }
};

// Путь выбранного исходника не является путём созданного .ffenv.
var originalDestroy = window.destroyEnvelope;
if (typeof originalDestroy === "function") {
  window.destroyEnvelope = function (session, reason) { return originalDestroy(session, reason); };
}

window.dl = function (blob, name) {
  window.ffSaf.save(blob, name).then(function (result) {
    if (typeof toast === "function") {
      toast("Сохранено через SAF: " + result.name +
        " (" + result.size + " байт, SHA-256 " + result.sha256.slice(0, 12) + "…)", "ok");
    }
  }).catch(function (error) {
    if (typeof toast === "function") {
      toast("SAF-сохранение не подтверждено: " + error + ". Проверь созданный документ перед повтором.", "wa");
    }
    // Без браузерного fallback: create/finish могли закоммитить несмотря на потерянный ответ.
  });
};

function boot() {
  if (!document.body || document.getElementById("ffAndroidBadge")) return;
  var badge = document.createElement("div");
  badge.id = "ffAndroidBadge";
  badge.textContent = "android · SAF";
  badge.style.cssText = "position:fixed;left:10px;bottom:8px;z-index:99;font:10px/1 monospace;color:#7ce7c8;background:rgba(6,12,22,.72);border:1px solid #2a4a6b;border-radius:6px;padding:4px 7px;pointer-events:none";
  document.body.appendChild(badge);
  var add = document.getElementById("bAdd"), folder = document.getElementById("bDir");
  if (add) add.onclick = function () {
    window.ffSaf.pickFiles(true).catch(function (e) { if (typeof toast === "function") toast(String(e), "wa"); });
  };
  if (folder) folder.onclick = function () {
    window.ffSaf.pickTree().catch(function (e) { if (typeof toast === "function") toast(String(e), "wa"); });
  };
}
if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", boot, { once: true });
else boot();
})();

/* ff mobile fit v3: structure-agnostic. Scales ONLY rows that are wider than
   the viewport. No class names, no reflow, no clipping. Reports real class
   names into a corner overlay so the permanent CSS fix can be written. */
(function () {
"use strict";
if (!/Android/i.test(navigator.userAgent)) return;

var SID = "ffMobileFit", DIAG = "ffFitDiag";

function inject() {
  if (document.getElementById(SID)) return;
  var s = document.createElement("style");
  s.id = SID;
  s.textContent =
    "html{overflow-x:hidden!important;overscroll-behavior-x:none!important;}" +
    "#" + DIAG + "{position:fixed;left:6px;bottom:28px;z-index:101;font:9px/1.35 monospace;" +
    "color:#9fe8cf;background:rgba(4,10,18,.9);border:1px solid #2a4a6b;border-radius:5px;" +
    "padding:3px 6px;max-width:94vw;pointer-events:none;white-space:pre-wrap;}";
  (document.head || document.documentElement).appendChild(s);
}

function vw() { return document.documentElement.clientWidth || window.innerWidth; }
function name(el) {
  var c = (typeof el.className === "string" && el.className.trim())
    ? "." + el.className.trim().split(/\s+/)[0] : "";
  return el.tagName.toLowerCase() + (el.id ? "#" + el.id : "") + c;
}

function rows() {
  var out = [], i, el, cs;
  for (i = 0; i < document.body.children.length; i++) out.push(document.body.children[i]);
  var all = document.body.querySelectorAll("*");
  for (i = 0; i < all.length; i++) {
    el = all[i]; cs = getComputedStyle(el);
    if (cs.position === "fixed" || cs.position === "sticky") {
      if (el.id === DIAG || el.id === "ffAndroidBadge") continue;
      out.push(el);
    }
  }
  return out;
}

function apply() {
  if (!document.body) return;
  inject();
  var w = vw(), log = [], list = rows();
  for (var i = 0; i < list.length; i++) {
    var el = list[i];
    if (el.dataset.ffZoomed) { el.style.zoom = ""; delete el.dataset.ffZoomed; }
    var r = el.getBoundingClientRect();
    if (r.width < w * 0.5) continue;            // small chips/buttons: never touch
    var sw = Math.max(el.scrollWidth, Math.round(r.width));
    if (sw <= w + 1) continue;                   // already fits
    var z = w / sw; if (z < 0.7) z = 0.7;
    el.style.zoom = String(z);
    el.dataset.ffZoomed = "1";
    log.push(name(el) + " " + sw + "\u2192" + Math.round(w) + " z" + z.toFixed(2));
  }
  var d = document.getElementById(DIAG);
  if (!d) { d = document.createElement("div"); d.id = DIAG; document.body.appendChild(d); }
  var de = document.documentElement;
  var total = Math.max(de.scrollWidth, document.body.scrollWidth);
  d.textContent = "vw " + w + " doc " + total + (total <= w + 1 ? " OK" : " OVER") +
    (log.length ? "\n" + log.slice(0, 4).join("\n") : "\nno wide rows");
}

var timer = null;
function schedule() { if (timer) clearTimeout(timer); timer = setTimeout(function () { timer = null; apply(); }, 90); }

function start() {
  apply();
  new MutationObserver(function (m) {
    for (var i = 0; i < m.length; i++) {
      if (m[i].target && m[i].target.id === DIAG) continue;
      schedule(); return;
    }
  }).observe(document.body, { childList: true, subtree: true });
  window.addEventListener("resize", schedule, { passive: true });
  window.addEventListener("orientationchange", schedule, { passive: true });
  setTimeout(apply, 600); setTimeout(apply, 1600);
}

window.ffFit = apply;
if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", start, { once: true });
else start();
})();