# Downloads the official ViGEmBus installer and refuses it unless the hash matches.
$ErrorActionPreference = "Stop"
$url = "https://github.com/nefarius/ViGEmBus/releases/download/v1.22.0/ViGEmBus_1.22.0_x64_x86_arm64.exe"
$expected = "89220a7865076b342892f98865f3499fb7c4cfd673159e89d352c360fd014c6a"
$target = Join-Path $PSScriptRoot "..\src-tauri\windows\ViGEmBus_Setup.exe"
if (-not (Test-Path $target)) { Invoke-WebRequest -Uri $url -OutFile $target -UseBasicParsing }
$actual = (Get-FileHash -Algorithm SHA256 $target).Hash.ToLower()
if ($actual -ne $expected) {
    Remove-Item $target
    throw "ViGEmBus SHA256 mismatch: $actual"
}
