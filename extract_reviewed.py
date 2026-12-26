"""Восстанавливает дерево FileForge_Reviewed_Project из текстового дампа."""
import re, sys, pathlib

src = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
out_root = pathlib.Path(sys.argv[2]).resolve()
lines = src.splitlines()
i, written = 0, 0
while i < len(lines):
    line = lines[i]
    if line.startswith("FILE: "):
        rel = line[len("FILE: "):].strip()
        i += 1
        while i < len(lines) and lines[i] and set(lines[i]) <= {"="}:
            i += 1
        if i >= len(lines):
            raise SystemExit("обрыв дампа после FILE: " + rel)
        m = re.match(r"^(`{3,})", lines[i])
        if not m:
            raise SystemExit("ожидался fence после FILE: %s, строка %d: %r" % (rel, i + 1, lines[i]))
        fence = m.group(1)
        i += 1
        buf = []
        while i < len(lines) and lines[i] != fence:
            buf.append(lines[i])
            i += 1
        if i >= len(lines):
            raise SystemExit("незакрытый fence для " + rel)
        i += 1
        target = out_root / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text("\n".join(buf) + "\n", encoding="utf-8")
        written += 1
    else:
        i += 1
print("EXTRACT OK:", written, "files ->", out_root)