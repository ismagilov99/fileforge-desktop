#!/usr/bin/env python3
"""Compile selected pure TypeScript modules and run independent Node smoke tests."""
from __future__ import annotations

import os
import shutil
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCES = [
    'src/core/selection-order.ts', 'src/core/directory-page.ts', 'src/core/directory-selection.ts',
    'src/core/text-decoding.ts', 'src/core/zip-security.ts',
    'src/core/config.ts', 'src/core/file-names.ts', 'src/core/errors.ts',
    'src/core/crc32.ts',
]
RUNNER = r'''const assert = require('node:assert/strict');
const zlib = require('node:zlib');
const { randomBytes } = require('node:crypto');
const { SelectionSequencer, compareSelectionSequence, assertUniqueSelectionSequences, MAX_SELECTION_SEQUENCE, MAX_SELECTION_BATCH_SIZE, SELECTION_SEQUENCE_STORAGE_KEY } = require('./selection-order.js');
const { validateDirectoryPage } = require('./directory-page.js');
const { planDirectoryArchiveSelection } = require('./directory-selection.js');
const { decodeTextBytes, normalizeNewlines } = require('./text-decoding.js');
const { calculateCrc32, Crc32Accumulator } = require('./crc32.js');
const { inspectZipCentralDirectory, verifyZipArchiveIntegrity } = require('./zip-security.js');
function u16(n){const b=Buffer.alloc(2);b.writeUInt16LE(n);return b;}
function u32(n){const b=Buffer.alloc(4);b.writeUInt32LE(n>>>0);return b;}
function makeZip(entries){const local=[],central=[];let offset=0;for(const e of entries){const name=Buffer.from(e.nameBytes||Buffer.from(e.name,'utf8'));const data=Buffer.from(e.data||'');const crc=calculateCrc32(data);const flags=e.flags??(e.utf8?0x800:0);const method=e.method??0;const compressed=method===8?zlib.deflateRawSync(data):data;const l=Buffer.concat([u32(0x04034b50),u16(20),u16(flags),u16(method),u16(0),u16(0),u32(crc),u32(compressed.length),u32(data.length),u16(name.length),u16(0),name,compressed]);local.push(l);const c=Buffer.concat([u32(0x02014b50),u16(20),u16(20),u16(flags),u16(method),u16(0),u16(0),u32(crc),u32(compressed.length),u32(data.length),u16(name.length),u16(0),u16(0),u16(0),u16(0),u32(e.dir?0x10:0),u32(offset),name]);central.push(c);offset+=l.length;}const l=Buffer.concat(local),c=Buffer.concat(central);const e=Buffer.concat([u32(0x06054b50),u16(0),u16(0),u16(entries.length),u16(entries.length),u32(c.length),u32(l.length),u16(0)]);return Buffer.concat([l,c,e]);}
function ab(b){return b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength);}
class MemoryStorage { constructor(){this.values=new Map();this.failWrites=false;} getItem(key){return this.values.get(key)??null;} setItem(key,value){if(this.failWrites)throw new Error('storage unavailable');this.values.set(key,value);} }
class SerialLockManager { constructor(){this.tail=Promise.resolve();} request(_name,callback){const result=this.tail.then(callback);this.tail=result.then(()=>undefined,()=>undefined);return result;} }
(async()=>{
  const sequence=new SelectionSequencer();
  assert.deepEqual([sequence.next(),sequence.next(),sequence.next(),sequence.next()],['1','2','3','4']);
  sequence.observe('100'); assert.equal(sequence.next(),'101');
  assert.equal(compareSelectionSequence('10','9'),1);
  assertUniqueSelectionSequences(['1','2','3']);
  assert.throws(()=>assertUniqueSelectionSequences(['1','1']));
  assert.throws(()=>new SelectionSequencer().observe('0'));
  const sharedStorage=new MemoryStorage(); const sharedLocks=new SerialLockManager();
  const contextA=new SelectionSequencer(sharedStorage,sharedLocks); const contextB=new SelectionSequencer(sharedStorage,sharedLocks);
  const [rangeA,rangeB]=await Promise.all([contextA.nextManyAsync(3),contextB.nextManyAsync(2)]);
  assert.deepEqual(rangeA,['1','2','3']); assert.deepEqual(rangeB,['4','5']);
  assert.equal(sharedStorage.getItem(SELECTION_SEQUENCE_STORAGE_KEY),'6');
  const reloaded=new SelectionSequencer(sharedStorage,sharedLocks); assert.deepEqual(await reloaded.nextManyAsync(2),['6','7']);
const guarded=new SelectionSequencer(new MemoryStorage(),sharedLocks); assert.throws(()=>guarded.next(),/must use nextManyAsync/i); assert.throws(()=>guarded.observe('100'),/must use observeAsync/i);
  const observedStorage=new MemoryStorage(); const observed=new SelectionSequencer(observedStorage,sharedLocks); await observed.observeAsync('120'); assert.equal(await observed.nextAsync(),'121'); await observed.observeAsync('3'); assert.equal(await observed.nextAsync(),'122');
  const failingStorage=new MemoryStorage(); const failingSequence=new SelectionSequencer(failingStorage,sharedLocks); failingStorage.failWrites=true;
  await assert.rejects(failingSequence.nextManyAsync(1),/storage unavailable/i); failingStorage.failWrites=false;
  assert.deepEqual(await failingSequence.nextManyAsync(1),['1']);
  const malformedStorage=new MemoryStorage(); malformedStorage.values.set(SELECTION_SEQUENCE_STORAGE_KEY,'0004');
  const malformedSequence=new SelectionSequencer(malformedStorage,sharedLocks); assert.throws(()=>malformedSequence.peekNext(),/malformed/i);
  const unreadableStorage={getItem(){throw new Error('storage access denied');},setItem(){}};
  const unreadableSequence=new SelectionSequencer(unreadableStorage,sharedLocks); await assert.rejects(unreadableSequence.nextAsync(),/storage access denied/i);
  const noLockSequence=new SelectionSequencer(new MemoryStorage(),null);
  await assert.rejects(noLockSequence.nextManyAsync(1),/Web Locks API is not supported/i);
  assert.throws(()=>noLockSequence.next(),/must use nextManyAsync/i);
  await assert.rejects(noLockSequence.nextManyAsync(MAX_SELECTION_BATCH_SIZE+1),/between 0 and/i);
  const ceiling=new SelectionSequencer(); ceiling.observe(MAX_SELECTION_SEQUENCE.toString()); assert.throws(()=>ceiling.next(),/exhausted/i);
  function dirFile(name,path){const file=new File(['x'],name);Object.defineProperty(file,'webkitRelativePath',{value:path});return file;}
  const dirPlan=planDirectoryArchiveSelection([dirFile('readme.md','Project/docs/readme.md'),dirFile('types.ts','Project/docs/api/types.ts'),dirFile('logo.png','Project/images/logo.png')]);
  assert.deepEqual(dirPlan.folders,['Project','Project/docs','Project/docs/api','Project/images']);
  assert.deepEqual(dirPlan.events,[{kind:'folder',folderPath:'Project'},{kind:'folder',folderPath:'Project/docs'},{kind:'file',fileIndex:0},{kind:'folder',folderPath:'Project/docs/api'},{kind:'file',fileIndex:1},{kind:'folder',folderPath:'Project/images'},{kind:'file',fileIndex:2}]);
  const dirIncrement=planDirectoryArchiveSelection([dirFile('new.txt','Project/docs/new.txt')],['Project','Project/docs']); assert.deepEqual(dirIncrement.folders,[]); assert.deepEqual(dirIncrement.events,[{kind:'file',fileIndex:0}]);
  assert.throws(()=>planDirectoryArchiveSelection([dirFile('escape.txt','Project/../escape.txt')]),/структур/i);
  assert.throws(()=>planDirectoryArchiveSelection([dirFile('escape.txt','C:/Project/escape.txt')]),/абсолютный|некорректный/i);
  assert.throws(()=>planDirectoryArchiveSelection([dirFile('other.txt','Project/file.txt')]),/не совпадает/i);
  assert.throws(()=>planDirectoryArchiveSelection([dirFile('one.txt','Project/docs?/one.txt'),dirFile('two.txt','Project/docs*/two.txt')]),/конфликтуют после безопасной нормализации/i);
  assert.throws(()=>planDirectoryArchiveSelection([dirFile('deep.txt',`Project/${Array(32).fill('sub').join('/')}/deep.txt`)]),/структур/i);
  assert.throws(()=>planDirectoryArchiveSelection(Array.from({length:151},(_,i)=>dirFile(`f${i}.txt`,`Project/f${i}.txt`))),/not more|не более/i);
  const maxDirectoryTree=planDirectoryArchiveSelection(Array.from({length:150},(_,i)=>dirFile(`f${i}.txt`,`Dir${i}/f${i}.txt`))); assert.equal(maxDirectoryTree.folders.length,150); assert.equal(maxDirectoryTree.events.length,300);
  assert.equal((await new SelectionSequencer(null,null).nextManyAsync(maxDirectoryTree.events.length)).length,300);
  assert.throws(()=>planDirectoryArchiveSelection([dirFile('x.txt','Project/x.txt')],['Project','Project/sub',...Array.from({length:149},(_,i)=>`Extra${i}`)]),/folders|папок/i);
  await assert.rejects(new SelectionSequencer().nextManyAsync(MAX_SELECTION_BATCH_SIZE+1),/between 0 and/i);

  validateDirectoryPage([{sequence:'2',parentSequence:'1',displayName:'child.txt',kind:'file',sizeBytes:'7'}],'1','2',false,100);
  assert.throws(()=>validateDirectoryPage([{sequence:'2',parentSequence:'2',displayName:'x',kind:'file',sizeBytes:'0'}],'1','2',false));
  assert.throws(()=>validateDirectoryPage([{sequence:'2',parentSequence:'1',displayName:'../x',kind:'file',sizeBytes:'0'}],'1','2',false));
  assert.throws(()=>validateDirectoryPage([{sequence:'2',parentSequence:'1',displayName:'x',kind:'file',sizeBytes:'0'}],'1','3',false));

  const cases=[['windows-1251',[0xcf,0xf0,0xe8,0xe2,0xe5,0xf2]],['koi8-r',[0xf0,0xd2,0xc9,0xd7,0xc5,0xd4]],['ibm866',[0x8f,0xe0,0xa8,0xa2,0xa5,0xe2]]];
  for(const [encoding,bytes] of cases) assert.equal(decodeTextBytes(new Uint8Array(bytes),{encoding,newlineMode:'preserve'}),'Привет');
  assert.equal(normalizeNewlines('a\r\nb\rc\n','lf'),'a\nb\nc\n');
  assert.equal(normalizeNewlines('a\nb','crlf'),'a\r\nb');
  assert.throws(()=>decodeTextBytes(new Uint8Array([0xff]),{encoding:'utf-8',newlineMode:'preserve'}));

  const crcInput=new TextEncoder().encode('123456789'); assert.equal(calculateCrc32(crcInput),0xcbf43926);
  const accumulator=new Crc32Accumulator(); accumulator.update(crcInput.subarray(0,3)).update(crcInput.subarray(3));
  assert.equal(accumulator.digest(),calculateCrc32(crcInput)); assert.equal(accumulator.digest(),calculateCrc32(crcInput));
  assert.throws(()=>accumulator.update(crcInput));

  const randomPayload=randomBytes(8192);
  const zip=makeZip([{name:'one.txt',data:'first',utf8:true},{name:'empty/',dir:true,utf8:true},{name:'payload.bin',data:randomPayload,utf8:true,method:8}]);
  const result=await verifyZipArchiveIntegrity(ab(zip));
  assert.deepEqual(result,{filesChecked:2,directoriesChecked:1,uncompressedBytesChecked:5+randomPayload.length});
  const corrupted=Buffer.from(zip); corrupted[30+Buffer.byteLength('one.txt')] ^= 1;
  await assert.rejects(verifyZipArchiveIntegrity(ab(corrupted)),(error)=>error && error.code==='ZIP_CRC_MISMATCH');
  const preCancelled=new AbortController(); preCancelled.abort();
  await assert.rejects(verifyZipArchiveIntegrity(ab(zip),'cp437',preCancelled.signal),{name:'AbortError'});

  const cp437=makeZip([{nameBytes:[0x82,0x2e,0x74,0x78,0x74],data:'x'}]);
  assert.equal(inspectZipCentralDirectory(ab(cp437))[0].name,'é.txt');
  const cp866=makeZip([{nameBytes:[0x8f,0xe0,0xa8,0xa2,0xa5,0xe2,0x2e,0x74,0x78,0x74],data:'x'}]);
  assert.equal(inspectZipCentralDirectory(ab(cp866),'ibm866')[0].name,'Привет.txt');
  const traversal=makeZip([{name:'../escape.txt',data:'x'}]);
  assert.throws(()=>inspectZipCentralDirectory(ab(traversal)));
  console.log('PURE MODULE RUNTIME: PASS — persisted sequence, serialized concurrent batch reservations, reload continuation, storage-failure, unreadable/malformed-cursor, bounded-batch and missing-Web-Locks fail-closed checks, nested directory selection/path rejection, IPC page validation, UTF-8/CP1251/KOI8-R/CP866, newline normalization, incremental CRC32, CP437/CP866 ZIP names, STORE+DEFLATE integrity, corrupt CRC, cancellation, traversal rejection.');
})().catch(error=>{console.error(error);process.exit(1)});
'''


def main() -> None:
    local_tsc = ROOT / 'node_modules' / '.bin' / ('tsc.cmd' if os.name == 'nt' else 'tsc')
    tsc = str(local_tsc) if local_tsc.exists() else shutil.which('tsc')
    node = shutil.which('node')
    if not tsc or not node:
        raise SystemExit('TypeScript compiler and Node.js are required; install the pinned project toolchain first.')
    with tempfile.TemporaryDirectory(prefix='fileforge-core-smoke-') as tmp:
        out = Path(tmp) / 'compiled'
        command = [tsc, '--target', 'ES2022', '--module', 'commonjs', '--moduleResolution', 'node',
                   '--lib', 'ES2022,DOM', '--strict', '--skipLibCheck', '--outDir', str(out)]
        command.extend(str(ROOT / item) for item in SOURCES)
        compile_result = subprocess.run(command, cwd=ROOT, text=True, capture_output=True)
        if compile_result.returncode:
            print(compile_result.stdout, end='')
            print(compile_result.stderr, end='')
            raise SystemExit(compile_result.returncode)
        runner = out / 'smoke.cjs'
        runner.write_text(RUNNER, encoding='utf-8')
        run_result = subprocess.run([node, str(runner)], cwd=out, text=True)
        if run_result.returncode:
            raise SystemExit(run_result.returncode)


if __name__ == '__main__':
    main()
