# Cria uma janela comum (com barra de título) de uma classe escolhida e a
# mantém viva por N segundos. Usada pelos testes para não depender dos apps
# do usuário. Ex.: -Classe UnityWndClass simula um jogo feito em Unity.
param([string]$Classe, [string]$Titulo, [int]$X = 300, [int]$Segundos = 180)
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class Falsa {
  delegate IntPtr WndProc(IntPtr h, uint m, IntPtr w, IntPtr l);
  [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)] struct WNDCLASSEX { public uint cbSize, style; public WndProc proc; public int c1, c2; public IntPtr inst, icon, cursor, brush; public string menu, cls; public IntPtr iconSm; }
  [StructLayout(LayoutKind.Sequential)] struct MSG { public IntPtr h; public uint m; public IntPtr w, l; public uint t; public int x, y; }
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern ushort RegisterClassExW(ref WNDCLASSEX c);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern IntPtr CreateWindowExW(uint ex, string cls, string t, uint st, int x, int y, int w, int h, IntPtr p, IntPtr m, IntPtr i, IntPtr a);
  [DllImport("user32.dll")] static extern IntPtr DefWindowProcW(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] static extern bool PeekMessageW(out MSG m, IntPtr h, uint a, uint b, uint r);
  [DllImport("user32.dll")] static extern bool TranslateMessage(ref MSG m);
  [DllImport("user32.dll")] static extern IntPtr DispatchMessageW(ref MSG m);
  [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("kernel32.dll")] static extern IntPtr GetModuleHandleW(IntPtr n);
  static WndProc proc = DefWindowProcW;
  public static void Rodar(string cls, string titulo, int x, int segundos) {
    var c = new WNDCLASSEX(); c.cbSize = (uint)Marshal.SizeOf(c); c.proc = proc; c.inst = GetModuleHandleW(IntPtr.Zero); c.cls = cls; c.brush = (IntPtr)6;
    RegisterClassExW(ref c);
    IntPtr h = CreateWindowExW(0, cls, titulo, 0x00CF0000 /* WS_OVERLAPPEDWINDOW */, x, 300, 500, 350, IntPtr.Zero, IntPtr.Zero, c.inst, IntPtr.Zero);
    ShowWindow(h, 5); ShowWindow(h, 5); // a 1ª chamada pode ser ignorada (processo iniciado oculto)
    var fim = DateTime.Now.AddSeconds(segundos); MSG m;
    while (DateTime.Now < fim) { while (PeekMessageW(out m, IntPtr.Zero, 0, 0, 1)) { TranslateMessage(ref m); DispatchMessageW(ref m); } System.Threading.Thread.Sleep(10); }
  }
}
"@
[Falsa]::Rodar($Classe, $Titulo, $X, $Segundos)
