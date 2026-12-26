$ErrorActionPreference = 'Stop'
$desk = Split-Path $PSScriptRoot -Parent
$repo = Split-Path $desk -Parent
$proto = Join-Path $repo 'prototype\fileforge.html'
if (-not (Test-Path -LiteralPath $proto)) { throw "Нет prototype\fileforge.html: $proto" }
$h = [System.IO.File]::ReadAllText($proto)
if ($h -notmatch 'DIAG_COUNT=19') { throw 'Прототип не содержит DIAG_COUNT=19.' }

# Инъекция ТОЛЬКО перед последним </body>. Ранние вхождения живут внутри
# JS-строк (шаблоны экспорта HTML); вставка туда несёт </script> и обрывает
# главный инлайн-скрипт — страница рендерится наполовину и не реагирует.
$idx = $h.LastIndexOf('</body>', [StringComparison]::OrdinalIgnoreCase)
if ($idx -lt 0) { throw 'В прототипе нет закрывающего body.' }

$lines = @()
foreach ($f in 'ff_bridge.js','ff_updater.js','ff_android.js') {
  if (Test-Path -LiteralPath (Join-Path $desk ('ui\' + $f))) {
    $lines += '<script src="' + $f + '"></script>'
  }
}
if ($lines.Count -eq 0) { throw 'Ни одного мостового файла нет в ui\.' }
$tags = ($lines -join "`r`n") + "`r`n"
$out = $h.Substring(0, $idx) + $tags + $h.Substring($idx)

foreach ($f in 'ff_bridge.js','ff_updater.js','ff_android.js') {
  $count = ([regex]::Matches($out, [regex]::Escape('src="' + $f + '"'))).Count
  if ($count -gt 1) { throw "Постусловие: $f встречается $count раз (ожидается 0 или 1)" }
}

New-Item -ItemType Directory -Force -Path (Join-Path $desk 'ui') | Out-Null
$target = Join-Path $desk 'ui\index.html'
[System.IO.File]::WriteAllText($target, $out, [System.Text.UTF8Encoding]::new($false))
Write-Host ("ui OK: injected before last </body> at index " + $idx + "; size " + $out.Length)