# 一键构建：工具链在 D 盘，产物在工程内 src-tauri\target，构建后自动归档到 dist
# 用法：
#   pwsh -File .\tools\build.ps1          # release 构建 + NSIS 安装包
#   pwsh -File .\tools\build.ps1 -Dev     # 调试运行
param([switch]$Dev)

$ErrorActionPreference = 'Stop'
$root = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))

$env:RUSTUP_HOME = 'D:\dev\.rust\rustup'
$env:CARGO_HOME  = 'D:\dev\.rust\cargo'
$env:Path        = "$env:CARGO_HOME\bin;$env:Path"

Push-Location $root
try {
  if (-not (Test-Path (Join-Path $root 'node_modules\@tauri-apps\cli'))) {
    npm install --no-audit --no-fund
  }

  if ($Dev) {
    npx tauri dev
  }
  else {
    npx tauri build

    # 归档到 dist，方便直接拿包；显示名以 tauri.conf.json 的 productName 为准
    $bin  = Join-Path $root 'src-tauri\target\release'
    $dist = Join-Path $root 'dist'
    New-Item -ItemType Directory -Force -Path $dist | Out-Null

    $conf = Get-Content (Join-Path $root 'src-tauri\tauri.conf.json') -Raw | ConvertFrom-Json
    $displayName = $conf.productName
    $exeName = "$displayName.exe"

    # Cargo 名仍是 oa-desktop.exe，归档时改成产品名，和安装包/快捷方式一致
    Copy-Item (Join-Path $bin 'oa-desktop.exe') (Join-Path $dist $exeName) -Force

    # 同名旧文件（改名前的产物）清掉，避免 dist 里同时存在两套
    Get-ChildItem $dist -Filter '*.exe' |
      Where-Object { $_.Name -ne $exeName -and $_.Name -notlike '*setup.exe' } |
      Remove-Item -Force
    $setup = Get-ChildItem (Join-Path $bin 'bundle\nsis') -Filter '*setup.exe' -ErrorAction SilentlyContinue |
      Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if ($setup) { Copy-Item $setup.FullName $dist -Force }
    Get-ChildItem $dist | Select-Object Name, @{ n = 'MB'; e = { [math]::Round($_.Length / 1MB, 2) } } |
      Format-Table -AutoSize | Out-String
  }
}
finally {
  Pop-Location
}
