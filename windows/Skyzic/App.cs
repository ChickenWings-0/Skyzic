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
    static readonly string SettingsPath = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "Skyzic", "settings.json");
    static readonly JsonSerializerOptions Camel = new(JsonSerializerDefaults.Web);

    readonly Settings settings = Settings.Load(SettingsPath);
    readonly Media media = new();
    readonly Sound sound = new();
    readonly Store store = new(Path.Combine(Web.DataFolder, "library"));
    readonly List<StageWindow> stage = [];
    readonly DispatcherTimer tick = new() { Interval = TimeSpan.FromSeconds(1) };
    readonly Forms.NotifyIcon tray = new();
    HwndSource? keys;
    BarWindow? bar;
    SettingsWindow? window;
    Song? song;
    string? found;
    bool hasLyrics, idleStarted, awake;
    double songDelay;
    DateTime quietSince;

    [STAThread]
    static void Main()
    {
        using var only = new Mutex(true, "Skyzic.Running", out var first);
        if (!first)
            return;
        new App { ShutdownMode = ShutdownMode.OnExplicitShutdown }.Run();
    }

    protected override async void OnStartup(StartupEventArgs e)
    {
        base.OnStartup(e);
        ThemeMode = ThemeMode.System;
        DispatcherUnhandledException += (_, x) =>
        {
            File.AppendAllText(Path.Combine(Web.DataFolder, "errors.log"), $"{DateTime.Now:s} {x.Exception}\n");
            x.Handled = true;
        };
        Directory.CreateDirectory(Web.DataFolder);
        BuildTray();
        keys = new HwndSource(new HwndSourceParameters("Skyzic keys") { ParentWindow = new nint(-3) });
        keys.AddHook(OnMessage);
        BindKeys();

        try
        {
            bar = new BarWindow(HearBar);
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
        await media.StartAsync();
    }

    protected override void OnExit(ExitEventArgs e)
    {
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
        tray.Icon = DrawIcon();
        tray.Visible = true;
        tray.MouseClick += (_, e) =>
        {
            if (e.Button == Forms.MouseButtons.Left)
                ToggleStage();
        };
        var menu = new Forms.ContextMenuStrip();
        menu.Items.Add("Start the show", null, (_, _) => ToggleStage());
        var wave = new Forms.ToolStripMenuItem("Wave Bar") { Checked = settings.WaveEnabled };
        wave.Click += (_, _) => ToggleWave();
        menu.Items.Add(wave);
        menu.Items.Add("Half the tempo", null, (_, _) => ScaleTempo(0.5));
        menu.Items.Add("Double the tempo", null, (_, _) => ScaleTempo(2));
        menu.Items.Add(new Forms.ToolStripSeparator());
        menu.Items.Add("Settings", null, (_, _) => OpenSettings());
        menu.Items.Add("Quit", null, (_, _) => Shutdown());
        menu.Opening += (_, _) => wave.Checked = settings.WaveEnabled;
        tray.ContextMenuStrip = menu;
    }

    static System.Drawing.Icon DrawIcon()
    {
        using var bitmap = new System.Drawing.Bitmap(32, 32);
        using (var g = System.Drawing.Graphics.FromImage(bitmap))
        {
            g.SmoothingMode = System.Drawing.Drawing2D.SmoothingMode.AntiAlias;
            using var pen = new System.Drawing.Pen(System.Drawing.Color.FromArgb(255, 90, 54), 4)
            {
                StartCap = System.Drawing.Drawing2D.LineCap.Round, EndCap = System.Drawing.Drawing2D.LineCap.Round,
            };
            int[] tall = [4, 9, 13, 7, 3];
            for (var i = 0; i < tall.Length; i++)
                g.DrawLine(pen, 4 + i * 6, 16 - tall[i], 4 + i * 6, 16 + tall[i]);
        }
        return System.Drawing.Icon.FromHandle(bitmap.GetHicon());
    }

    void BindKeys()
    {
        for (var id = 1; id <= 2; id++)
        {
            Native.UnregisterHotKey(keys!.Handle, id);
            var text = id == 1 ? settings.Hotkey : settings.WaveHotkey;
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
            else
                ToggleWave();
        }
        return 0;
    }

    void OpenSettings()
    {
        if (window is null)
        {
            window = new SettingsWindow(settings, Apply, OpenDemo);
            window.Closed += (_, _) => window = null;
            window.Show();
        }
        window.Activate();
    }

    void Apply()
    {
        settings.Save(SettingsPath);
        BindKeys();
        SendBarSettings();
        AutoStart.Set(settings.StartWithWindows);
    }

    void ToggleWave()
    {
        settings.WaveEnabled = !settings.WaveEnabled;
        Apply();
    }

    void ScaleTempo(double factor)
    {
        if (song is null)
            return;
        var scale = Math.Clamp(store.Get(song.Id, "bpmScale", 1) * factor, 0.25, 4);
        store.Set(song.Id, "bpmScale", scale);
        bar?.Run(FormattableString.Invariant($"skyzicBar.scale({scale})"));
    }

    // ---- Songs and sound ----

    void Change(Song? next)
    {
        song = next;
        found = null;
        hasLyrics = false;
        songDelay = next is null ? 0 : store.Get(next.Id, "delay", 0);
        bar?.Run($"skyzicBar.song({JsonSerializer.Serialize(next, Camel)})");
        if (next is null)
            stage.ForEach(w => w.Run("skyzic.nothing()"));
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
                found = m.GetProperty("song").GetRawText();
                hasLyrics = m.GetProperty("lyrics").GetBoolean();
                stage.ForEach(w => w.Run($"skyzic.song({found})"));
                SendClock();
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
        var offset = -(songDelay + store.Get("output:" + sound.DeviceName, "delay", 0));
        stage.ForEach(w => w.Run($"skyzic.clock({JsonSerializer.Serialize(new { position, playing, offset })})"));
        bar?.Run(playing ? "skyzicBar.playing(true)" : "skyzicBar.playing(false)");
        bar?.Arrange(settings.WaveEnabled && (playing || settings.WavePaused == "flat" && song is not null) && stage.Count == 0, settings.WavePlace);
        sound.Listen(playing && (settings.WaveEnabled || stage.Count > 0));
        // Pressing the button is like watching a video: keep the screen awake while music plays.
        var stay = playing && stage.Count > 0 && !idleStarted;
        if (stay != awake)
        {
            awake = stay;
            _ = Native.SetThreadExecutionState(stay ? 0x80000003 : 0x80000000);
        }
    }

    void SendSound(string samples, int rate)
    {
        var code = $"('{samples}', {rate})";
        if (stage.Count > 0)
            stage.ForEach(w => w.Run("skyzic.sound" + code));
        else
            bar?.Run("skyzicBar.sound" + code);
    }

    // ---- Stage ----

    void ToggleStage()
    {
        if (stage.Count > 0)
            stage.ForEach(w => w.Run("skyzic.leave()"));
        else
            _ = OpenStageAsync(false);
    }

    async void OpenDemo(string style) => await OpenStageAsync(false, $"?demo={style}");

    async Task OpenStageAsync(bool idle, string query = "")
    {
        if (stage.Count > 0)
            return;
        idleStarted = idle;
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
            var w = new StageWindow(screen, (from, m) => HearStage(from, m, query.Length > 0));
            w.Closed += (_, _) =>
            {
                stage.Remove(w);
                if (stage.Count == 0)
                    SendClock();
            };
            stage.Add(w);
        }
        await Task.WhenAll(stage.ToList().Select(w => w.OpenAsync(query)));
    }

    void HearStage(StageWindow from, JsonElement m, bool demo)
    {
        switch (m.GetProperty("type").GetString())
        {
            case "ready":
                from.Run($"skyzic.settings({JsonSerializer.Serialize(new { style = settings.StageStyle, calm = settings.StageCalm, latin = settings.LatinLyrics })})");
                if (!demo)
                    from.Run(found is null ? "skyzic.nothing()" : $"skyzic.song({found})");
                SendClock();
                break;
            case "close" or "error":
                CloseStage();
                break;
            case "nudge" when song is not null:
                Nudge(m.GetProperty("by").GetDouble());
                break;
        }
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

    void OnTick()
    {
        SendClock();
        var playing = media.Clock().Playing;
        if (stage.Count > 0)
        {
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
            && Native.IdleTime() >= TimeSpan.FromMinutes(settings.StageIdleMinutes) && !Native.ScreenIsBusy())
            _ = OpenStageAsync(true);
    }
}
