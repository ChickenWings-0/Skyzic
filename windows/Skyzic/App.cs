using System.IO;
using System.Text.Json;
using System.Windows;
using System.Windows.Interop;
using System.Windows.Threading;
using Forms = System.Windows.Forms;

namespace Skyzic;

/// <summary>Ties it together: tray icon, shortcuts, idle start, and passing songs and sound to the pages.</summary>
sealed class App : System.Windows.Application
{
    static readonly string? TestHome = Environment.GetEnvironmentVariable("SKYZIC_HOME");
    static readonly string SettingsPath = Path.Combine(TestHome ?? Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "Skyzic"), "settings.json");
    static readonly JsonSerializerOptions Camel = new(JsonSerializerDefaults.Web);

    readonly Settings settings = Settings.Load(SettingsPath);
    readonly Media media = new();
    readonly Sound sound = new();
    const int EscapeKey = 6, TerminalKey = 8;
    bool holdsEscape;
    readonly Store store = new(Path.Combine(Web.DataFolder, "library"));
    readonly List<StageWindow> stage = [];
    readonly DispatcherTimer tick = new() { Interval = TimeSpan.FromSeconds(1) };
    readonly DispatcherTimer save = new() { Interval = TimeSpan.FromMilliseconds(500) };
    readonly Forms.NotifyIcon tray = new();
    HwndSource? keys;
    BarWindow? bar;
    SettingsWindow? window;
    Song? song;
    string? found;
    string boundKeys = "";
    bool hasLyrics, idleStarted, awake, demo, autoStart;
    int tempo, heard;
    double songDelay;
    DateTime quietSince, openedAt;

    [STAThread]
    static void Main(string[] args)
    {
        if (args is ["--guard", var parent])
        {
            Guard.Watch(parent);
            return;
        }
        using var only = new Mutex(true, TestHome is null ? "Skyzic.Running" : "Skyzic.Testing", out var first);
        if (!first)
            return;
        new App { ShutdownMode = ShutdownMode.OnExplicitShutdown }.Run();
    }

    protected override async void OnStartup(StartupEventArgs e)
    {
        base.OnStartup(e);
        ThemeMode = ThemeMode.System;
        Directory.CreateDirectory(Web.DataFolder);
        DispatcherUnhandledException += (_, x) =>
        {
            File.AppendAllText(Path.Combine(Web.DataFolder, "errors.log"), $"{DateTime.Now:s} {x.Exception}\n");
            x.Handled = true;
        };
        autoStart = settings.StartWithWindows;
        save.Tick += (_, _) => Save();
        BuildTray();
        keys = new HwndSource(new HwndSourceParameters("Skyzic keys") { ParentWindow = new nint(-3) });
        keys.AddHook(OnMessage);
        BindKeys();

        try
        {
            bar = new BarWindow(HearBar);
            bar.SeenChanged += SendClock;
            await bar.OpenAsync();
        }
        catch (Exception x) when (x is Microsoft.Web.WebView2.Core.WebView2RuntimeNotFoundException)
        {
            System.Windows.MessageBox.Show("Skyzic needs the Microsoft Edge WebView2 Runtime. Install it from Microsoft, then start Skyzic again.", "Skyzic");
            Shutdown();
            return;
        }
        media.SongChanged += s => Dispatcher.BeginInvoke(() => Change(s));
        media.ClockChanged += () => Dispatcher.BeginInvoke(SendClock);
        sound.Heard += (samples, rate) => Dispatcher.BeginInvoke(() => SendSound(samples, rate));
        tick.Tick += (_, _) => OnTick();
        tick.Start();
        CleanUp(e.Args.Contains("--updated"));
        Report();
        await media.StartAsync();
    }

    // The installer that brought this version isn't needed any more. It may still be closing.
    async void CleanUp(bool updated)
    {
        if (updated)
            tray.ShowBalloonTip(5000, "Skyzic", $"Updated to version {Updates.Trim(typeof(App).Assembly.GetName().Version!)}.", Forms.ToolTipIcon.Info);
        var folder = Path.Combine(Web.DataFolder, "update");
        for (var i = 0; i < 6 && Directory.Exists(folder); i++)
        {
            await Task.Delay(5000);
            try
            {
                if (window is null)
                    Directory.Delete(folder, true);
            }
            catch (Exception e) when (e is IOException or UnauthorizedAccessException)
            {
                // Still in use. Try again in a moment, or at the next start.
            }
        }
    }

    protected override void OnExit(ExitEventArgs e)
    {
        if (save.IsEnabled)
            Save();
        CloseStage();
        bar?.Close();
        media.Dispose();
        sound.Dispose();
        tray.Dispose();
        keys?.Dispose();
        base.OnExit(e);
    }

    // ---- Tray and shortcuts ----

    void BuildTray()
    {
        tray.Text = "Skyzic";
        using (var icon = GetResourceStream(new Uri("app.ico", UriKind.Relative))!.Stream)
            tray.Icon = new System.Drawing.Icon(icon, Forms.SystemInformation.SmallIconSize);
        tray.Visible = true;
        tray.MouseClick += (_, e) =>
        {
            if (e.Button == Forms.MouseButtons.Left)
                ToggleStage();
        };
        var menu = new Forms.ContextMenuStrip();
        var now = new Forms.ToolStripMenuItem { Enabled = false };
        menu.Items.Add(now);
        menu.Items.Add(new Forms.ToolStripSeparator());
        menu.Items.Add("Start the show", null, (_, _) => ToggleStage());
        var terminal = new Forms.ToolStripMenuItem { Visible = TerminalShow.Here };
        terminal.Click += (_, _) => ToggleTerminal();
        menu.Items.Add(terminal);
        var wave = new Forms.ToolStripMenuItem("Wave Bar") { Checked = settings.WaveEnabled };
        wave.Click += (_, _) => ToggleWave();
        menu.Items.Add(wave);
        menu.Items.Add("Half the tempo", null, (_, _) => ScaleTempo(0.5));
        menu.Items.Add("Double the tempo", null, (_, _) => ScaleTempo(2));
        menu.Items.Add(new Forms.ToolStripSeparator());
        menu.Items.Add("Settings", null, (_, _) => OpenSettings());
        menu.Items.Add("Check for updates", null, (_, _) =>
        {
            OpenSettings();
            window?.CheckForUpdates();
        });
        menu.Items.Add("Quit", null, (_, _) => Shutdown());
        menu.Opening += (_, _) =>
        {
            wave.Checked = settings.WaveEnabled;
            terminal.Text = TerminalShow.Running ? "Close the terminal show" : "Start the terminal show";
            now.Text = Describe().Replace("&", "&&");
        };
        tray.ContextMenuStrip = menu;
    }

    string Describe()
    {
        if (song is null)
            return "Nothing playing";
        var name = string.Join(" - ", new[] { song.Title, song.Artist }.Where(t => t.Length > 0));
        if (name.Length > 60)
            name = name[..59] + "\u2026";
        var bpm = settings.WaveBpmMode == "custom" ? settings.WaveBpm : (int)Math.Round(tempo * store.Get(song.Id, "bpmScale", 1));
        return bpm > 0 ? $"{name}  ({bpm} BPM)" : name;
    }

    void BindKeys()
    {
        var wanted = $"{settings.Hotkey}|{settings.WaveHotkey}|{settings.TerminalHotkey}";
        if (wanted == boundKeys)
            return;
        boundKeys = wanted;
        foreach (var (id, text) in new[] { (1, settings.Hotkey), (2, settings.WaveHotkey), (TerminalKey, TerminalShow.Here ? settings.TerminalHotkey : "") })
        {
            Native.UnregisterHotKey(keys!.Handle, id);
            // 0x4000: holding the keys down counts once.
            if (Logic.ParseHotkey(text) is { } k && !Native.RegisterHotKey(keys.Handle, id, k.Modifiers | 0x4000, k.Key))
                tray.ShowBalloonTip(5000, "Skyzic", $"Another app already uses {text}. Choose a different shortcut in Settings.", Forms.ToolTipIcon.Info);
        }
    }

    nint OnMessage(nint hwnd, int message, nint w, nint l, ref bool handled)
    {
        if (message == Native.WmHotkey)
        {
            handled = true;
            if (w == 1)
                ToggleStage();
            else if (w == EscapeKey)
                stage.ForEach(s => s.Run("skyzic.leave()"));
            else if (w == 3)
                OpenDemo("eclipse");
            else if (w == 4)
                OpenSettings();
            else if (w == 5)
            {
                OpenSettings();
                window?.CheckForUpdates();
            }
            else if (w == TerminalKey)
                ToggleTerminal();
            else if (w == 7)
                OpenTerminal("--demo");
            else
                ToggleWave();
        }
        return 0;
    }

    void OpenSettings()
    {
        if (window is null)
        {
            window = new SettingsWindow(settings, Apply, OpenDemo, OpenTerminal);
            window.Closed += (_, _) => window = null;
            if (Web.Offscreen)
                (window.WindowStartupLocation, window.Left, window.ShowActivated) = (WindowStartupLocation.Manual, -30000, false);
            window.Show();
        }
        if (!Web.Offscreen)
            window.Activate();
    }

    void Apply()
    {
        // Sliders change many times a second, so save once they come to rest.
        save.Stop();
        save.Start();
        BindKeys();
        SendBarSettings();
        if (autoStart == settings.StartWithWindows)
            return;
        autoStart = settings.StartWithWindows;
        AutoStart.Set(autoStart);
    }

    void Save()
    {
        save.Stop();
        settings.Save(SettingsPath);
    }

    void ToggleWave()
    {
        settings.WaveEnabled = !settings.WaveEnabled;
        Apply();
    }

    void ScaleTempo(double factor)
    {
        if (settings.WaveBpmMode == "custom")
        {
            settings.WaveBpm = Math.Clamp((int)Math.Round(settings.WaveBpm * factor), 30, 240);
            Apply();
            return;
        }
        if (song is null)
            return;
        var scale = Math.Clamp(store.Get(song.Id, "bpmScale", 1) * factor, 0.25, 4);
        store.Set(song.Id, "bpmScale", scale);
        bar?.Run(FormattableString.Invariant($"skyzicBar.scale({scale})"));
    }

    // ---- Songs and sound ----

    void Change(Song? next)
    {
        if (song?.Id != next?.Id)
            tempo = 0;
        song = next;
        found = null;
        hasLyrics = false;
        songDelay = next is null ? 0 : store.Get(next.Id, "delay", 0);
        bar?.Run($"skyzicBar.song({JsonSerializer.Serialize(next, Camel)})");
        if (next is null)
            Show("skyzic.nothing()");
        else
            bar?.Run(FormattableString.Invariant($"skyzicBar.scale({store.Get(next.Id, "bpmScale", 1)})"));
        SendClock();
    }

    // The bar's page looks up lyrics and colors, then hands the finished song back.
    void HearBar(JsonElement m)
    {
        switch (m.GetProperty("type").GetString())
        {
            case "ready":
                SendBarSettings();
                Change(song);
                break;
            case "song" when m.GetProperty("id").GetString() == song?.Id:
                // What an earlier play taught us about its loud and quiet parts.
                found = $"Object.assign({m.GetProperty("song").GetRawText()}, {{ profile: {store.Read("profile:" + song!.Id) ?? "null"} }})";
                hasLyrics = m.GetProperty("lyrics").GetBoolean();
                Show($"skyzic.song({found})");
                SendClock();
                break;
            case "tempo":
                tempo = m.GetProperty("bpm").GetInt32();
                break;
            case "load":
                bar?.Run($"skyzicBar.loaded({JsonSerializer.Serialize(m.GetProperty("key").GetString())}, {store.Read(m.GetProperty("key").GetString()!) ?? "null"})");
                break;
            case "save":
                store.Write(m.GetProperty("key").GetString()!, m.GetProperty("value").GetRawText());
                break;
        }
    }

    void SendBarSettings()
    {
        var c = System.Windows.SystemParameters.WindowGlassColor;
        bar?.Run($"skyzicBar.settings({settings.ForBar($"#{c.R:x2}{c.G:x2}{c.B:x2}")})");
        SendClock();
    }

    void SendClock()
    {
        var (position, playing) = media.Clock();
        var delay = store.Get("output:" + sound.DeviceName, "delay", 0);
        Show($"skyzic.clock({JsonSerializer.Serialize(new { position, playing, offset = -(songDelay + delay), delay })})");
        bar?.Run(playing ? "skyzicBar.playing(true)" : "skyzicBar.playing(false)");
        bar?.Arrange(settings.WaveEnabled && (playing || settings.WavePaused == "flat" && song is not null) && stage.Count == 0 && !TerminalShow.Running, settings.WavePlace);
        sound.Listen(playing && (bar?.Seen == true || stage.Count > 0 && !demo), song?.App);
        // Pressing the button is like watching a video: keep the screen awake while music plays.
        var stay = playing && (stage.Count > 0 && !idleStarted || TerminalShow.Running);
        if (stay != awake)
        {
            awake = stay;
            _ = Native.SetThreadExecutionState(stay ? 0x80000003 : 0x80000000);
        }
    }

    void SendSound(string samples, int rate)
    {
        heard++;
        var code = $"('{samples}', {rate})";
        if (stage.Count > 0)
            Show("skyzic.sound" + code);
        else
            bar?.Run("skyzicBar.sound" + code);
    }

    // ---- Stage ----

    // A preview plays its own made-up song, so the real one mustn't reach it.
    void Show(string code)
    {
        if (!demo)
            stage.ForEach(w => w.Run(code));
    }

    void ToggleStage()
    {
        if (stage.Count > 0)
            stage.ForEach(w => w.Run("skyzic.leave()"));
        else
            _ = OpenStageAsync(false);
    }

    void ToggleTerminal()
    {
        if (TerminalShow.Running)
            _ = TerminalShow.CloseAsync();
        else
            OpenTerminal();
    }

    async void OpenTerminal(params string[] words)
    {
        CloseStage();
        if (!await TerminalShow.OpenAsync(words.Length > 0 ? words : Logic.TerminalWords(settings)))
            tray.ShowBalloonTip(5000, "Skyzic", "Windows didn't let the terminal show start.", Forms.ToolTipIcon.Info);
        // Stage was asked for while this was on its way.
        if (stage.Count > 0)
            _ = TerminalShow.CloseAsync();
    }

    async void OpenDemo(string style) => await OpenStageAsync(false, $"?demo={style}");

    async Task OpenStageAsync(bool idle, string query = "")
    {
        if (stage.Count > 0)
            return;
        // One show at a time. This one covers the other while it closes.
        _ = TerminalShow.CloseAsync();
        idleStarted = idle;
        openedAt = DateTime.UtcNow;
        demo = query.Length > 0;
        quietSince = DateTime.MaxValue;
        var all = Forms.Screen.AllScreens;
        var main = Forms.Screen.PrimaryScreen ?? all[0];
        var screens = settings.StageMonitors switch
        {
            "all" => all,
            "secondary" => [all.FirstOrDefault(s => !s.Primary) ?? main],
            _ => [main],
        };
        foreach (var screen in screens)
        {
            var w = new StageWindow(screen, HearStage);
            w.Closed += (_, _) =>
            {
                stage.Remove(w);
                if (stage.Count == 0)
                {
                    HoldEscape();
                    SendClock();
                }
            };
            stage.Add(w);
        }
        await Task.WhenAll(stage.ToList().Select(w => w.OpenAsync(query)));
    }

    void HearStage(StageWindow from, JsonElement m)
    {
        switch (m.GetProperty("type").GetString())
        {
            case "ready":
                from.Run($"skyzic.settings({JsonSerializer.Serialize(new { style = settings.StageStyle, calm = settings.StageCalm, stay = settings.StageStay, latin = settings.LatinLyrics })})");
                // While lyrics are still being looked up, say nothing yet.
                if (!demo && (song is null || found is not null))
                    from.Run(found is null ? "skyzic.nothing()" : $"skyzic.song({found})");
                SendClock();
                break;
            case "close":
                CloseStage();
                break;
            case "error":
                _ = CloseLaterAsync(m.GetProperty("message").GetString());
                break;
            case "warning":
                Log(m.GetProperty("message").GetString());
                break;
            case "learned":
                store.Write("profile:" + m.GetProperty("id").GetString(), m.GetProperty("profile").GetRawText());
                break;
            case "nudge" when song is not null && !demo:
                Nudge(m.GetProperty("by").GetDouble());
                break;
        }
    }

    static void Log(string? message) => File.AppendAllText(Path.Combine(Web.DataFolder, "errors.log"), $"{DateTime.Now:s} Stage: {message}\n");

    // Leave the message up long enough to be read.
    async Task CloseLaterAsync(string? message)
    {
        Log(message);
        var failed = stage.ToList();
        await Task.Delay(6000);
        failed.ForEach(w => w.Close());
    }

    void CloseStage()
    {
        foreach (var w in stage.ToList())
            w.Close();
    }

    void Nudge(double by)
    {
        // Videos have their own intros, so they're adjusted one by one. Everything else is the speaker's delay.
        var key = song!.Browser ? song.Id : "output:" + sound.DeviceName;
        var delay = Math.Round(store.Get(key, "delay", 0) + by, 2);
        store.Set(key, "delay", delay);
        if (song.Browser)
            songDelay = delay;
        SendClock();
        var ms = (int)Math.Round(delay * 1000);
        var text = ms == 0 ? "Lyrics on time" : $"Lyrics {Math.Abs(ms)} ms {(ms > 0 ? "later" : "earlier")}";
        stage.ForEach(w => w.Run($"skyzic.say({JsonSerializer.Serialize(text)})"));
    }

    // A show that started by itself may not have the keyboard. If only Escape may close it, listen for that key everywhere.
    void HoldEscape()
    {
        var want = stage.Count > 0 && idleStarted && settings.StageStay && !stage.Any(w => w.IsActive);
        if (want == holdsEscape)
            return;
        if (want)
            holdsEscape = Native.RegisterHotKey(keys!.Handle, EscapeKey, 0x4000, 0x1B);
        else
            holdsEscape = !Native.UnregisterHotKey(keys!.Handle, EscapeKey);
    }

    void OnTick()
    {
        SendClock();
        var playing = media.Clock().Playing;
        if (stage.Count > 0)
        {
            // Windows may not hand the keyboard to a show nobody asked for, so any key closes it from here instead.
            HoldEscape();
            if (idleStarted && !settings.StageStay && DateTime.UtcNow - openedAt > TimeSpan.FromSeconds(3) && Native.IdleTime() < TimeSpan.FromSeconds(1) && !stage.Any(w => w.IsActive))
                ToggleStage();
            // A show that started by itself also ends by itself once the music does.
            if (playing)
                quietSince = DateTime.MaxValue;
            else if (quietSince == DateTime.MaxValue)
                quietSince = DateTime.UtcNow;
            else if (idleStarted && DateTime.UtcNow - quietSince > TimeSpan.FromSeconds(30))
                ToggleStage();
            return;
        }
        // A video isn't a song unless we found its lyrics, and nobody wants a film interrupted.
        if (settings.StageIdle && playing && song is not null && (!song.Browser || hasLyrics)
            && Native.IdleTime() >= TimeSpan.FromMinutes(settings.StageIdleMinutes) && !Native.ScreenIsBusy() && !TerminalShow.Running)
            _ = OpenStageAsync(true);
    }

    // For tests: with SKYZIC_REPORT set to a file, keep writing what the app is doing to it.
    void Report()
    {
        if (Environment.GetEnvironmentVariable("SKYZIC_REPORT") is not { Length: > 0 } path)
            return;
        var timer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(300) };
        timer.Tick += async (_, _) =>
        {
            try
            {
                var pages = await Task.WhenAll(stage.Where(_ => stage.Count > 0).Select(w => w.StateAsync()));
                var (position, playing) = media.Clock();
                File.WriteAllText(path, $"{{\"app\":{JsonSerializer.Serialize(new
                {
                    song = song?.Title, song?.App, song?.Duration, position, playing, hasLyrics, tempo, hearing = sound.Hearing, heard,
                    seen = bar?.Seen, place = bar?.Place, active = stage.Any(w => w.IsActive), menu = Describe(),
                })},\"stage\":[{string.Join(',', pages)}],\"bar\":{(bar is null ? "null" : await bar.StateAsync())}}}");
            }
            catch (Exception)
            {
                // The page is closing.
            }
        };
        timer.Start();
    }
}
