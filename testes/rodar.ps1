# Roda todos os testes automáticos e diz PASSOU/FALHOU para cada cenário.
#
#   .\testes\rodar.ps1                 # testa target\release\rounded-windows.exe
#   .\testes\rodar.ps1 -Exe caminho    # testa outro .exe
#
# Se o programa instalado estiver rodando, ele é fechado antes e reaberto
# no fim. O resultado também é salvo em testes\ultimo-resultado.md.

param([string]$Exe = (Join-Path $PSScriptRoot "..\target\release\rounded-windows.exe"))
$ErrorActionPreference = "Stop"
. (Join-Path $PSScriptRoot "util.ps1")
$script:Exe = (Resolve-Path $Exe).Path

# Uma cópia rodando bloquearia os testes (o programa só aceita uma).
$instalada = Get-Process rounded-windows -ErrorAction SilentlyContinue | Select-Object -First 1
$caminhoInstalada = if ($instalada) { $instalada.Path } else { $null }
if ($instalada) {
    Write-Host "Fechando a cópia que está rodando ($caminhoInstalada)..."
    Pedir-Saida $caminhoInstalada
    Wait-Process -Name rounded-windows -Timeout 10 -ErrorAction SilentlyContinue
}

$falsas = @()
try {
    Write-Host "Abrindo janelas de teste..."
    $comum = Abrir-JanelaFalsa "RW_Teste_Comum" "Janela de Teste" 250
    $jogo  = Abrir-JanelaFalsa "UnityWndClass" "Jogo Falso" 850
    $falsas += $comum, $jogo
    $a = $comum.Hwnd; $g = $jogo.Hwnd
    Write-Host ""

    # ---------- uma execução normal: cenários 1 a 6 e 10 ----------
    $p = Iniciar-Programa
    Start-Sleep -Milliseconds 1500

    Registrar 1 "Janela comum é arredondada ao iniciar" (Arredondada-Certo $a) (Estado $a)

    [W]::MoveWindow($a, 250, 300, 700, 500, $true) | Out-Null; Start-Sleep -Milliseconds 800
    Registrar 2 "Redimensionar refaz o recorte no novo tamanho" (Arredondada-Certo $a) (Estado $a)

    [W]::ShowWindow($a, 3) | Out-Null; Start-Sleep -Milliseconds 800      # maximizar
    $max = Normal $a; $detMax = Estado $a
    [W]::ShowWindow($a, 9) | Out-Null; Start-Sleep -Milliseconds 1200     # restaurar
    $volta = Arredondada-Certo $a
    Registrar 3 "Maximizar deixa reto; restaurar arredonda de novo" ($max -and $volta) "maximizada: $detMax | restaurada: $(Estado $a)"

    [W]::ShowWindow($a, 6) | Out-Null; Start-Sleep -Milliseconds 800      # minimizar
    $min = Normal $a
    [W]::ShowWindow($a, 9) | Out-Null; Start-Sleep -Milliseconds 1500
    $volta = Arredondada-Certo $a
    Registrar 4 "Minimizar deixa normal; voltar arredonda de novo" ($min -and $volta) "minimizada sem recorte: $min | depois: $(Estado $a)"

    Registrar 5 "Janela de jogo (UnityWndClass) nunca é tocada" (Normal $g) (Estado $g)

    $cpu = Cpu-Em $p 3
    $p.Refresh(); $mem = [math]::Round($p.PrivateMemorySize64 / 1MB, 1)
    Registrar 10 "Em repouso: CPU quase zero e memória própria < 5 MB" (($cpu -lt 50) -and ($mem -lt 5)) "CPU em 3 s: $cpu ms | memória privada: $mem MB"

    Pedir-Saida; $saiu = $p.WaitForExit(8000)
    $sobra = [W]::Etiquetas()
    Registrar 6 "Sair restaura tudo" ($saiu -and $sobra -eq 0 -and (Normal $a)) "saiu: $saiu | janelas com etiqueta: $sobra"

    # ---------- 7: regressão do bug "janelas ficaram arredondadas" ----------
    $p = Iniciar-Programa; Start-Sleep -Milliseconds 1500
    $p.Kill(); $p.WaitForExit()
    $ficou = Arredondada-Certo $a
    $p = Iniciar-Programa; Start-Sleep -Milliseconds 2500
    Pedir-Saida; $saiu = $p.WaitForExit(8000)
    $sobra = [W]::Etiquetas()
    Registrar 7 "Programa morto: a próxima execução limpa tudo (regressão)" ($ficou -and $saiu -and $sobra -eq 0 -and (Normal $a)) "recorte ficou após matar: $ficou | etiquetas no fim: $sobra"

    # ---------- 8: regressão do bug "cabo de guerra" ----------
    $p = Iniciar-Programa; Start-Sleep -Milliseconds 1500
    for ($i = 0; $i -lt 30; $i++) {
        [W]::SetWindowRgn($a, [IntPtr]::Zero, $true) | Out-Null
        [W]::MoveWindow($a, 250 + ($i % 2), 300, 700, 500, $true) | Out-Null
        Start-Sleep -Milliseconds 30
    }
    Start-Sleep -Milliseconds 500
    $desistiu = Normal $a
    $cpu = Cpu-Em $p 2
    Pedir-Saida; $saiu = $p.WaitForExit(8000)
    Registrar 8 "App que desfaz o recorte: desiste sem travar (regressão)" ($desistiu -and $cpu -lt 50 -and $saiu) "desistiu: $desistiu | CPU depois: $cpu ms | saiu: $saiu"

    # ---------- 9: segunda cópia ----------
    $p = Iniciar-Programa; Start-Sleep -Milliseconds 1200
    $p2 = Iniciar-Programa
    $limite = (Get-Date).AddSeconds(5)
    do { Start-Sleep -Milliseconds 200; $aviso = [W]::FindWindowW("#32770", "Rounded Windows") } while ($aviso -eq [IntPtr]::Zero -and (Get-Date) -lt $limite)
    $temAviso = $aviso -ne [IntPtr]::Zero
    if ($temAviso) { [W]::PostMessageW($aviso, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null }   # fecha o aviso
    $segundaSaiu = $p2.WaitForExit(5000)
    if (-not $segundaSaiu) { $p2.Kill() }
    $primeiraViva = -not $p.HasExited
    Pedir-Saida; $null = $p.WaitForExit(8000)
    Registrar 9 "Segunda cópia avisa e fecha; a primeira continua" ($temAviso -and $segundaSaiu -and $primeiraViva) "aviso: $temAviso | segunda fechou: $segundaSaiu | primeira viva: $primeiraViva"

    # ---------- 11: opções inválidas ----------
    $p = Iniciar-Programa @("abc", "999"); Start-Sleep -Milliseconds 1500
    $viva = -not $p.HasExited; $ok = Arredondada-Certo $a; $det = Estado $a
    Pedir-Saida; $null = $p.WaitForExit(8000)
    Registrar 11 "Opções inválidas (abc, 999): usa o padrão e não quebra" ($viva -and $ok) "rodando: $viva | $det"
}
finally {
    foreach ($f in $falsas) { if (-not $f.Proc.HasExited) { $f.Proc.Kill() } }
    Get-Process rounded-windows -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $script:Exe } | ForEach-Object { $_.Kill() }
    if ($caminhoInstalada) {
        Write-Host "`nReabrindo a cópia instalada..."
        Start-Process $caminhoInstalada
    }
}

# ---------- resumo ----------
$total = $script:Resultados.Count
$passou = @($script:Resultados | Where-Object { $_.Resultado -eq "PASSOU" }).Count
Write-Host ""
Write-Host "$passou de $total cenários passaram." -ForegroundColor $(if ($passou -eq $total) { "Green" } else { "Red" })

$linhas = @(
    "# Último resultado dos testes automáticos",
    "",
    "- Data: $(Get-Date -Format 'yyyy-MM-dd HH:mm')",
    "- Programa testado: ``$(Split-Path $script:Exe -Leaf)`` ($([math]::Round((Get-Item $script:Exe).Length / 1KB)) KB)",
    "- Resumo: **$passou de $total passaram**",
    "",
    "| # | Cenário | Resultado | Detalhe |",
    "|---|---|---|---|"
)
# "|" separa colunas no Markdown; nos detalhes vira ";".
foreach ($r in ($script:Resultados | Sort-Object N)) { $linhas += "| $($r.N) | $($r.Cenario) | $($r.Resultado) | $($r.Detalhe -replace '\|', ';') |" }
$arquivo = Join-Path $PSScriptRoot "ultimo-resultado.md"
[IO.File]::WriteAllLines($arquivo, $linhas, (New-Object System.Text.UTF8Encoding $false))
Write-Host "Resultado salvo em $arquivo"
if ($passou -ne $total) { exit 1 }
