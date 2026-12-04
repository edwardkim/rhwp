# rhwp-studio-desktop 전체 빌드: WASM -> rhwp-studio -> Tauri 설치 파일(NSIS).
# 필요: Rust(rustup), wasm-pack 0.15, Node.js, Visual Studio C++ Build Tools.
#   powershell -ExecutionPolicy Bypass -File rhwp-studio-desktop\build.ps1 [-SkipWasm]
param([switch]$SkipWasm)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot

function Invoke-Step($what, [scriptblock]$block) {
  Write-Host "==> $what"
  & $block
  if ($LASTEXITCODE -ne 0) { throw "$what failed (exit $LASTEXITCODE)" }
}

Push-Location $root
try {
  if (-not $SkipWasm) {
    Invoke-Step 'WASM (wasm-pack)' { wasm-pack build --target web --release }
  }
  Copy-Item assets\logo\favicon.ico rhwp-studio\public\favicon.ico -Force

  Push-Location rhwp-studio
  try {
    if (-not (Test-Path node_modules)) { Invoke-Step 'studio npm ci' { npm ci --no-audit --no-fund } }
    Invoke-Step 'studio vite build' { npx vite build }
  } finally { Pop-Location }

  Push-Location rhwp-studio-desktop
  try {
    if (-not (Test-Path node_modules)) { Invoke-Step 'desktop npm install' { npm install --no-audit --no-fund } }
    Invoke-Step 'tauri build' { npx tauri build }
    Get-ChildItem target\release\bundle\nsis\*.exe | ForEach-Object { Write-Host "Installer: $($_.FullName)" }
  } finally { Pop-Location }
} finally { Pop-Location }
