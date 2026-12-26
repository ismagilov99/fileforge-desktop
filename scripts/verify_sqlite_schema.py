#!/usr/bin/env python3
"""Exercise the SQLite schema embedded in the Rust manifest implementation.

This checks schema syntax and basic CHECK/FK constraints with Python's SQLite.
It is not a substitute for rusqlite 0.44 runtime tests.
"""
from __future__ import annotations
import re
import sqlite3
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
source = (ROOT / 'src-tauri/src/security/directory_broker/manifest.rs').read_text(encoding='utf-8')
app_match = re.search(r'const APPLICATION_ID: i64 = (0x[0-9A-Fa-f]+|[0-9]+);', source)
version_match = re.search(r'const MANIFEST_VERSION: i64 = ([0-9]+);', source)
schema_match = re.search(r'let schema = format!\(\s*"(.*?)"\s*,?\s*\);', source, re.S)
if not (app_match and version_match and schema_match):
    raise SystemExit('FAIL: could not locate schema or constants in Rust source')
application_id = int(app_match.group(1), 0)
manifest_version = int(version_match.group(1))
schema = schema_match.group(1).replace('{APPLICATION_ID}', str(application_id)).replace('{MANIFEST_VERSION}', str(manifest_version))
# Rust regular string literals in this SQL contain only normal newline escapes.
schema = schema.replace(r'\n', '\n').replace(r'\t', '\t').replace(r'\"', '"').replace(r'\\', '\\')

conn = sqlite3.connect(':memory:')
conn.execute('PRAGMA foreign_keys=ON')
conn.executescript(schema)
assert conn.execute('PRAGMA application_id').fetchone()[0] == application_id
assert conn.execute('PRAGMA user_version').fetchone()[0] == manifest_version
assert conn.execute("SELECT value FROM metadata WHERE key='manifest_version'").fetchone()[0] == bytes([manifest_version])
assert conn.execute("SELECT value FROM metadata WHERE key='state'").fetchone()[0] == b'building'

# A minimal valid root and child should satisfy the schema.
conn.execute("INSERT INTO entries(parent_seq,component_utf16,entry_kind,size_bytes,volume_serial,file_id,creation_time,last_write_time,change_time,attributes) VALUES(NULL,x'',1,0,?, ?,0,0,0,16)", (bytes(8), bytes(16)))
root_id = conn.execute('SELECT last_insert_rowid()').fetchone()[0]
conn.execute("INSERT INTO entries(parent_seq,component_utf16,entry_kind,size_bytes,volume_serial,file_id,creation_time,last_write_time,change_time,attributes) VALUES(?,x'6100',0,1,?,?,0,0,0,0)", (root_id, bytes(8), bytes([1])+bytes(15)))

# Prepare a later-sequence parent so the ancestry monotonicity CHECK can be
# tested independently of the foreign-key constraint.
conn.execute("INSERT INTO entries(seq,parent_seq,component_utf16,entry_kind,size_bytes,volume_serial,file_id,creation_time,last_write_time,change_time,attributes) VALUES(10,NULL,x'',1,0,?,?,0,0,0,16)", (bytes(8), bytes([10])+bytes(15)))

invalid_cases = [
    ("INSERT INTO entries(parent_seq,component_utf16,entry_kind,size_bytes,volume_serial,file_id,creation_time,last_write_time,change_time,attributes) VALUES(1,x'6100',0,-1,?,?,0,0,0,0)", (bytes(8), bytes(16))),
    ("INSERT INTO entries(parent_seq,component_utf16,entry_kind,size_bytes,volume_serial,file_id,creation_time,last_write_time,change_time,attributes) VALUES(1,x'61',0,1,?,?,0,0,0,0)", (bytes(8), bytes(16))),
    ("INSERT INTO entries(parent_seq,component_utf16,entry_kind,size_bytes,volume_serial,file_id,creation_time,last_write_time,change_time,attributes) VALUES(999,x'6100',0,1,?,?,0,0,0,0)", (bytes(8), bytes(16))),
    ("INSERT INTO entries(parent_seq,component_utf16,entry_kind,size_bytes,volume_serial,file_id,creation_time,last_write_time,change_time,attributes) VALUES(1,x'',0,1,?,?,0,0,0,0)", (bytes(8), bytes(16))),
    ("INSERT INTO entries(seq,parent_seq,component_utf16,entry_kind,size_bytes,volume_serial,file_id,creation_time,last_write_time,change_time,attributes) VALUES(5,10,x'6200',0,1,?,?,0,0,0,0)", (bytes(8), bytes([5])+bytes(15))),
    ("INSERT INTO entries(parent_seq,component_utf16,entry_kind,size_bytes,volume_serial,file_id,creation_time,last_write_time,change_time,attributes) VALUES(1,x'6100',0,1,?,?,0,0,0,0)", (bytes(8), bytes([2])+bytes(15))),
]
for statement, args in invalid_cases:
    try:
        conn.execute(statement, args)
    except sqlite3.IntegrityError:
        pass
    else:
        raise SystemExit('FAIL: an invalid row bypassed manifest CHECK/FK constraints')

print(f'SQLITE SCHEMA: PASS (Python SQLite {sqlite3.sqlite_version}; app_id={application_id:#x}; schema={manifest_version}; valid row accepted; {len(invalid_cases)} invalid rows rejected)')
print('LIMITATION: this is schema-level validation, not a rusqlite 0.44 / Windows filesystem runtime test.')
