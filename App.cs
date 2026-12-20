using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Security.AccessControl;
using System.Security.Cryptography;
using System.Security.Principal;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Text.RegularExpressions;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.WinForms;
using Microsoft.Win32;

// The window shows app.html and runs HandBrakeCLI.exe at its request. Codec settings are put together in app.html.
// Linux is planned: decisions and texts belong in app.html, here is only what the system has to do (window, file dialogs, tray icon, notifications).
class App : Form
{
    const string Page = "https://app.hbm/", Pictures = "https://img.hbm/";
    static readonly string[] VideoExt = ".mp4 .m4v .mov .mkv .webm .avi .wmv .flv .ts .m2ts .mts .mpg .mpeg .vob .ogv .3gp .mxf .divx .asf".Split(' ');
    // the portable version has a Data folder next to the program and keeps its settings and log there
    static readonly string Portable = Path.Combine(AppContext.BaseDirectory, "Data");
    static readonly string AppData = Directory.Exists(Portable) ? Portable : Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "HandBrakeModern");
    static readonly string TempRoot = Path.Combine(Path.GetTempPath(), "HandBrakeModern"), Temp = Path.Combine(TempRoot, Environment.ProcessId.ToString());

    readonly WebView2 web = new() { Dock = DockStyle.Fill };
    readonly HashSet<Process> running = [];
    readonly HashSet<Process> samples = [];
    sealed class Run { public Process Engine; public string Partial; public bool Stopped; public readonly TaskCompletionSource Ended = new(); }
    readonly Dictionary<int, Run> encodes = [];

    [STAThread]
    static void Main()
    {
        ApplicationConfiguration.Initialize();
        // a second launch only shows the window already running, even when hidden in the background
        using var show = new EventWaitHandle(false, EventResetMode.AutoReset,
            "HandBrakeModern-" + Convert.ToHexString(SHA256.HashData(Encoding.UTF8.GetBytes(AppContext.BaseDirectory.ToLowerInvariant()))), out var first);
        if (!first) { AllowSetForegroundWindow(-1); show.Set(); return; }
        var app = new App();
        ThreadPool.RegisterWaitForSingleObject(show, (_, _) => { if (app.IsHandleCreated) app.BeginInvoke(app.Reveal); }, null, -1, false);
        Application.Run(app);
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
            if (!quitting && e.CloseReason is CloseReason.UserClosing or CloseReason.TaskManagerClosing && web.CoreWebView2 != null) { e.Cancel = true; AskPage(false); return; }
            tray.Dispose();
            Log(encodes.Count > 0 ? "Konec, nedokončená kódování: " + encodes.Count : "Konec");
            foreach (var r in encodes.Values) r.Stopped = true;
            foreach (var p in running.ToArray()) Kill(p);
            foreach (var r in encodes.Values) TryDelete(r.Partial);
            TryDelete(Temp);
        };
        tray.Text = Text; tray.Icon = Icon;
        tray.MouseClick += (_, e) => { if (e.Button == MouseButtons.Left) Reveal(); };
        tray.BalloonTipClicked += (_, _) => Reveal();
        tray.BalloonTipClosed += (_, _) => tray.Visible = !Visible;
        Activated += (_, _) => tray.Visible = false;
        tray.ContextMenuStrip = new();
        tray.ContextMenuStrip.Items.Add("", null, (_, _) => Reveal());
        tray.ContextMenuStrip.Items.Add("", null, (_, _) => AskPage(true));
        Lang(false);
    }

    // the page decides the language, here are only the texts shown by Windows itself
    bool en;
    string T(string cs, string english) => en ? english : cs;
    JsonNode Lang(bool english)
    {
        en = english;
        tray.ContextMenuStrip.Items[0].Text = T("Otevřít", "Open");
        tray.ContextMenuStrip.Items[1].Text = T("Ukončit", "Quit");
        return null;
    }

    // ---------- closing, background and notifications ----------
    readonly NotifyIcon tray = new();
    bool quitting, told;

    // The page decides about closing. If it does not answer, the window can be closed without it.
    async void AskPage(bool force)
    {
        string answer = null;
        try
        {
            var ask = web.CoreWebView2.ExecuteScriptAsync($"closeAsked({(force ? "true" : "false")})");
            if (await Task.WhenAny(ask, Task.Delay(3000)) == ask) answer = await ask;
        }
        catch (Exception e) when (e is COMException or InvalidOperationException) { }
        if (quitting) return;
        if (answer == "\"hide\"") Background();
        else if (answer == "\"ask\"") Reveal();
        else if (answer == "\"quit\"" || encodes.Count == 0
            || MessageBox.Show(this, T("Video se ještě kóduje. Opravdu zavřít? Rozdělaný soubor se smaže.", "A video is still encoding. Close anyway? The unfinished file will be deleted."), Text, MessageBoxButtons.YesNo, MessageBoxIcon.Question) == DialogResult.Yes) Quit();
    }

    void Quit() { quitting = true; Close(); }
    JsonNode Later(Action what) { BeginInvoke(what); return null; } // only after answering the page

    void Background()
    {
        Hide();
        tray.Visible = true;
        if (told) return;
        told = true;
        tray.ShowBalloonTip(5000, T("HandBrake Modern běží dál na pozadí", "HandBrake Modern is still running"), T("Otevřeš ho ikonou vedle hodin, pravým tlačítkem ho ukončíš.", "Open it from the icon next to the clock, right-click to quit."), ToolTipIcon.None);
    }

    void Reveal()
    {
        Show();
        if (WindowState == FormWindowState.Minimized) ShowWindow(Handle, 9); // also restores a maximised window
        Activate();
        tray.Visible = false;
    }

    JsonNode Notify(string title, string text)
    {
        if (ActiveForm != null) return null; // the window is visible, the message inside is enough
        tray.Visible = true;
        tray.ShowBalloonTip(5000, title, text, ToolTipIcon.None);
        return null;
    }

    async Task Start()
    {
        StartLog();
        // folders left by a previous run that crashed
        if (Directory.Exists(TempRoot))
            foreach (var d in Directory.GetDirectories(TempRoot))
                if (!int.TryParse(Path.GetFileName(d), out var pid) || !Process.GetProcesses().Any(p => p.Id == pid)) { Unlock(d); TryDelete(d); }
        Directory.CreateDirectory(Temp);

        await web.EnsureCoreWebView2Async(await CoreWebView2Environment.CreateAsync(null, AppData));
        var core = web.CoreWebView2;
        core.SetVirtualHostNameToFolderMapping("app.hbm", AppContext.BaseDirectory, CoreWebView2HostResourceAccessKind.Deny);
        core.SetVirtualHostNameToFolderMapping("img.hbm", Temp, CoreWebView2HostResourceAccessKind.DenyCors);
        core.Settings.AreBrowserAcceleratorKeysEnabled = false; // F5 would wipe the queue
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
            // a dialog opened inside this event would hold back all other messages, so the queue would not go on
            if ((string)m["cmd"] is "files" or "folder" or "disc" or "dir") await Task.Yield();
            reply["data"] = (string)m["cmd"] switch
            {
                "hello" => await Hello(),
                "files" => PickFiles(),
                "folder" => PickFolder() is { } d ? Videos([d]) : null,
                "disc" => PickDisc(),
                "dir" => PickFolder((string)m["dir"]),
                "drop" => Videos(e.AdditionalObjects.OfType<CoreWebView2File>().Select(f => f.Path)),
                "scan" => await Scan((string)m["path"], m["few"] != null && File.Exists((string)m["path"]) ? 10 : 30),
                "sample" => await Sample(m),
                "clip" => await Clip(m),
                "encode" => await Encode(m),
                "pause" => Pause((bool)m["on"]),
                "stop" => await Stop((int)m["run"]),
                "show" => Show((string)m["path"]),
                "dark" => Dark((bool)m["on"]),
                "lang" => Lang((bool)m["en"]),
                "log" => Log((string)m["text"]),
                "logfile" => LogFile((string)m["do"]),
                "notify" => Notify((string)m["title"], (string)m["text"]),
                "quit" => Later(Quit),
                var c => throw new InvalidOperationException("Neznámý příkaz " + c),
            };
        }
        catch (Exception x)
        {
            reply["error"] = x.Message;
            if ((string)m["cmd"] != "logfile") Log($"CHYBA {(string)m["cmd"]} {Path.GetFileName((string)m["path"])}: {x.Message}");
        }
        if (!IsDisposed && web.CoreWebView2 != null) web.CoreWebView2.PostWebMessageAsJson(reply.ToJsonString());
    }

    // ---------- log ----------
    static readonly string LogPath = Path.Combine(AppData, "log.txt");

    static JsonNode Log(string text)
    {
        // the user name in paths does not belong in the log, which may be shared
        try { File.AppendAllText(LogPath, $"{DateTime.Now:yyyy-MM-dd HH:mm:ss}  {text.Replace(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), "~", StringComparison.OrdinalIgnoreCase)}\r\n"); }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException) { } // the log must never stop anything
        return null;
    }

    static void StartLog()
    {
        Directory.CreateDirectory(AppData);
        try { if (new FileInfo(LogPath) is { Exists: true, Length: > 1_000_000 }) File.WriteAllLines(LogPath, File.ReadLines(LogPath).TakeLast(2000).ToArray()); } // so it does not grow forever
        catch (Exception e) when (e is IOException or UnauthorizedAccessException) { }
        Log($"--- Start, verze {Application.ProductVersion}, {RuntimeInformation.OSDescription}");
    }

    static JsonNode LogFile(string what)
    {
        if (!File.Exists(LogPath)) throw new FileNotFoundException("Log je prázdný");
        if (what == "open") Open(LogPath); else if (what == "find") Show(LogPath); else File.Delete(LogPath);
        return null;
    }

    // ---------- computer ----------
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
        Log($"Procesor: {((string)cpu?.GetValue("ProcessorNameString"))?.Trim()} | grafika: {string.Join(", ", gpus)}");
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

    // ---------- file dialogs ----------
    JsonNode PickFiles()
    {
        using var d = new OpenFileDialog { Multiselect = true, Filter = T("Videa", "Videos") + "|*" + string.Join(";*", VideoExt) + "|" + T("Všechny soubory", "All files") + "|*.*" };
        return d.ShowDialog(this) == DialogResult.OK ? Strings(d.FileNames) : null;
    }

    string PickFolder(string start = null)
    {
        using var d = new FolderBrowserDialog { UseDescriptionForTitle = true, Description = T("Vybrat složku", "Choose folder"), InitialDirectory = start ?? "" };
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

    // ---------- engine ----------
    // Runs HandBrakeCLI. Output arrives line by line; on failure returns the code and the end of the log.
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
        try { p.PriorityClass = ProcessPriorityClass.BelowNormal; } catch { } // so the computer stays usable while encoding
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
        return (badFilter ? -1 : p.ExitCode, string.Join("\n", log)); // the engine only logs a broken filter and carries on without it
    }

    // The engine writes blocks from "Name: {" to "}" at the start of a line.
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

    async Task<JsonNode> Scan(string path, int previews)
    {
        var dir = Directory.CreateDirectory(Path.Combine(Temp, Guid.NewGuid().ToString("N")));
        // the engine deletes its previews when it finishes, denying deletion in the folder prevents that
        var keep = new FileSystemAccessRule(WindowsIdentity.GetCurrent().User, FileSystemRights.Delete | FileSystemRights.DeleteSubdirectoriesAndFiles,
            InheritanceFlags.ContainerInherit | InheritanceFlags.ObjectInherit, PropagationFlags.InheritOnly, AccessControlType.Deny);
        var acl = dir.GetAccessControl();
        acl.AddAccessRule(keep); dir.SetAccessControl(acl);
        JsonNode titles = null;
        try { await Engine(["--json", "--scan", "-t", "0", "--previews", previews + ":1", "-i", path], Blocks((n, j) => { if (n == "JSON Title Set") titles = JsonNode.Parse(j); }), dir.FullName); }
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

    // one frame after filtering: encodes a tenth of a second and the window shows a frame from it
    async Task<JsonNode> Sample(JsonNode m)
    {
        if ((bool)m["first"]) foreach (var p in samples.ToArray()) { samples.Remove(p); Kill(p); } // nobody wants the older preview any more
        var name = Guid.NewGuid().ToString("N") + ".mp4";
        var file = Path.Combine(Temp, name);
        Process mine = null;
        try
        {
            var (code, log) = await Engine(Args(m, file), null, null, p => samples.Add(mine = p));
            if (!samples.Contains(mine)) { TryDelete(file); return null; }
            if (code != 0 || !File.Exists(file)) { TryDelete(file); throw Fail(log); }
            return $"{Pictures}{name}#t=0.05";
        }
        finally { samples.Remove(mine); }
    }

    async Task<JsonNode> Clip(JsonNode m)
    {
        var file = Path.Combine(Temp, $"ukazka-{DateTime.Now:HHmmss}.{(string)m["ext"]}");
        var (code, log) = await Engine(Args(m, file));
        if (code != 0 || !File.Exists(file)) throw Fail(log);
        Open(file);
        return null;
    }

    async Task<JsonNode> Encode(JsonNode m)
    {
        int id = (int)m["run"];
        var want = Path.GetFullPath((string)m["out"]);
        var dir = Path.GetDirectoryName(want);
        try { Directory.CreateDirectory(dir); }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException) { throw new IOException("Do složky nejde ukládat: " + dir); }
        var (name, ext) = (Path.GetFileNameWithoutExtension(want), Path.GetExtension(want));
        string Free() { var f = want; for (int i = 2; File.Exists(f); i++) f = Path.Combine(dir, $"{name} ({i}){ext}"); return f; } // never overwrite an existing file
        var partial = Path.Combine(dir, $"{name}.{Guid.NewGuid().ToString("N")[..6]}.cast{ext}");
        var run = encodes[id] = new Run { Partial = partial };
        int error = 0;
        try
        {
            SetThreadExecutionState(0x80000001); // the computer does not sleep while encoding
            var (code, log) = await Engine(Args(m, partial), Blocks((n, j) =>
            {
                if (n != "Progress") return;
                var s = JsonNode.Parse(j);
                if (s["Working"] is { } w) web.CoreWebView2?.PostWebMessageAsJson(new JsonObject { ["run"] = id, ["progress"] = w.DeepClone() }.ToJsonString());
                if (s["WorkDone"] is { } d) error = (int)d["Error"];
            }), null, p => run.Engine = p);
            run.Engine = null;
            if (run.Stopped) return new JsonObject { ["stopped"] = true };
            if (code != 0 || error != 0 || !File.Exists(partial)) throw Fail(log);
            var final = Free();
            // an antivirus may hold the finished file for a while; if it cannot be renamed it keeps its temporary name, so the work is not lost
            for (int i = 0; ; i++)
                try { File.Move(partial, final); break; }
                catch (Exception e) when (e is IOException or UnauthorizedAccessException)
                {
                    if (run.Stopped) return new JsonObject { ["stopped"] = true };
                    if (i == 10) { Log($"Hotový soubor nejde přejmenovat, zůstává jako {partial}: {e.Message}"); final = partial; partial = null; break; }
                    await Task.Delay(500); final = Free();
                }
            return new JsonObject { ["out"] = final, ["size"] = new FileInfo(final).Length };
        }
        finally { encodes.Remove(id); if (encodes.Count == 0) SetThreadExecutionState(0x80000000); if (partial != null) TryDelete(partial); run.Ended.TrySetResult(); }
    }

    async Task<JsonNode> Stop(int id)
    {
        if (!encodes.TryGetValue(id, out var run)) return null;
        run.Stopped = true;
        if (run.Engine is { } p) Kill(p);
        await run.Ended.Task;
        return null;
    }

    JsonNode Pause(bool on)
    {
        foreach (var r in encodes.Values) if (r.Engine is { } p) _ = on ? NtSuspendProcess(p.Handle) : NtResumeProcess(p.Handle);
        return null;
    }

    // ---------- small things ----------
    static InvalidOperationException Fail(string log) { Log("Výpis motoru:\r\n" + log); return new(Reason(log)); }
    static string Reason(string log) => log.Contains("No space left") ? "Na disku není dost místa"
        : log.Contains("Failed to initialize job") ? "Motor toto nastavení nepřijal, zkontroluj hlavně ořez a rozměry"
        : log.Split('\n').LastOrDefault(l => Regex.IsMatch(l, "error|invalid|fail|unsupported", RegexOptions.IgnoreCase)) is { } l ? Regex.Replace(l, @"^\[[\d:]+\]\s*", "") : "Motor skončil s chybou";
    static JsonNode Show(string path) { if (File.Exists(path)) Process.Start("explorer.exe", $"/select,\"{path}\""); return null; }
    static void Open(string what) => Process.Start(new ProcessStartInfo(what) { UseShellExecute = true });
    static void Kill(Process p) { try { p.Kill(); p.WaitForExit(5000); } catch (Exception e) when (e is InvalidOperationException or System.ComponentModel.Win32Exception) { } } // already ended by itself
    static void TryDelete(string path) { try { if (Directory.Exists(path)) Directory.Delete(path, true); else File.Delete(path); } catch (Exception e) when (e is IOException or UnauthorizedAccessException) { } }
    // Scan() denies deletion in its folders and a killed app leaves that rule behind
    static void Unlock(string root)
    {
        foreach (var d in new DirectoryInfo(root).GetDirectories())
            try { var acl = d.GetAccessControl(); acl.PurgeAccessRules(WindowsIdentity.GetCurrent().User); d.SetAccessControl(acl); }
            catch (Exception e) when (e is IOException or UnauthorizedAccessException) { }
    }
    static JsonArray Strings(IEnumerable<string> items) => new([.. items.Select(i => (JsonNode)i)]);

    [DllImport("ntdll.dll")] static extern int NtSuspendProcess(nint process);
    [DllImport("ntdll.dll")] static extern int NtResumeProcess(nint process);
    [DllImport("kernel32.dll")] static extern uint SetThreadExecutionState(uint flags);
    [DllImport("user32.dll")] static extern bool AllowSetForegroundWindow(int process);
    [DllImport("user32.dll")] static extern bool ShowWindow(nint window, int command);
    [DllImport("dwmapi.dll")] static extern int DwmSetWindowAttribute(nint window, int attribute, ref int value, int size);
}
