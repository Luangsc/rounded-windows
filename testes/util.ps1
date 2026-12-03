# Ferramentas comuns dos testes: ler o estado das janelas, abrir janelas
# falsas, iniciar/fechar o programa e registrar PASSOU/FALHOU.

Add-Type @"
using System; using System.Runtime.InteropServices;
public static class W {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int l, t, r, b; }
  public delegate bool EnumProc(IntPtr h, IntPtr p);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc f, IntPtr p);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowW(string c, string t);
  [DllImport("user32.dll")] public static extern int GetWindowRgnBox(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h, int x, int y, int w, int hh, bool rp);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("user32.dll")] public static extern int SetWindowRgn(IntPtr h, IntPtr r, bool redraw);
  [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr GetPropW(IntPtr h, string n);
  public static bool Etiqueta(IntPtr h) { return GetPropW(h, "RoundedWindows.Arredondada") != IntPtr.Zero; }
  public static int Etiquetas() { int n = 0; EnumWindows((h, p) => { if (Etiqueta(h)) n++; return true; }, IntPtr.Zero); return n; }
  public static bool TemRecorte(IntPtr h) { RECT r; return GetWindowRgnBox(h, out r) != 0; }
  public static RECT Recorte(IntPtr h) { RECT r; GetWindowRgnBox(h, out r); return r; }
  public static RECT Janela(IntPtr h) { RECT r; GetWindowRect(h, out r); return r; }
}
"@
[W]::SetProcessDPIAware() | Out-Null

$script:Resultados = New-Object System.Collections.ArrayList

function Registrar([int]$Numero, [string]$Cenario, [bool]$Ok, [string]$Detalhe) {
    $veredito = if ($Ok) { "PASSOU" } else { "FALHOU" }
    [void]$script:Resultados.Add([pscustomobject]@{ N = $Numero; Cenario = $Cenario; Resultado = $veredito; Detalhe = $Detalhe })
    $cor = if ($Ok) { "Green" } else { "Red" }
    Write-Host ("{0,2}. [{1}] {2} -> {3}" -f $Numero, $veredito, $Cenario, $Detalhe) -ForegroundColor $cor
}

# Texto curto com o estado de uma janela (para o detalhe dos resultados).
function Estado([IntPtr]$h) {
    $j = [W]::Janela($h)
    $tam = "{0}x{1}" -f ($j.r - $j.l), ($j.b - $j.t)
    if ([W]::TemRecorte($h)) {
        $r = [W]::Recorte($h)
        $rec = "{0},{1} até {2},{3}" -f $r.l, $r.t, $r.r, $r.b
    } else { $rec = "nenhum" }
    $et = if ([W]::Etiqueta($h)) { "sim" } else { "não" }
    "janela $tam, recorte $rec, etiqueta $et"
}

# O recorte é nosso e fica dentro da janela (corta as bordas invisíveis)?
function Arredondada-Certo([IntPtr]$h) {
    if (-not ([W]::TemRecorte($h) -and [W]::Etiqueta($h))) { return $false }
    $j = [W]::Janela($h); $r = [W]::Recorte($h)
    $w = $j.r - $j.l; $a = $j.b - $j.t
    ($r.l -gt 0) -and ($r.t -gt 0) -and ($r.r -lt $w) -and ($r.b -lt $a) -and ($r.r -gt $w - 20) -and ($r.b -gt $a - 20)
}

function Normal([IntPtr]$h) { -not [W]::TemRecorte($h) -and -not [W]::Etiqueta($h) }

# Abre uma janela falsa em outro processo e espera ela aparecer.
function Abrir-JanelaFalsa([string]$Classe, [string]$Titulo, [int]$X) {
    $script_ = Join-Path $PSScriptRoot "janela_falsa.ps1"
    $proc = Start-Process powershell -PassThru -WindowStyle Hidden -ArgumentList @(
        "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", "`"$script_`"",
        "-Classe", $Classe, "-Titulo", "`"$Titulo`"", "-X", $X)
    $limite = (Get-Date).AddSeconds(15)
    do { Start-Sleep -Milliseconds 200; $h = [W]::FindWindowW($Classe, $Titulo) } while ($h -eq [IntPtr]::Zero -and (Get-Date) -lt $limite)
    if ($h -eq [IntPtr]::Zero) { throw "A janela falsa '$Titulo' não apareceu." }
    Start-Sleep -Milliseconds 300
    [pscustomobject]@{ Proc = $proc; Hwnd = $h }
}

function Iniciar-Programa([string[]]$Argumentos = @()) {
    $psi = New-Object System.Diagnostics.ProcessStartInfo $script:Exe
    $psi.Arguments = $Argumentos -join " "
    $psi.UseShellExecute = $false
    # As mensagens do programa são descartadas para não misturar com os resultados.
    $psi.RedirectStandardOutput = $true
    $p = [System.Diagnostics.Process]::Start($psi)
    $null = $p.StandardOutput.ReadToEndAsync()
    $p
}

# Pede para a cópia que está rodando sair (como o menu "Sair").
function Pedir-Saida([string]$Caminho = $script:Exe) {
    $psi = New-Object System.Diagnostics.ProcessStartInfo $Caminho, "--sair"
    $psi.UseShellExecute = $false; $psi.RedirectStandardOutput = $true
    $p = [System.Diagnostics.Process]::Start($psi); $null = $p.StandardOutput.ReadToEnd(); $p.WaitForExit()
}

# Milissegundos de CPU que o processo gastou durante $Segundos.
function Cpu-Em([System.Diagnostics.Process]$p, [int]$Segundos) {
    $p.Refresh(); $antes = $p.TotalProcessorTime.TotalMilliseconds
    Start-Sleep -Seconds $Segundos
    $p.Refresh(); [math]::Round($p.TotalProcessorTime.TotalMilliseconds - $antes)
}
