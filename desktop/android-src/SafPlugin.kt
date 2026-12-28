package com.fileforge.desktop

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.DocumentsContract
import android.provider.OpenableColumns
import android.util.Base64
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.InputStream
import java.io.OutputStream
import java.security.MessageDigest
import java.util.concurrent.ConcurrentHashMap

@InvokeArg
class PickArgs {
    var multiple: Boolean = false
}

@InvokeArg
class BeginReadArgs {
    lateinit var uri: String
}

@InvokeArg
class ReadNextArgs {
    lateinit var id: String
    var len: Int = 262144
}

@InvokeArg
class IdArgs {
    lateinit var id: String
}

@InvokeArg
class CreateDocArgs {
    lateinit var name: String
    var mime: String = "application/octet-stream"
}

@InvokeArg
class WriteChunkArgs {
    lateinit var id: String
    var seq: Long = 0
    lateinit var dataB64: String
}

/**
 * SAF read + write. Лимиты зеркалят desktop: чанк 1 МиБ, 64 read-сессии,
 * 4 write-сессии, TTL 300 с, 20000 записей обхода, глубина 64.
 *
 * ЧЕСТНОЕ ОГРАНИЧЕНИЕ: SAF не предоставляет атомарного no-clobber publish.
 * ACTION_CREATE_DOCUMENT сам переименовывает файл при коллизии, поэтому
 * фактическое имя возвращается в createDocument/finishWrite. При обрыве
 * посередине частичный документ остаётся видимым пользователю.
 */
@TauriPlugin
class SafPlugin(private val activity: Activity) : Plugin(activity) {

    private class ReadSession(
        val stream: InputStream,
        val size: Long,
        var offset: Long,
        var lastAccess: Long
    )

    private class WriteSession(
        val uri: Uri,
        val stream: OutputStream,
        val digest: MessageDigest,
        var written: Long,
        var nextSeq: Long,
        var lastAccess: Long
    )

    private val reads = ConcurrentHashMap<String, ReadSession>()
    private val writes = ConcurrentHashMap<String, WriteSession>()
    private var seq = 0L

    private companion object {
        const val CHUNK_MAX = 1024 * 1024
        const val CHUNK_B64_MAX = 1_398_104
        const val MAX_SESSIONS = 64
        const val MAX_WRITE_SESSIONS = 4
        const val TTL_MS = 300_000L
        const val MAX_ENTRIES = 20000
        const val MAX_DEPTH = 64
        const val HEX = "0123456789abcdef"
    }

    private fun now() = System.currentTimeMillis()

    private fun hex(bytes: ByteArray): String {
        val sb = StringBuilder(bytes.size * 2)
        for (b in bytes) {
            val v = b.toInt() and 0xff
            sb.append(HEX[v shr 4])
            sb.append(HEX[v and 0x0f])
        }
        return sb.toString()
    }

    private fun reap() {
        val cutoff = now() - TTL_MS
        val it = reads.entries.iterator()
        while (it.hasNext()) {
            val e = it.next()
            if (e.value.lastAccess < cutoff) {
                runCatching { e.value.stream.close() }
                it.remove()
            }
        }
    }

    private fun reapWrites() {
        val cutoff = now() - TTL_MS
        val it = writes.entries.iterator()
        while (it.hasNext()) {
            val e = it.next()
            if (e.value.lastAccess < cutoff) {
                runCatching { e.value.stream.close() }
                // Документ не удаляем: истёкшая сессия могла уже записать данные.
                it.remove()
            }
        }
    }

    private fun takeRead(uri: Uri) {
        runCatching {
            activity.contentResolver.takePersistableUriPermission(
                uri, Intent.FLAG_GRANT_READ_URI_PERMISSION
            )
        }
    }

    private fun query(uri: Uri): JSObject {
        var name = uri.lastPathSegment ?: "file"
        var size = -1L
        var modified = 0L
        runCatching {
            activity.contentResolver.query(uri, null, null, null, null)?.use { c ->
                val ni = c.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                val si = c.getColumnIndex(OpenableColumns.SIZE)
                val mi = c.getColumnIndex(DocumentsContract.Document.COLUMN_LAST_MODIFIED)
                if (c.moveToFirst()) {
                    if (ni >= 0 && !c.isNull(ni)) name = c.getString(ni)
                    if (si >= 0 && !c.isNull(si)) size = c.getLong(si)
                    if (mi >= 0 && !c.isNull(mi)) modified = c.getLong(mi)
                }
            }
        }
        val o = JSObject()
        o.put("uri", uri.toString())
        o.put("name", name)
        o.put("size", if (size < 0) 0 else size)
        o.put("lastModified", modified)
        o.put("rel", name)
        return o
    }

    private fun displayName(uri: Uri): String = query(uri).getString("name") ?: "file"

    @Command
    fun ping(invoke: Invoke) {
        val o = JSObject()
        o.put("ok", true)
        o.put("sdk", Build.VERSION.SDK_INT)
        o.put("readSessions", reads.size)
        o.put("writeSessions", writes.size)
        invoke.resolve(o)
    }

    @Command
    fun pickFiles(invoke: Invoke) {
        val args = invoke.parseArgs(PickArgs::class.java)
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "*/*"
            putExtra(Intent.EXTRA_ALLOW_MULTIPLE, args.multiple)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            addFlags(Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION)
        }
        startActivityForResult(invoke, intent, "onPickFilesResult")
    }

    @ActivityCallback
    fun onPickFilesResult(invoke: Invoke, result: ActivityResult) {
        if (result.resultCode != Activity.RESULT_OK || result.data == null) {
            invoke.reject("выбор отменён")
            return
        }
        val data = result.data!!
        val uris = ArrayList<Uri>()
        data.clipData?.let { clip ->
            for (i in 0 until clip.itemCount) uris.add(clip.getItemAt(i).uri)
        }
        if (uris.isEmpty()) data.data?.let { uris.add(it) }
        if (uris.size > MAX_ENTRIES) {
            invoke.reject("выбрано более $MAX_ENTRIES файлов")
            return
        }
        val arr = JSArray()
        for (u in uris) {
            takeRead(u)
            arr.put(query(u))
        }
        val out = JSObject()
        out.put("entries", arr)
        invoke.resolve(out)
    }

    @Command
    fun pickTree(invoke: Invoke) {
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).apply {
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            addFlags(Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION)
        }
        startActivityForResult(invoke, intent, "onPickTreeResult")
    }

    @ActivityCallback
    fun onPickTreeResult(invoke: Invoke, result: ActivityResult) {
        if (result.resultCode != Activity.RESULT_OK || result.data == null) {
            invoke.reject("выбор каталога отменён")
            return
        }
        val tree = result.data!!.data!!
        takeRead(tree)
        val arr = JSArray()
        var count = 0
        try {
            val rootId = DocumentsContract.getTreeDocumentId(tree)
            fun walk(parentId: String, prefix: String, depth: Int) {
                if (depth > MAX_DEPTH) throw IllegalStateException("глубина более $MAX_DEPTH")
                val children = DocumentsContract.buildChildDocumentsUriUsingTree(tree, parentId)
                activity.contentResolver.query(
                    children,
                    arrayOf(
                        DocumentsContract.Document.COLUMN_DOCUMENT_ID,
                        DocumentsContract.Document.COLUMN_DISPLAY_NAME,
                        DocumentsContract.Document.COLUMN_MIME_TYPE,
                        DocumentsContract.Document.COLUMN_SIZE,
                        DocumentsContract.Document.COLUMN_LAST_MODIFIED
                    ),
                    null, null, null
                )?.use { c ->
                    while (c.moveToNext()) {
                        if (++count > MAX_ENTRIES) throw IllegalStateException("более $MAX_ENTRIES записей")
                        val id = c.getString(0)
                        val name = c.getString(1) ?: "file"
                        val mime = c.getString(2) ?: ""
                        val rel = if (prefix.isEmpty()) name else "$prefix/$name"
                        if (mime == DocumentsContract.Document.MIME_TYPE_DIR) {
                            walk(id, rel, depth + 1)
                        } else {
                            val docUri = DocumentsContract.buildDocumentUriUsingTree(tree, id)
                            val o = JSObject()
                            o.put("uri", docUri.toString())
                            o.put("name", name)
                            o.put("size", if (c.isNull(3)) 0 else c.getLong(3))
                            o.put("lastModified", if (c.isNull(4)) 0 else c.getLong(4))
                            o.put("rel", rel)
                            arr.put(o)
                        }
                    }
                }
            }
            walk(rootId, "", 0)
        } catch (e: Exception) {
            invoke.reject("обход каталога: ${e.message}")
            return
        }
        val out = JSObject()
        out.put("entries", arr)
        invoke.resolve(out)
    }

    @Command
    fun beginRead(invoke: Invoke) {
        val args = invoke.parseArgs(BeginReadArgs::class.java)
        val uri = Uri.parse(args.uri)
        if (uri.scheme != "content") {
            invoke.reject("ожидается content:// URI")
            return
        }
        reap()
        if (reads.size >= MAX_SESSIONS) {
            invoke.reject("достигнут лимит $MAX_SESSIONS сессий чтения")
            return
        }
        val meta = query(uri)
        val size = meta.getLong("size")
        val stream = try {
            activity.contentResolver.openInputStream(uri)
        } catch (e: Exception) {
            invoke.reject("поток не открыт: ${e.message}")
            return
        }
        if (stream == null) {
            invoke.reject("contentResolver вернул null-поток")
            return
        }
        val id = "saf-read-${++seq}"
        reads[id] = ReadSession(stream, size, 0, now())
        val out = JSObject()
        out.put("id", id)
        out.put("size", size)
        invoke.resolve(out)
    }

    @Command
    fun readNext(invoke: Invoke) {
        val args = invoke.parseArgs(ReadNextArgs::class.java)
        if (args.len <= 0 || args.len > CHUNK_MAX) {
            invoke.reject("len вне диапазона 1..$CHUNK_MAX")
            return
        }
        val s = reads[args.id]
        if (s == null) {
            invoke.reject("сессия чтения отсутствует или истекла")
            return
        }
        val buf = ByteArray(args.len)
        val read = try {
            var total = 0
            while (total < buf.size) {
                val n = s.stream.read(buf, total, buf.size - total)
                if (n <= 0) break
                total += n
            }
            total
        } catch (e: Exception) {
            runCatching { s.stream.close() }
            reads.remove(args.id)
            invoke.reject("чтение не выполнено: ${e.message}")
            return
        }
        s.offset += read
        s.lastAccess = now()
        val eof = read == 0 || s.offset >= s.size
        val payload = if (read == buf.size) buf else buf.copyOf(read)
        val out = JSObject()
        out.put("data", Base64.encodeToString(payload, Base64.NO_WRAP))
        out.put("offset", s.offset)
        out.put("eof", eof)
        out.put("size", s.size)
        if (eof) {
            runCatching { s.stream.close() }
            reads.remove(args.id)
        }
        invoke.resolve(out)
    }

    @Command
    fun endRead(invoke: Invoke) {
        val args = invoke.parseArgs(IdArgs::class.java)
        val s = reads.remove(args.id)
        if (s != null) runCatching { s.stream.close() }
        val out = JSObject()
        out.put("value", s != null)
        invoke.resolve(out)
    }

    // ---------- write path ----------

    @Command
    fun createDocument(invoke: Invoke) {
        val args = invoke.parseArgs(CreateDocArgs::class.java)
        val intent = Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = args.mime
            putExtra(Intent.EXTRA_TITLE, args.name)
            addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            addFlags(Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION)
        }
        startActivityForResult(invoke, intent, "onCreateDocumentResult")
    }

    @ActivityCallback
    fun onCreateDocumentResult(invoke: Invoke, result: ActivityResult) {
        if (result.resultCode != Activity.RESULT_OK || result.data == null) {
            invoke.reject("создание документа отменено")
            return
        }
        val uri = result.data!!.data
        if (uri == null) {
            invoke.reject("SAF не вернул URI документа")
            return
        }
        runCatching {
            activity.contentResolver.takePersistableUriPermission(
                uri,
                Intent.FLAG_GRANT_WRITE_URI_PERMISSION or Intent.FLAG_GRANT_READ_URI_PERMISSION
            )
        }
        reapWrites()
        if (writes.size >= MAX_WRITE_SESSIONS) {
            invoke.reject("достигнут лимит $MAX_WRITE_SESSIONS сессий записи; документ создан, но пуст")
            return
        }
        val stream = try {
            activity.contentResolver.openOutputStream(uri, "w")
        } catch (e: Exception) {
            invoke.reject("поток записи не открыт: ${e.message}")
            return
        }
        if (stream == null) {
            invoke.reject("contentResolver вернул null-поток записи")
            return
        }
        val id = "saf-write-${++seq}"
        writes[id] = WriteSession(uri, stream, MessageDigest.getInstance("SHA-256"), 0, 0, now())
        val out = JSObject()
        out.put("id", id)
        out.put("uri", uri.toString())
        // Фактическое имя: SAF мог переименовать при коллизии.
        out.put("name", displayName(uri))
        invoke.resolve(out)
    }

    @Command
    fun writeChunk(invoke: Invoke) {
        val args = invoke.parseArgs(WriteChunkArgs::class.java)
        if (args.dataB64.length > CHUNK_B64_MAX) {
            invoke.reject("чанк превышает лимит base64")
            return
        }
        val data = try {
            Base64.decode(args.dataB64, Base64.DEFAULT)
        } catch (e: Exception) {
            invoke.reject("base64 не разобран: ${e.message}")
            return
        }
        if (data.size > CHUNK_MAX) {
            invoke.reject("декодированный чанк превышает $CHUNK_MAX")
            return
        }
        val s = writes[args.id]
        if (s == null) {
            invoke.reject("сессия записи отсутствует или истекла")
            return
        }
        if (args.seq != s.nextSeq) {
            // Нарушение порядка recoverable: сессия остаётся живой.
            invoke.reject("чанк вне порядка: ожидался ${s.nextSeq}, получен ${args.seq}")
            return
        }
        try {
            s.stream.write(data)
        } catch (e: Exception) {
            runCatching { s.stream.close() }
            writes.remove(args.id)
            invoke.reject("запись чанка не выполнена: ${e.message}; документ ${s.uri} может быть частичным")
            return
        }
        s.digest.update(data)
        s.written += data.size.toLong()
        s.nextSeq += 1
        s.lastAccess = now()
        val out = JSObject()
        out.put("written", s.written)
        invoke.resolve(out)
    }

    @Command
    fun finishWrite(invoke: Invoke) {
        val args = invoke.parseArgs(IdArgs::class.java)
        val s = writes.remove(args.id)
        if (s == null) {
            invoke.reject("сессия записи отсутствует или истекла")
            return
        }
        try {
            s.stream.flush()
            s.stream.close()
        } catch (e: Exception) {
            invoke.reject("закрытие потока не подтверждено: ${e.message}; проверь документ ${s.uri} вручную")
            return
        }
        val out = JSObject()
        out.put("uri", s.uri.toString())
        out.put("name", displayName(s.uri))
        out.put("size", s.written)
        out.put("sha256", hex(s.digest.digest()))
        invoke.resolve(out)
    }

    @Command
    fun abortWrite(invoke: Invoke) {
        val args = invoke.parseArgs(IdArgs::class.java)
        val s = writes.remove(args.id)
        if (s == null) {
            val out = JSObject()
            out.put("value", false)
            invoke.resolve(out)
            return
        }
        runCatching { s.stream.close() }
        // Документ создан нами через ACTION_CREATE_DOCUMENT, поэтому удаление
        // не может уничтожить пользовательские данные.
        val deleted = runCatching {
            DocumentsContract.deleteDocument(activity.contentResolver, s.uri)
        }.getOrDefault(false)
        val out = JSObject()
        out.put("value", deleted)
        out.put("uri", s.uri.toString())
        invoke.resolve(out)
    }
}