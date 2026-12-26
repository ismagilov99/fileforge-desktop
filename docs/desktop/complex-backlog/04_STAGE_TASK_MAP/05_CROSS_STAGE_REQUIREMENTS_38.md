## 8. Полная карта 38 требований: что финальный сложный этап обязан проверить

Этот список фиксирует исходные requirement IDs. Не удалять и не перенумеровывать строки.

| ID | Требование | Тяжёлый остаток, который нельзя считать закрытым только по Web-профилю |
|---:|---|---|
| 1 | PNG/JPEG/WebP/GIF/BMP/SVG conversion + ZIP | Native broker-backed writer; explicit metadata/EXIF/color policy; codec correctness and fixtures. |
| 2 | TXT/MD/HTML/JSON/CSV/XML export | Broker-backed Desktop writes; byte-level output contract and Windows runtime. |
| 3 | ZIP create | Streaming native writer, same-directory staging, atomic no-clobber publish, journal and recovery. |
| 4 | Merge UTF-8 text including ZIP entries | Broker output, supported ZIP feature policy, encoding/newline and runtime fixtures. |
| 5 | LAN transfer / LocalSend | Protocol compatibility, discovery, pairing, trust, TLS/security and real-device tests. |
| 6 | Preserve user add order | Native multi-root session, persistent selected-item restoration, end-to-end sequence and WebView runtime. |
| 7 | No artificial size/count limits | Resource-safe limits/capacity policy, huge-file/tree stress and user-visible behavior; never promise unlimited resources. |
| 8 | Free-space check and graceful stop | Destination space estimate, disk-full recovery at every transaction stage and Windows tests. |
| 9 | Recursive traversal/copy | Secure Copy/Move through broker, skip/report semantics, ACL/reparse/identity validation. |
| 10 | MB/s + ETA | True byte totals/current/remaining for output; measured throughput, stable ETA and unknown-total behavior. |
| 11 | Streaming processing | Bounded memory pipeline, chunk streaming, backpressure and cancellation. |
| 12 | No service signatures/extra metadata | Written-byte policy and independent byte-level fixtures; no writer means not verified. |
| 13 | Cancellation cleans temporary data | Durable cleanup/recovery, startup orphan scavenger and process-kill tests. |
| 14 | Post-operation integrity | Destination read-back size/hash and I/O-fault tests. |
| 15 | Resume after interruption | Durable checkpoints, source identity, recovery/reconciliation and restart tests. |
| 16 | Atomic output writes | Handle-relative staging, flush, same-parent no-clobber publication and power-failure limits. |
| 17 | Preserve source dates/metadata | Explicit supported metadata contract and safe native application after publication. |
| 18 | ZIP extraction / CP866 / zip-slip | Broker extraction, ZIP64/encryption decision, path policy, malformed archive fuzzing. |
| 19 | Browse ZIP / selected entry | Safe broker-backed selected-entry extraction and final destination verification. |
| 20 | AES-256 ZIP | Reviewed encryption profile/KDF/password lifecycle/interoperability. |
| 21 | Split volumes and join | Volume format/index, integrity, missing part and interrupted join policy. |
| 22 | 7z/TAR/TAR.GZ/TAR.BZ2/TAR.XZ | Maintained parsers/codecs, licenses, security limits and per-format fixtures. |
| 23 | Edit existing archive | Transactional rewrite, collision policy, preservation of supported metadata. |
| 24 | Merge archives | Archive-to-archive import, ordering/collision/metadata and broker publication. |
| 25 | ZIP STORE/DEFLATE 1–9 | Desktop broker integration, actual builds, CRC and cross-tool interoperability. |
| 26 | Parallel processing | Bounded native pipeline, backpressure, deterministic order and cancellation. |
| 27 | Test archive without extracting | Real Vitest/WebView runtime, malformed-archive fuzzing and bounded-resource tests. |
| 28 | SFX EXE | Signed executable format, trust/AV/malware review and installer policy. |
| 29 | Archive format conversion | Safe streaming parser/encoder adapters and broker-backed repack pipeline. |
| 30 | Search inside archive | Large catalog virtualization, responsiveness and packaged WebView tests. |
| 31 | Preserve EXIF/metadata | Metadata parser/writer, privacy policy and round-trip fixtures. |
| 32 | Auto-orientation/lossless rotation | Explicit orientation parser, lossless transform or explicit unsupported profile. |
| 33 | Lossless image conversion | Codec-specific lossless transform and pixel/bitstream proof. |
| 34 | Audio/video remux | Container/codec compatibility, maintained libs, large-file and independent-playback tests. |
| 35 | CP1251/KOI8/CP866 + newline normalization | Real Node/browser/WebView tests for BOM, malformed bytes and line-ending behavior. |
| 36 | SHA-256 | Windows runtime, multi-file/batch progress, >4 GiB, mutation, cancellation and independent hash. |
| 37 | Open output folder/application | Allowlisted open/reveal command tied to a verified published output grant. |
| 38 | Drag to Telegram/browser/email via Virtual Files | STA COM virtual file provider, delayed rendering, cleanup and target application interoperability. |

---
