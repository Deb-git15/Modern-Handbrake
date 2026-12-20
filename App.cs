using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Security.AccessControl;
using System.Security.Principal;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Text.RegularExpressions;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.WinForms;
using Microsoft.Win32;

// Okno zobrazí app.html a na její žádost spouští HandBrakeCLI.exe. Nastavení kodeků se skládá v app.html.
class App : Form
{
    const string Page = "https://app.hbm/", Pictures = "https://img.hbm/";
    static readonly string[] VideoExt = ".mp4 .m4v .mov .mkv .webm .avi .wmv .flv .ts .m2ts .mts .mpg .mpeg .vob .ogv .3gp .mxf .divx .asf".Split(' ');
    static readonly string AppData = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "HandBrakeModern");
    static readonly string TempRoot = Path.Combine(Path.GetTempPath(), "HandBrakeModern"), Temp = Path.Combine(TempRoot, Environment.ProcessId.ToString());

    readonly WebView2 web = new() { Dock = DockStyle.Fill };
    readonly HashSet<Process> running = [];
    readonly HashSet<Process> samples = [];
    Process encode;
    bool stopped;

    [STAThread]
    static void Main()
    {
        ApplicationConfiguration.Initialize();
        Application.Run(new App());
    }

    App()
    {
        Text = "HandBrake Modern";
        Icon = Icon.ExtractAssociatedIcon(Environment.ProcessPath);
        ClientSize = new Size(LogicalToDeviceUnits(1280), LogicalToDeviceUnits(800));
        MinimumSize = new Size(LogicalToDeviceUnits(420), LogicalToDeviceUnits(480));
        StartPosition = FormStartPosition.CenterScreen;
        Controls.Add(web);
        Load += async (_, _) =>
        {
            try { await Start(); }
            catch (Exception e) { MessageBox.Show(this, e.Message, Text, MessageBoxButtons.OK, MessageBoxIcon.Error); Close(); }
        };
        FormClosing += (_, e) =>
        {
            if (encode != null && e.CloseReason == CloseReason.UserClosing
                && MessageBox.Show(this, "Video se ještě kóduje. Opravdu zavřít? Rozdělaný soubor se smaže.", Text, MessageBoxButtons.YesNo, MessageBoxIcon.Question) != DialogResult.Yes) { e.Cancel = true; return; }
            stopped = true;
            foreach (var p in running.ToArray()) Kill(p);
            if (partial != null) TryDelete(partial);
            TryDelete(Temp);
        };
    }

    async Task Start()
    {
        // složky po předchozím běhu, který skončil pádem
        if (Directory.Exists(TempRoot))
            foreach (var d in Directory.GetDirectories(TempRoot))
                if (!int.TryParse(Path.GetFileName(d), out var pid) || !Process.GetProcesses().Any(p => p.Id == pid)) TryDelete(d);
        Directory.CreateDirectory(Temp);

        await web.EnsureCoreWebView2Async(await CoreWebView2Environment.CreateAsync(null, AppData));
        var core = web.CoreWebView2;
        core.SetVirtualHostNameToFolderMapping("app.hbm", AppContext.BaseDirectory, CoreWebView2HostResourceAccessKind.Deny);
        core.SetVirtualHostNameToFolderMapping("img.hbm", Temp, CoreWebView2HostResourceAccessKind.DenyCors);
        core.Settings.AreBrowserAcceleratorKeysEnabled = false; // F5 by smazalo frontu
        core.Settings.AreDefaultContextMenusEnabled = false;
        core.Settings.IsStatusBarEnabled = false;
        core.NavigationStarting += (_, e) => { if (!e.Uri.StartsWith(Page)) e.Cancel = true; };
        core.NewWindowRequested += (_, e) => { e.Handled = true; if (e.Uri.StartsWith("https://")) Open(e.Uri); };
        core.WebMessageReceived += OnMessage;
        core.Navigate(Page + "app.html");
    }

    async void OnMessage(object sender, CoreWebView2WebMessageReceivedEventArgs e)
    {
        var m = JsonNode.Parse(e.WebMessageAsJson);
        var reply = new JsonObject { ["id"] = (int)m["id"] };
        try
        {
            reply["data"] = (string)m["cmd"] switch
            {
                "hello" => await Hello(),
                "files" => PickFiles(),
                "folder" => PickFolder() is { } d ? Videos([d]) : null,
                "disc" => PickDisc(),
                "dir" => PickFolder((string)m["dir"]),
                "drop" => Videos(e.AdditionalObjects.OfType<CoreWebView2File>().Select(f => f.Path)),
                "scan" => await Scan((string)m["path"]),
                "sample" => await Sample(m),
                "clip" => await Clip(m),
                "encode" => await Encode(m),
                "pause" => Pause((bool)m["on"]),
                "stop" => await Stop(),
                "show" => Show((string)m["path"]),
                "dark" => Dark((bool)m["on"]),
                var c => throw new InvalidOperationException("Neznámý příkaz " + c),
            };
        }
        catch (Exception x) { reply["error"] = x.Message; }
        if (!IsDisposed && web.CoreWebView2 != null) web.CoreWebView2.PostWebMessageAsJson(reply.ToJsonString());
    }

    // ---------- počítač ----------
    async Task<JsonNode> Hello()
    {
        var help = new StringBuilder();
        await Engine(["--help"], l => help.AppendLine(l));
        var list = Regex.Match(help.ToString(), @"Select video encoder:(.*?)--encoder-preset", RegexOptions.Singleline).Groups[1].Value;
        using var cpu = Registry.LocalMachine.OpenSubKey(@"HARDWARE\DESCRIPTION\System\CentralProcessor\0");
        using var video = Registry.LocalMachine.OpenSubKey(@"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}");
        var gpus = new JsonArray();
        foreach (var k in video?.GetSubKeyNames().Where(n => n.All(char.IsDigit)) ?? [])
            using (var g = video.OpenSubKey(k))
                if (g?.GetValue("DriverDesc") is string name) gpus.Add(name);
        return new JsonObject
        {
            ["encoders"] = Strings(list.Split((char[])null, StringSplitOptions.RemoveEmptyEntries)),
            ["cpu"] = ((string)cpu?.GetValue("ProcessorNameString"))?.Trim(),
            ["gpus"] = gpus,
            ["dir"] = Environment.GetFolderPath(Environment.SpecialFolder.MyVideos) + "\\",
        };
    }

    JsonNode Dark(bool on)
    {
        int v = on ? 1 : 0;
        DwmSetWindowAttribute(Handle, 20, ref v, sizeof(int));
        return null;
    }

    // ---------- výběr souborů ----------
    JsonNode PickFiles()
    {
        using var d = new OpenFileDialog { Multiselect = true, Filter = "Videa|*" + string.Join(";*", VideoExt) + "|Všechny soubory|*.*" };
        return d.ShowDialog(this) == DialogResult.OK ? Strings(d.FileNames) : null;
    }

    string PickFolder(string start = null)
    {
        using var d = new FolderBrowserDialog { UseDescriptionForTitle = true, Description = "Vybrat složku", InitialDirectory = start ?? "" };
        return d.ShowDialog(this) == DialogResult.OK ? d.SelectedPath : null;
    }

    JsonNode PickDisc()
    {
        var discs = DriveInfo.GetDrives().Where(d => d.DriveType == DriveType.CDRom && d.IsReady).Select(d => d.Name).ToArray();
        var path = discs.Length == 1 ? discs[0] : PickFolder();
        return path == null ? null : Strings([path]);
    }

    static JsonArray Videos(IEnumerable<string> paths) => Strings(paths.SelectMany<string, string>(p =>
        !Directory.Exists(p) ? [p]
        : IsDisc(p) ? [p]
        : Directory.EnumerateFiles(p).Where(f => VideoExt.Contains(Path.GetExtension(f).ToLowerInvariant())).Order()));

    static bool IsDisc(string p) => Path.GetFileName(p.TrimEnd('\\')).ToUpperInvariant() is "VIDEO_TS" or "BDMV"
        || Directory.Exists(Path.Combine(p, "VIDEO_TS")) || Directory.Exists(Path.Combine(p, "BDMV"));

    // ---------- motor ----------
    // Spustí HandBrakeCLI. Výstup chodí po řádcích, při chybě vrátí kód a konec protokolu.
    async Task<(int code, string log)> Engine(IEnumerable<string> args, Action<string> line = null, string temp = null, Action<Process> started = null)
    {
        var info = new ProcessStartInfo(Path.Combine(AppContext.BaseDirectory, "HandBrakeCLI.exe"), args)
        {
            CreateNoWindow = true, RedirectStandardOutput = true, RedirectStandardError = true,
            StandardOutputEncoding = Encoding.UTF8, StandardErrorEncoding = Encoding.UTF8,
        };
        if (temp != null) info.Environment["TEMP"] = info.Environment["TMP"] = temp;
        using var p = Process.Start(info);
        running.Add(p);
        started?.Invoke(p);
        try { p.PriorityClass = ProcessPriorityClass.BelowNormal; } catch { } // ať jde počítač při kódování používat
        var log = new Queue<string>();
        bool badFilter = false;
        async Task Read(StreamReader r, Action<string> use) { while (await r.ReadLineAsync() is { } l) use(l); }
        await Task.WhenAll(
            Read(p.StandardOutput, l => line?.Invoke(l)),
            Read(p.StandardError, l =>
            {
                if (l.Contains("avfilter_graph_parse2 failed")) badFilter = true;
                log.Enqueue(l); if (log.Count > 40) log.Dequeue();
            }));
        await p.WaitForExitAsync();
        running.Remove(p);
        return (badFilter ? -1 : p.ExitCode, string.Join("\n", log)); // nefunkční filtr motor jen zapíše a kóduje dál bez něj
    }

    // Motor píše bloky „Název: {“ až „}“ na začátku řádku.
    static Action<string> Blocks(Action<string, string> use)
    {
        string name = null; var sb = new StringBuilder();
        return l =>
        {
            if (name == null) { if (l.EndsWith(": {")) { name = l[..^3]; sb.Clear().Append('{'); } return; }
            sb.Append(l);
            if (l == "}") { use(name, sb.ToString()); name = null; }
        };
    }

    async Task<JsonNode> Scan(string path, int previews = 30, Action<Process> started = null)
    {
        var dir = Directory.CreateDirectory(Path.Combine(Temp, Guid.NewGuid().ToString("N")));
        // motor po skončení náhledy smaže, zákaz mazání ve složce mu v tom zabrání
        var keep = new FileSystemAccessRule(WindowsIdentity.GetCurrent().User, FileSystemRights.Delete | FileSystemRights.DeleteSubdirectoriesAndFiles,
            InheritanceFlags.ContainerInherit | InheritanceFlags.ObjectInherit, PropagationFlags.InheritOnly, AccessControlType.Deny);
        var acl = dir.GetAccessControl();
        acl.AddAccessRule(keep); dir.SetAccessControl(acl);
        JsonNode titles = null;
        try { await Engine(["--json", "--scan", "-t", "0", "--previews", previews + ":1", "-i", path], Blocks((n, j) => { if (n == "JSON Title Set") titles = JsonNode.Parse(j); }), dir.FullName, started); }
        finally { acl = dir.GetAccessControl(); acl.RemoveAccessRule(keep); dir.SetAccessControl(acl); }
        if (titles?["TitleList"] is not JsonArray { Count: > 0 }) { TryDelete(dir.FullName); throw new InvalidDataException("Soubor nejde otevřít jako video"); }
        var pics = dir.GetDirectories().FirstOrDefault();
        return new JsonObject
        {
            ["titles"] = titles["TitleList"].DeepClone(), ["main"] = titles["MainFeature"]?.DeepClone(), ["path"] = path,
            ["size"] = File.Exists(path) ? new FileInfo(path).Length : 0,
            ["pics"] = pics == null ? null : $"{Pictures}{dir.Name}/{pics.Name}/0_", ["count"] = previews,
        };
    }

    static List<string> Args(JsonNode m, string output) =>
        ["--json", "-i", (string)m["path"], "-t", m["title"].ToString(), "-o", output, .. m["args"].AsArray().Select(a => (string)a)];

    // jeden snímek po použití filtrů: zakóduje vteřinu a vezme z ní obrázek
    async Task<JsonNode> Sample(JsonNode m)
    {
        if ((bool)m["first"]) foreach (var p in samples.ToArray()) Kill(p); // starší náhled už nikdo nechce
        var file = Path.Combine(Temp, Guid.NewGuid().ToString("N") + ".mkv");
        Process mine = null;
        void Mine(Process p) { samples.Remove(mine); samples.Add(mine = p); }
        try
        {
            var (code, log) = await Engine(Args(m, file), null, null, Mine);
            if (code != 0 || !File.Exists(file)) throw new InvalidOperationException(Reason(log));
            return (string)(await Scan(file, 1, Mine))["pics"] + "1_0.jpg";
        }
        finally { samples.Remove(mine); TryDelete(file); }
    }

    async Task<JsonNode> Clip(JsonNode m)
    {
        var file = Path.Combine(Temp, $"ukazka-{DateTime.Now:HHmmss}.{(string)m["ext"]}");
        var (code, log) = await Engine(Args(m, file));
        if (code != 0 || !File.Exists(file)) throw new InvalidOperationException(Reason(log));
        Open(file);
        return null;
    }

    string partial;
    async Task<JsonNode> Encode(JsonNode m)
    {
        if (encode != null) throw new InvalidOperationException("Jedno video se už kóduje");
        var want = Path.GetFullPath((string)m["out"]);
        var dir = Path.GetDirectoryName(want);
        try { Directory.CreateDirectory(dir); }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException) { throw new IOException("Do složky nejde ukládat: " + dir); }
        var (name, ext) = (Path.GetFileNameWithoutExtension(want), Path.GetExtension(want));
        string Free() { var f = want; for (int i = 2; File.Exists(f); i++) f = Path.Combine(dir, $"{name} ({i}){ext}"); return f; } // nikdy nepřepsat existující soubor
        partial = Path.Combine(dir, $"{name}.{Guid.NewGuid().ToString("N")[..6]}.cast{ext}");
        stopped = false;
        int error = 0;
        try
        {
            SetThreadExecutionState(0x80000001); // počítač během kódování neusne
            var (code, log) = await Engine(Args(m, partial), Blocks((n, j) =>
            {
                if (n != "Progress") return;
                var s = JsonNode.Parse(j);
                if (s["Working"] is { } w) web.CoreWebView2?.PostWebMessageAsJson(new JsonObject { ["progress"] = w.DeepClone() }.ToJsonString());
                if (s["WorkDone"] is { } d) error = (int)d["Error"];
            }), null, p => encode = p);
            if (stopped) return new JsonObject { ["stopped"] = true };
            if (code != 0 || error != 0 || !File.Exists(partial)) throw new InvalidOperationException(Reason(log));
            var final = Free();
            File.Move(partial, final);
            return new JsonObject { ["out"] = final, ["size"] = new FileInfo(final).Length };
        }
        finally { encode = null; SetThreadExecutionState(0x80000000); TryDelete(partial); partial = null; ended?.TrySetResult(); }
    }

    TaskCompletionSource ended;
    async Task<JsonNode> Stop()
    {
        if (encode == null) return null;
        stopped = true; ended = new();
        Kill(encode);
        await ended.Task;
        return null;
    }

    JsonNode Pause(bool on)
    {
        if (encode != null) _ = on ? NtSuspendProcess(encode.Handle) : NtResumeProcess(encode.Handle);
        return null;
    }

    // ---------- drobnosti ----------
    static string Reason(string log) => log.Contains("No space left") ? "Na disku není dost místa"
        : log.Split('\n').LastOrDefault(l => Regex.IsMatch(l, "error|invalid|fail|unsupported", RegexOptions.IgnoreCase)) is { } l ? Regex.Replace(l, @"^\[[\d:]+\]\s*", "") : "Motor skončil s chybou";
    static JsonNode Show(string path) { if (File.Exists(path)) Process.Start("explorer.exe", $"/select,\"{path}\""); return null; }
    static void Open(string what) => Process.Start(new ProcessStartInfo(what) { UseShellExecute = true });
    static void Kill(Process p) { try { p.Kill(); p.WaitForExit(5000); } catch (Exception e) when (e is InvalidOperationException or System.ComponentModel.Win32Exception) { } } // už skončil sám
    static void TryDelete(string path) { try { if (Directory.Exists(path)) Directory.Delete(path, true); else File.Delete(path); } catch (Exception e) when (e is IOException or UnauthorizedAccessException) { } }
    static JsonArray Strings(IEnumerable<string> items) => new([.. items.Select(i => (JsonNode)i)]);

    [DllImport("ntdll.dll")] static extern int NtSuspendProcess(nint process);
    [DllImport("ntdll.dll")] static extern int NtResumeProcess(nint process);
    [DllImport("kernel32.dll")] static extern uint SetThreadExecutionState(uint flags);
    [DllImport("dwmapi.dll")] static extern int DwmSetWindowAttribute(nint window, int attribute, ref int value, int size);
}
