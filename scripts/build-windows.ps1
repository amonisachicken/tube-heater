# Build Windows x64 VST3 + CLAP with MSVC into dist\windows.
$ErrorActionPreference = "Stop"
$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
Set-Location $Root
$Out = Join-Path $Root "dist\windows"
if (Test-Path $Out) { Remove-Item -Recurse -Force $Out }
New-Item -ItemType Directory -Force -Path $Out | Out-Null

foreach ($Variant in @("mono", "stereo")) {
    if ($Variant -eq "mono") { $Name = "Tube Heater Mono" } else { $Name = "Tube Heater Stereo" }
    @"
["tube-heater"]
name = "$Name"
"@ | Set-Content -Encoding ascii (Join-Path $Root "bundler.toml")
    cargo nih-plug bundle tube-heater --release --features $Variant --target x86_64-pc-windows-msvc
    Copy-Item -Recurse -Force (Join-Path $Root "target\bundled\$Name.vst3") $Out
    Copy-Item -Force (Join-Path $Root "target\bundled\$Name.clap") $Out
}
Remove-Item (Join-Path $Root "bundler.toml") -ErrorAction SilentlyContinue
Write-Host "Windows bundles: $Out"
