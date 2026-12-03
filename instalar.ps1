# Instala (ou atualiza) o Rounded Windows numa pasta fixa e abre o programa.
#
#   .\instalar.ps1                     # compila, instala/atualiza e abre
#   .\instalar.ps1 -IniciarComWindows  # idem + liga "Iniciar com o Windows"
#   .\instalar.ps1 -Desinstalar        # fecha, desliga o início automático e apaga a pasta
#
# Pasta: %LOCALAPPDATA%\RoundedWindows (só do seu usuário, sem administrador).

param([switch]$IniciarComWindows, [switch]$Desinstalar)
$ErrorActionPreference = "Stop"

$pasta   = Join-Path $env:LOCALAPPDATA "RoundedWindows"
$destino = Join-Path $pasta "rounded-windows.exe"
$run     = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"
$valor   = "RoundedWindows"

function Fechar-Programa {
    $rodando = Get-Process rounded-windows -ErrorAction SilentlyContinue
    if (-not $rodando) { return }
    Write-Host "Fechando a versão que está rodando (as janelas voltam ao normal)..."
    $exe = ($rodando | Select-Object -First 1).Path
    Start-Process -FilePath $exe -ArgumentList "--sair" -Wait -NoNewWindow
    Wait-Process -Name rounded-windows -Timeout 10 -ErrorAction SilentlyContinue
    if (Get-Process rounded-windows -ErrorAction SilentlyContinue) {
        throw "O programa não fechou. Feche pelo ícone da bandeja (Sair) e rode de novo."
    }
}

if ($Desinstalar) {
    Fechar-Programa
    Remove-ItemProperty -Path $run -Name $valor -ErrorAction SilentlyContinue
    if (Test-Path $pasta) { Remove-Item -Recurse -Force $pasta }
    Write-Host "Desinstalado."
    return
}

# 1) Compila a versão final.
Write-Host "Compilando..."
$cargo = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
Push-Location $PSScriptRoot
try {
    & $cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "A compilação falhou." }
} finally { Pop-Location }
$origem = Join-Path $PSScriptRoot "target\release\rounded-windows.exe"

# 2) Fecha a versão antiga e copia a nova.
Fechar-Programa
New-Item -ItemType Directory -Force $pasta | Out-Null
Copy-Item $origem $destino -Force
Write-Host "Instalado em $destino"

# 3) Início automático: liga se pedido; se já estava ligado, aponta para a pasta fixa.
$jaLigado = $null -ne (Get-ItemProperty -Path $run -Name $valor -ErrorAction SilentlyContinue)
if ($IniciarComWindows -or $jaLigado) {
    Set-ItemProperty -Path $run -Name $valor -Value "`"$destino`""
    Write-Host "Iniciar com o Windows: ligado ($destino)"
}

# 4) Abre a versão instalada.
Start-Process $destino
Write-Host "Pronto. O ícone está perto do relógio."
