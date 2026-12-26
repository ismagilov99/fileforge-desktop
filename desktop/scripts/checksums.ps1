param(
  [Parameter(Mandatory = $true)][string]$ArtifactsDir,
  [Parameter(Mandatory = $true)][string]$OutFile
)
$ErrorActionPreference = 'Stop'

if (-not (Test-Path -LiteralPath $ArtifactsDir -PathType Container)) { throw "нет каталога артефактов: $ArtifactsDir" }
$root = (Resolve-Path -LiteralPath $ArtifactsDir).ProviderPath
$outPath = [System.IO.Path]::GetFullPath($OutFile)
if ($outPath.StartsWith($root + [System.IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) {
  throw "манифест не должен лежать внутри каталога артефактов (самоссылка)"
}

function Test-Reparse([string]$path) {
  $item = Get-Item -LiteralPath $path -Force
  return (($item.Attributes -band [System.IO.FileAttributes]::ReparsePoint) -ne 0)
}
if (Test-Reparse $root) { throw "каталог артефактов является reparse point" }

$files = Get-ChildItem -LiteralPath $root -File -Recurse -Force | Sort-Object FullName
if (-not $files -or $files.Count -eq 0) { throw "каталог артефактов пуст" }

$lines = New-Object System.Collections.Generic.List[string]
foreach ($file in $files) {
  if (Test-Reparse $file.FullName) { throw "артефакт является reparse point: $($file.FullName)" }
  if ($file.Length -le 0) { throw "пустой артефакт: $($file.FullName)" }
  if ($file.Extension -in '.sig') { throw "updater-подпись не должна попадать в релиз: $($file.Name)" }
  $relative = $file.FullName.Substring($root.Length).TrimStart('\', '/').Replace('\', '/')
  $hash = (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
  $lines.Add("$hash  $relative")
}

$parent = Split-Path -Parent $outPath
if ($parent) { New-Item -ItemType Directory -Force -Path $parent | Out-Null }
[System.IO.File]::WriteAllText($outPath, ($lines -join "`n") + "`n", [System.Text.UTF8Encoding]::new($false))
Write-Host "checksums OK: $($lines.Count) артефактов -> $outPath" -ForegroundColor Green