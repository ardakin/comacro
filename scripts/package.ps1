# Builds the installer and the portable zip into dist-release/, with SHA256SUMS.txt.
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot
Set-Location $root
& "$PSScriptRoot\fetch-vigem.ps1"
npm run tauri build
if ($LASTEXITCODE -ne 0) { throw "tauri build failed" }

$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "$root\target" }
$out = "$root\dist-release"
if (Test-Path $out) { Remove-Item -Recurse -Force $out }
New-Item -ItemType Directory "$out\portable" | Out-Null

Copy-Item "$target\release\bundle\nsis\comacro_${version}_x64-setup.exe" "$out\comacro_${version}_setup.exe"
Copy-Item "$target\release\comacro.exe", LICENSE, README.md, README.tr.md, THIRD_PARTY.md "$out\portable"
Compress-Archive -Path "$out\portable\*" -DestinationPath "$out\comacro_${version}_portable.zip"
Remove-Item -Recurse -Force "$out\portable"

Get-ChildItem $out -File | ForEach-Object { "{0}  {1}" -f (Get-FileHash -Algorithm SHA256 $_.FullName).Hash.ToLower(), $_.Name } |
    ForEach-Object -Begin { $lines = "" } -Process { $lines += "$_`n" } -End { [IO.File]::WriteAllText("$out\SHA256SUMS.txt", $lines) }
Get-ChildItem $out
