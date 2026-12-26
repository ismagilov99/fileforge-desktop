# FileForge — final requirements state (38 items)

Source of status: `01_CURRENT_PROJECT_SOURCE/FileForge_Desktop_Integrated_Backend_Candidate/AUDIT/REQUIREMENTS_38.csv`. Values below preserve the source status labels. Review date: 2026-12-23.

**Distribution:** 26 NOT IMPLEMENTED · 9 PARTIAL · 2 BLOCKED / DISABLED · 1 NOT VERIFIED. No row in the supplied authoritative CSV is fully VERIFIED.

| # | Requirement | Status | Evidence / limitation |
|---:|---|---|---|
| 1 | PNG/JPEG/WebP/GIF/BMP/SVG conversions + ZIP | **NOT IMPLEMENTED** | No desktop media pipeline or codecs in active code. |
| 2 | Text export TXT/MD/HTML/JSON/CSV/XML | **NOT IMPLEMENTED** | No desktop text export writer. |
| 3 | Create ZIP | **BLOCKED / DISABLED** | Legacy writer retained outside active build; unsafe path IPC removed; no Output Broker. |
| 4 | Merge UTF-8 text including ZIP entries | **NOT IMPLEMENTED** | No archive reader or text merge engine. |
| 5 | LAN transfer / LocalSend | **NOT IMPLEMENTED** | No LAN service or LocalSend protocol implementation. |
| 6 | Order equals user send/add order | **NOT IMPLEMENTED** | Lexical sorting has been removed and the scanner preserves native enumeration order within a selected directory. Explicit user-ordered multi-selection/root sequencing is still absent. |
| 7 | No artificial file-size/file-count quotas | **PARTIAL** | No per-file byte cap is imposed by the native input broker. Grant registry bounds concurrent grant sessions (128/window), and the transient manifest consumes real disk; these are control-plane/resource protections, not per-file size quotas. Browser frontend limits are outside this addon and require review in the full upstream repository. |
| 8 | Free-space check and graceful stop | **PARTIAL** | Directory discovery checks a 64 MiB OS reserve and periodically estimates transient manifest growth; output preflight, user-facing free-space display and Windows disk-full tests are absent. |
| 9 | Recursive folder traversal/copy | **PARTIAL** | Secure recursive discovery exists; copying is disabled and no Output Broker exists. |
| 10 | Progress MB/s + ETA | **PARTIAL** | Directory discovery emits counts/bytes only; no throughput/ETA; UI not wired. |
| 11 | Streaming data processing | **PARTIAL** | SHA-256 reads a granted handle in 1 MiB chunks; directory scan is disk-manifest-backed; no copy/archive streams. |
| 12 | No service signatures/extra metadata in outputs | **NOT VERIFIED** | No active output writers; legacy source behavior is not a release guarantee. |
| 13 | Cancellation cleans temporary data | **PARTIAL** | Directory scans and SHA-256 operations are owner-cancellable; hash checks cancellation between chunks and discards cancelled digests. Native dialogs are not interruptible and crash-orphan scavenging is absent. |
| 14 | Integrity verification after operation | **PARTIAL** | Granted-file SHA-256 exists; no copied-output hash comparison / archive integrity pipeline. |
| 15 | Resume after interruption | **NOT IMPLEMENTED** | No durable operation checkpoint or recovery state machine. |
| 16 | Atomic output writes | **NOT IMPLEMENTED** | No output broker, staging or atomic publish command; all writes disabled. |
| 17 | Preserve source dates/metadata | **PARTIAL** | Directory manifest captures selected metadata; no output writer to preserve it. |
| 18 | ZIP extraction, CP866/zip-slip protection | **NOT IMPLEMENTED** | No archive extraction implementation. |
| 19 | Browse ZIP and extract selected entry | **NOT IMPLEMENTED** | No archive catalog/extraction UI or backend. |
| 20 | Optional AES-256 | **NOT IMPLEMENTED** | No archive crypto profile or key derivation. |
| 21 | Split volumes and join | **NOT IMPLEMENTED** | No multi-volume format implementation. |
| 22 | 7z/TAR/TAR.GZ/TAR.BZ2/TAR.XZ | **NOT IMPLEMENTED** | No 7z/TAR adapters. |
| 23 | Edit existing archive | **NOT IMPLEMENTED** | No archive rewrite transaction. |
| 24 | Merge archives | **NOT IMPLEMENTED** | No archive merge/conflict policy. |
| 25 | ZIP STORE and DEFLATE levels 1–9 | **BLOCKED / DISABLED** | Only legacy code exists and is not active; ZIP output intentionally disabled pending output security. |
| 26 | Parallel processing (Rayon) | **NOT IMPLEMENTED** | No bounded ordered worker pipeline; intentionally not enabled. |
| 27 | Test archive without extraction | **NOT IMPLEMENTED** | No active archive reader/test command. |
| 28 | SFX EXE | **NOT IMPLEMENTED** | No SFX format, signing, or Windows installer integration. |
| 29 | Convert archive formats | **NOT IMPLEMENTED** | No extraction/repack conversion engine. |
| 30 | Search filenames inside archives | **NOT IMPLEMENTED** | No archive catalog. |
| 31 | Preserve EXIF/metadata | **NOT IMPLEMENTED** | No image metadata pipeline. |
| 32 | EXIF auto-orientation / lossless rotation | **NOT IMPLEMENTED** | No orientation or lossless transforms. |
| 33 | Lossless image conversion | **NOT IMPLEMENTED** | No format-pair quality contract or codecs. |
| 34 | Audio/video remux without transcoding | **NOT IMPLEMENTED** | No media container pipeline. |
| 35 | CP1251/KOI8 to UTF-8 + newline normalization | **NOT IMPLEMENTED** | No encoding detection/conversion engine. |
| 36 | SHA-256 hash tool | **PARTIAL** | Native SHA-256 command hashes a granted file; only one file at a time; no runtime/build proof. |
| 37 | Open output folder / open result app | **NOT IMPLEMENTED** | No output stage or allowlisted opener. |
| 38 | Drag result into Telegram/browser/email via virtual files | **NOT IMPLEMENTED** | No Windows IDataObject/FILEDESCRIPTOR/FILECONTENTS implementation. |
