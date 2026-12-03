# Parte DETERMINÍSTICA do fluxo de publicar versão (não decide nada, não publica nada).
#
#   .\scripts\preparar-versao.ps1            # confere main, compila, testa e junta os dados
#   .\scripts\preparar-versao.ps1 -Simular   # idem, mas aceita outra branch / mudanças locais
#
# Saída em target\versao\:
#   dados.json           o que mudou, resultado dos testes, tamanho e SHA-256 do .exe
#   rounded-windows.exe  o arquivo que vai para o download
#   testes.md            o relatório completo dos testes desta execução
# Se algo falhar, para com erro e explica o motivo.

param([switch]$Simular)
# "Continue": git/cargo escrevem progresso no stderr, e o PowerShell 5.1 trataria isso
# como erro fatal. Cada passo confere o resultado ($LASTEXITCODE) explicitamente.
$ErrorActionPreference = "Continue"
$raiz = Split-Path $PSScriptRoot -Parent
Set-Location $raiz
$gh = "C:\Program Files\GitHub CLI\gh.exe"
$cargo = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"

function Falhar([string]$motivo) { Write-Host "PARADO: $motivo" -ForegroundColor Red; exit 1 }
function Passo([string]$texto) { Write-Host "-> $texto" }

# 1) O código a publicar é exatamente o que está no GitHub, na main?
$branch = (git branch --show-current).Trim()
$sujo = git status --porcelain
Passo "Branch: $branch"
if (-not $Simular) {
    if ($branch -ne "main") { Falhar "publique a partir da main (está em '$branch')." }
    if ($sujo) { Falhar "há mudanças não commitadas:`n$($sujo -join "`n")" }
    git fetch -q origin
    if ((git rev-parse HEAD) -ne (git rev-parse origin/main)) { Falhar "a main local está diferente da main do GitHub (faça pull/push antes)." }
} elseif ($branch -ne "main" -or $sujo) {
    Write-Host "   (simulação: ignorando branch/mudanças locais)" -ForegroundColor Yellow
}

# 2) Compila e roda todos os testes.
Passo "Compilando..."
& $cargo build --release 2>&1 | Out-Null
if ($LASTEXITCODE -ne 0) { Falhar "a compilação falhou (rode 'cargo build --release' para ver o erro)." }

Passo "Rodando os testes (leva ~1 minuto)..."
$pastaSaida = Join-Path $raiz "target\versao"
New-Item -ItemType Directory -Force $pastaSaida | Out-Null
$arqRelatorio = "testes/ultimo-resultado.md"
$relatorioLimpoAntes = -not (git status --porcelain -- $arqRelatorio)
& powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $raiz "testes\rodar.ps1") | Out-Null
$codigoTestes = $LASTEXITCODE
$relatorio = Get-Content (Join-Path $raiz $arqRelatorio) -Encoding UTF8 -Raw
# Guarda o relatório junto da versão e devolve o arquivo do repositório como estava
# (os testes só trocam a data), para a pasta continuar limpa. Se ele já tinha
# mudanças antes, não mexe.
Copy-Item (Join-Path $raiz $arqRelatorio) (Join-Path $pastaSaida "testes.md") -Force
if ($relatorioLimpoAntes) { git checkout -q -- $arqRelatorio }
$resumo = [regex]::Match($relatorio, "(\d+) de (\d+) passaram")
if ($codigoTestes -ne 0 -or -not $resumo.Success -or $resumo.Groups[1].Value -ne $resumo.Groups[2].Value) {
    Falhar "os testes não passaram todos ($($resumo.Value)). Veja testes\ultimo-resultado.md."
}
Passo "Testes: $($resumo.Value)"

# 3) O que mudou desde a última versão publicada?
$ultimaTag = git describe --tags --abbrev=0 2>$null
if ($LASTEXITCODE -ne 0) { $ultimaTag = $null }
$intervalo = if ($ultimaTag) { "$ultimaTag..HEAD" } else { "HEAD" }
$commits = @(git log $intervalo --no-merges --pretty=format:"%h|%s" | ForEach-Object {
    $p = $_.Split("|", 2); [pscustomobject]@{ hash = $p[0]; titulo = $p[1] }
})
$prs = @(git log $intervalo --merges --pretty=format:"%s" | ForEach-Object {
    if ($_ -match "Merge pull request #(\d+)") {
        $n = [int]$Matches[1]
        $titulo = & $gh pr view $n --json title --jq .title 2>$null
        [pscustomobject]@{ numero = $n; titulo = "$titulo" }
    }
} | Sort-Object numero)
Passo ("Desde {0}: {1} commits, {2} PRs" -f $(if ($ultimaTag) { $ultimaTag } else { "o começo" }), $commits.Count, $prs.Count)
if ($commits.Count -eq 0) { Falhar "nada mudou desde $ultimaTag; não há o que publicar." }

# 4) O arquivo do download e a "impressão digital" dele (SHA-256).
$exe =Join-Path $pastaSaida "rounded-windows.exe"
Copy-Item (Join-Path $raiz "target\release\rounded-windows.exe") $exe -Force
$hash = (Get-FileHash $exe -Algorithm SHA256).Hash.ToLower()

$versaoCargo = [regex]::Match((Get-Content (Join-Path $raiz "Cargo.toml") -Raw), '(?m)^version\s*=\s*"([^"]+)"').Groups[1].Value
$dados = [ordered]@{
    gerado_em       = (Get-Date -Format "yyyy-MM-dd HH:mm")
    simulacao       = [bool]$Simular
    branch          = $branch
    commit          = (git rev-parse --short HEAD).Trim()
    versao_no_cargo = $versaoCargo
    ultima_tag      = $ultimaTag
    testes          = $resumo.Value
    commits         = $commits
    prs             = $prs
    exe             = [ordered]@{ caminho = $exe; tamanho_kb = [math]::Round((Get-Item $exe).Length / 1KB); sha256 = $hash }
}
$json = Join-Path $pastaSaida "dados.json"
[IO.File]::WriteAllText($json, ($dados | ConvertTo-Json -Depth 5), (New-Object System.Text.UTF8Encoding $false))
Passo "Pronto: $json"
