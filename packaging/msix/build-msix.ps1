<#
  Builds the Microsoft Store package (.msix) for Stiq.

  The defaults match Partner Center > Stiq > Product identity. The Store signs
  the package, so it is left unsigned here. For local tests, pass a different
  IdentityName and DataFolder so real notes are never touched.

  The Store rejects versions that start with 0, so the package version is the
  app version with 1 added to the first number: 0.1.0 ships as 1.1.0.0.
#>
param(
  [string]$IdentityName = "YajiDev.Stiq",
  [string]$Publisher = "CN=ED181071-3328-4007-BBEA-C8F11672C13D",
  [string]$PublisherDisplayName = "Yaji Dev",
  [string]$DisplayName = "Stiq",
  [string]$DataFolder = "com.stiq.notes",
  [string]$Version,
  [string]$ExePath,
  [string]$OutDir,
  [switch]$SkipBuild
)
$ErrorActionPreference = "Stop"
$repo = (Resolve-Path "$PSScriptRoot\..\..").Path
$conf = Get-Content "$repo\src-tauri\tauri.conf.json" -Raw | ConvertFrom-Json
# The Store reserves the fourth number, so it must be 0.
if (-not $Version) {
  $v = [version]$conf.version
  $Version = "$($v.Major + 1).$($v.Minor).$($v.Build)"
}
$version4 = "$Version.0"
if ($version4 -notmatch '^[1-9]\d*\.\d+\.\d+\.0$') { throw "Unsupported version: $Version" }

if (-not $SkipBuild) {
  Push-Location $repo
  try {
    pnpm tauri build --no-bundle
    if ($LASTEXITCODE -ne 0) { throw "tauri build failed" }
  } finally { Pop-Location }
}
if (-not $ExePath) { $ExePath = "$repo\src-tauri\target\release\stiq.exe" }
if (-not $OutDir) { $OutDir = "$repo\src-tauri\target\release\bundle\msix" }

$sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\makeappx.exe" |
  Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1
if (-not $sdk) { throw "Windows SDK not found (makeappx.exe)." }
$bin = $sdk.DirectoryName

$layout = Join-Path $OutDir "layout"
if (Test-Path $layout) { Remove-Item $layout -Recurse -Force }
$assets = Join-Path $layout "Assets"
New-Item -ItemType Directory -Force $assets | Out-Null
Copy-Item $ExePath "$layout\stiq.exe"

$icons = "$repo\src-tauri\icons"
foreach ($n in "StoreLogo", "Square44x44Logo", "Square71x71Logo", "Square150x150Logo", "Square310x310Logo") {
  Copy-Item "$icons\$n.png" $assets
}

Add-Type -AssemblyName System.Drawing
function Write-Icon([int]$w, [int]$h, [int]$icon, [string]$path) {
  $src = [System.Drawing.Image]::FromFile("$icons\icon.png")
  $bmp = New-Object System.Drawing.Bitmap $w, $h
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.InterpolationMode = "HighQualityBicubic"
  $g.PixelOffsetMode = "HighQuality"
  $g.DrawImage($src, [int](($w - $icon) / 2), [int](($h - $icon) / 2), $icon, $icon)
  $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
  $g.Dispose(); $bmp.Dispose(); $src.Dispose()
}
Write-Icon 310 150 120 "$assets\Wide310x150Logo.png"
# Unplated sizes stop Windows drawing a coloured square behind the taskbar icon.
foreach ($s in 16, 24, 32, 48, 256) {
  Write-Icon $s $s $s "$assets\Square44x44Logo.targetsize-$s.png"
  Copy-Item "$assets\Square44x44Logo.targetsize-$s.png" "$assets\Square44x44Logo.targetsize-${s}_altform-unplated.png"
}

$manifest = [IO.File]::ReadAllText("$PSScriptRoot\AppxManifest.xml")
$values = @{
  IDENTITY_NAME = $IdentityName; PUBLISHER = $Publisher; VERSION = $version4
  PUBLISHER_DISPLAY_NAME = $PublisherDisplayName; DISPLAY_NAME = $DisplayName; DATA_FOLDER = $DataFolder
}
foreach ($k in $values.Keys) {
  $manifest = $manifest.Replace("{{$k}}", [Security.SecurityElement]::Escape($values[$k]))
}
[IO.File]::WriteAllText("$layout\AppxManifest.xml", $manifest)

$pri = Join-Path $OutDir "priconfig.xml"
& "$bin\makepri.exe" createconfig /cf $pri /dq en-US /o | Out-Null
if ($LASTEXITCODE -ne 0) { throw "makepri createconfig failed" }
& "$bin\makepri.exe" new /pr $layout /cf $pri /mn "$layout\AppxManifest.xml" /of "$layout\resources.pri" /o | Out-Null
if ($LASTEXITCODE -ne 0) { throw "makepri new failed" }
Remove-Item $pri

$msix = Join-Path $OutDir "Stiq_${version4}_x64.msix"
& "$bin\makeappx.exe" pack /d $layout /p $msix /o | Out-Null
if ($LASTEXITCODE -ne 0) { throw "makeappx failed" }
Write-Host "Built $msix"
