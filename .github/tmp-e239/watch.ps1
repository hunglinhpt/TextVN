# Tam: bat luong giao dien dung > 700 ms, ghi minidump de xem ngan xep.
param([string]$Out)
$ErrorActionPreference = 'Continue'
Add-Type @'
using System; using System.Collections.Generic; using System.IO; using System.Runtime.InteropServices; using System.Diagnostics; using System.Threading;
public static class W {
  delegate bool EP(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(EP p, IntPtr l);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", SetLastError=true)] static extern IntPtr SendMessageTimeoutW(IntPtr h, uint m, IntPtr w, IntPtr l, uint f, uint ms, out IntPtr r);
  [DllImport("dbghelp.dll", SetLastError=true)] static extern bool MiniDumpWriteDump(IntPtr p, uint pid, IntPtr f, uint type, IntPtr a, IntPtr b, IntPtr c);
  static long Ms() { return (long)(DateTime.UtcNow - new DateTime(1970,1,1)).TotalMilliseconds % 1000000; }
  static void Log(string s) { lock (L) File.AppendAllText(Dir + "\\watch.log", Ms().ToString("D6") + " " + s + "\n"); }
  static string Dir; static int n;
  static void Dump(uint pid, string tag) {
    try { using (var p = Process.GetProcessById((int)pid)) using (var fs = new FileStream(Dir + "\\" + tag + "-" + p.ProcessName + "-" + pid + ".dmp", FileMode.Create)) {
      bool ok = MiniDumpWriteDump(p.Handle, pid, fs.SafeFileHandle.DangerousGetHandle(), 0x1000 | 0x20, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero);
      Log("dump " + tag + " " + p.ProcessName + " " + pid + " ok=" + ok + " err=" + Marshal.GetLastWin32Error()); } } catch (Exception e) { Log("dump loi " + e.Message); }
  }
  static Dictionary<int,double> Cpu() { var d = new Dictionary<int,double>(); foreach (var p in Process.GetProcesses()) { try { d[p.Id] = p.TotalProcessorTime.TotalMilliseconds; } catch {} } return d; }
  static void Top(Dictionary<int,double> a) { var l = new List<KeyValuePair<double,string>>(); foreach (var p in Process.GetProcesses()) { try { double o; a.TryGetValue(p.Id, out o); double x = p.TotalProcessorTime.TotalMilliseconds - o; if (x > 30) l.Add(new KeyValuePair<double,string>(x, p.ProcessName + ":" + p.Id + "=" + (int)x)); } catch {} } l.Sort((x,y)=>y.Key.CompareTo(x.Key)); var s = ""; for (int i=0;i<l.Count && i<12;i++) s += l[i].Value + " "; Log("cpu " + s); }
  static void Disk() { var b = new byte[4096]; while (true) { var sw = Stopwatch.StartNew(); try { var f = Path.Combine(Path.GetTempPath(), "flush.tmp"); using (var fs = new FileStream(f, FileMode.Create)) { fs.Write(b, 0, b.Length); fs.Flush(true); } } catch {} if (sw.ElapsedMilliseconds > 400) Log("dia flush " + sw.ElapsedMilliseconds + " ms"); Thread.Sleep(300); } }
  static object L = new object();
  public static void Run(string dir) {
    Dir = dir; var dt = new Thread(Disk); dt.IsBackground = true; dt.Start(); var names = new HashSet<string>{"notepad","firefox","chrome","msedge"}; var hung = new Dictionary<uint,long>();
    var cpu = Cpu(); long cpuAt = Environment.TickCount;
    while (true) {
      foreach (var f in Directory.GetFiles(Dir, "want-*")) { uint q; if (uint.TryParse(Path.GetFileName(f).Substring(5), out q)) { n++; Log("ca do, pid " + q); Dump(q, "f" + n + "a"); foreach (var p in Process.GetProcesses()) { var x = p.ProcessName.ToLower(); if (x == "textvn" || x == "ctfmon" || x == "textinputhost") Dump((uint)p.Id, "f" + n + "p"); } } File.Delete(f); }
      var list = new List<KeyValuePair<IntPtr,uint>>(); var seen = new HashSet<uint>();
      EnumWindows((h,l)=>{ if (IsWindowVisible(h)) { uint pid; uint tid = GetWindowThreadProcessId(h, out pid); if (seen.Add(tid)) list.Add(new KeyValuePair<IntPtr,uint>(h,pid)); } return true; }, IntPtr.Zero);
      foreach (var w in list) {
        string nm; try { nm = Process.GetProcessById((int)w.Value).ProcessName.ToLower(); } catch { continue; }
        if (!names.Contains(nm)) continue;
        IntPtr r; long t = Ms(); var sw = Stopwatch.StartNew();
        double age = 0; try { age = (DateTime.Now - Process.GetProcessById((int)w.Value).StartTime).TotalMilliseconds; } catch { continue; }
        if (SendMessageTimeoutW(w.Key, 0, IntPtr.Zero, IntPtr.Zero, 0, age > 6500 || nm == "notepad" ? 700u : 4000u, out r) != IntPtr.Zero) continue;
        if (Marshal.GetLastWin32Error() != 1460) continue;
        if (n >= 14) { continue; }
        n++; Log("STALL " + nm + " " + w.Value + " tu " + t);
        Dump(w.Value, "s" + n + "a");
        var before = Cpu();
        foreach (var p in Process.GetProcesses()) { var q = p.ProcessName.ToLower(); if (q == "textvn" || q == "ctfmon" || q == "textinputhost") Dump((uint)p.Id, "s" + n + "p"); }
        if (nm == "firefox") foreach (var p in Process.GetProcessesByName("firefox")) if (p.Id != w.Value) Dump((uint)p.Id, "s" + n + "c");
        Thread.Sleep(700);
        bool still = SendMessageTimeoutW(w.Key, 0, IntPtr.Zero, IntPtr.Zero, 0, 100, out r) == IntPtr.Zero;
        if (still) Dump(w.Value, "s" + n + "b");
        Top(before);
        while (sw.ElapsedMilliseconds < 20000 && SendMessageTimeoutW(w.Key, 0, IntPtr.Zero, IntPtr.Zero, 0, 200, out r) == IntPtr.Zero && Marshal.GetLastWin32Error() == 1460) {}
        Log("het dung " + nm + " " + w.Value + " sau " + sw.ElapsedMilliseconds + " ms");
      }
      Thread.Sleep(40);
    }
  }
}
'@
[W]::Run($Out)
