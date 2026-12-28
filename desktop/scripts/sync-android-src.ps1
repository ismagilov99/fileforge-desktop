$ErrorActionPreference = 'Stop'
$desk = Split-Path $PSScriptRoot -Parent
$gen = Join-Path $desk 'app\gen\android'
if (-not (Test-Path -LiteralPath $gen)) { throw "app\gen\android not found; run npx tauri android init first" }
$pkg = Join-Path $gen 'app\src\main\java\com\fileforge\desktop'
New-Item -ItemType Directory -Force -Path $pkg | Out-Null
$kt = Join-Path $desk 'android-src\SafPlugin.kt'
if (-not (Test-Path -LiteralPath $kt)) { throw "android-src\SafPlugin.kt not found" }
Copy-Item -LiteralPath $kt -Destination (Join-Path $pkg 'SafPlugin.kt') -Force
if (-not (Select-String -LiteralPath (Join-Path $pkg 'SafPlugin.kt') -Pattern '@TauriPlugin' -Quiet)) { throw "postcondition: @TauriPlugin missing" }
$resSrc = Join-Path $desk 'android-src\res'
$resDst = Join-Path $gen 'app\src\main\res'
if (Test-Path -LiteralPath $resSrc) {
  Get-ChildItem -LiteralPath $resSrc -Recurse -File | ForEach-Object {
    $rel = $_.FullName.Substring($resSrc.Length).TrimStart('\')
    $target = Join-Path $resDst $rel
    New-Item -ItemType Directory -Force -Path (Split-Path $target) | Out-Null
    Copy-Item -LiteralPath $_.FullName -Destination $target -Force
  }
  foreach ($d in 'mdpi','hdpi','xhdpi','xxhdpi','xxxhdpi') {
    foreach ($n in 'ic_launcher.png','ic_launcher_round.png','ic_launcher_foreground.png') {
      $p = Join-Path $resDst ("mipmap-" + $d + "\" + $n)
      if (-not (Test-Path -LiteralPath $p)) { throw "postcondition: missing $p" }
    }
  }
  Write-Host "android-src synced: kotlin + launcher icons"
} else {
  Write-Host "android-src synced: kotlin only"
}