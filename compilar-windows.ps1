$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw 'Instala Rust desde https://rustup.rs/ y las herramientas C++ de Visual Studio. Reinicia PowerShell.'
}
cargo test --all-targets
if ($LASTEXITCODE -ne 0) { throw 'Fallaron las pruebas o la compilacion.' }
cargo build --release
if ($LASTEXITCODE -ne 0) { throw 'No se pudo construir el ejecutable.' }
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item target/release/radio-escolar.exe dist/RadioEscolar.exe -Force
Write-Host 'Ejecutable creado en dist/RadioEscolar.exe'
