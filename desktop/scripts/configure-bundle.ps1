$ErrorActionPreference = 'Stop'
$desk = Split-Path $PSScriptRoot -Parent
$configPath = Join-Path $desk 'app\tauri.conf.json'
$templatePath = Join-Path $PSScriptRoot 'bundle-template.json'
if (-not (Test-Path -LiteralPath $configPath)) { throw "нет app\tauri.conf.json" }
if (-not (Test-Path -LiteralPath $templatePath)) { throw "нет scripts\bundle-template.json" }

$config = [System.IO.File]::ReadAllText($configPath) | ConvertFrom-Json
$originalCsp = $config.app.security.csp
$originalVersion = $config.version
$originalIdentifier = $config.identifier

Add-Type -AssemblyName System.Drawing
$expected = @{ '32x32.png' = 32; '128x128.png' = 128; '128x128@2x.png' = 256; '256x256.png' = 256; '512x512.png' = 512 }
foreach ($name in $expected.Keys) {
  $file = Join-Path $desk ('app\icons\' + $name)
  if (-not (Test-Path -LiteralPath $file)) { throw "нет иконки: $name (запусти make-icons.ps1)" }
  $image = [System.Drawing.Image]::FromFile($file)
  try {
    if ($image.Width -ne $expected[$name] -or $image.Height -ne $expected[$name]) {
      throw "размер $name = $($image.Width)x$($image.Height), ожидался $($expected[$name])"
    }
  } finally { $image.Dispose() }
}
$icoPath = Join-Path $desk 'app\icons\icon.ico'
if (-not (Test-Path -LiteralPath $icoPath)) { throw "нет icon.ico" }
$bytes = [System.IO.File]::ReadAllBytes($icoPath)
if ($bytes.Length -lt 6) { throw "icon.ico слишком мал" }
if ([BitConverter]::ToUInt16($bytes, 0) -ne 0 -or [BitConverter]::ToUInt16($bytes, 2) -ne 1) {
  throw "icon.ico: неверный заголовок"
}
$icoCount = [BitConverter]::ToUInt16($bytes, 4)
$icoSizes = @()
for ($i = 0; $i -lt $icoCount; $i++) {
  $offset = 6 + 16 * $i
  if ($offset + 1 -ge $bytes.Length) { throw "icon.ico: обрезанная таблица" }
  $w = [int]$bytes[$offset]
  if ($w -eq 0) { $w = 256 }
  $icoSizes += $w
}
foreach ($need in 16, 32, 48, 256) {
  if ($icoSizes -notcontains $need) { throw "icon.ico не содержит размер $need" }
}

if ($config.PSObject.Properties.Name -contains 'plugins') {
  if ($config.plugins -and ($config.plugins.PSObject.Properties.Name -contains 'updater')) {
    throw "plugins.updater присутствует, но updater не реализован"
  }
}
if ($config.bundle -and ($config.bundle.PSObject.Properties.Name -contains 'createUpdaterArtifacts')) {
  if ($config.bundle.createUpdaterArtifacts) { throw "createUpdaterArtifacts включён без реализации updater" }
}

$bundle = [System.IO.File]::ReadAllText($templatePath) | ConvertFrom-Json
$bundle.icon = $config.bundle.icon
if (-not $bundle.icon -or $bundle.icon.Count -lt 4) { throw "список иконок в конфиге пуст или неполон" }
$config.bundle = $bundle

$json = $config | ConvertTo-Json -Depth 32
[System.IO.File]::WriteAllText($configPath, $json, [System.Text.UTF8Encoding]::new($false))

$written = [System.IO.File]::ReadAllText($configPath) | ConvertFrom-Json
if ($written.bundle.active -ne $true) { throw "постусловие: bundle.active не true" }
if (@($written.bundle.targets).Count -ne 2) { throw "постусловие: targets повреждены" }
if (@($written.bundle.targets) -notcontains 'nsis') { throw "постусловие: нет nsis" }
if (@($written.bundle.targets) -notcontains 'msi') { throw "постусловие: нет msi" }
if ($written.app.security.csp -ne $originalCsp) { throw "постусловие: CSP изменился" }
if ($written.version -ne $originalVersion) { throw "постусловие: version изменился" }
if ($written.identifier -ne $originalIdentifier) { throw "постусловие: identifier изменился" }
if (@($written.bundle.icon).Count -lt 4) { throw "постусловие: иконки потеряны" }
Write-Host "bundle OK: nsis+msi, currentUser, иконки проверены, CSP сохранён" -ForegroundColor Green