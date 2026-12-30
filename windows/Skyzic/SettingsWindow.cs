using System.IO;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using CheckBox = System.Windows.Controls.CheckBox;
using ComboBox = System.Windows.Controls.ComboBox;
using TextBox = System.Windows.Controls.TextBox;
using Button = System.Windows.Controls.Button;
using Orientation = System.Windows.Controls.Orientation;
using HorizontalAlignment = System.Windows.HorizontalAlignment;

namespace Skyzic;

sealed class SettingsWindow : Window
{
    // The same list as STYLES in core/pick.js. A test compares them.
    static readonly (string Id, string Name, string Suits)[] Styles =
    [
        ("afterglow", "Afterglow", "Most songs"),
        ("chrome", "Chrome", "Rap, electronic"),
        ("eclipse", "Eclipse", "Dreamy songs, R&B"),
        ("riot", "Riot", "Hard rap, punk, metal"),
        ("overdrive", "Overdrive", "Trap, phonk, synthwave"),
        ("encore", "Encore", "Dance, big sing-alongs"),
        ("helium", "Helium", "Pop, party songs"),
        ("darkroom", "Darkroom", "Slow songs, heartbreak"),
        ("pulse", "Pulse", "Songs without lyrics"),
    ];

    // The same list as StyleKind in terminal/src/styles/mod.rs. A test compares them.
    static readonly (string Id, string Name)[] TerminalStyles =
    [
        ("1", "Relic"), ("2", "Riot"), ("3", "Ember"), ("4", "Cypher"), ("5", "Neon"), ("6", "Drift"), ("7", "Carnival"), ("8", "Aria"), ("9", "Pulse"),
    ];

    readonly Settings s;
    readonly Action apply;
    readonly System.Windows.Controls.TabControl tabs = new() { Margin = new Thickness(12) };
    readonly Button update = new() { Content = "Check for updates", Padding = new Thickness(14, 6, 14, 6) };
    TextBlock updateNote = new();
    CancellationTokenSource? download;
    bool byHand;

    public SettingsWindow(Settings settings, Action apply, Action<string> demo, Action<string[]> terminal)
    {
        s = settings;
        this.apply = apply;
        Title = "Skyzic settings";
        Width = 620;
        Height = 720;
        MinWidth = 480;
        WindowStartupLocation = WindowStartupLocation.CenterScreen;

        var stage = Page();
        Shortcut(stage, "Shortcut", "Starts the show right away, or closes it", () => s.Hotkey, v => s.Hotkey = v);
        Check(stage, "Start when idle", "Only while music is playing. Stage is not a lock screen.", () => s.StageIdle, v => s.StageIdle = v);
        Slide(stage, "Idle minutes", 1, 60, "", () => s.StageIdleMinutes, v => s.StageIdleMinutes = v);
        Check(stage, "Stay open until I press Esc", "The mouse and other keys won't close the show.", () => s.StageStay, v => s.StageStay = v);
        Pick(stage, "Show on", [("primary", "Main monitor"), ("secondary", "Second monitor"), ("all", "All monitors")], () => s.StageMonitors, v => s.StageMonitors = v);
        Pick(stage, "Style", [("auto", "Pick for each song"), .. Styles.Where(l => l.Id != "pulse").Select(l => (l.Id, l.Name))], () => s.StageStyle, v => s.StageStyle = v,
            "Songs without lyrics always use Pulse.");
        Check(stage, "Calm mode", "Less movement, and no cuts to black", () => s.StageCalm, v => s.StageCalm = v);
        var previews = new System.Windows.Controls.Primitives.UniformGrid { Columns = 3, Margin = new Thickness(-4, 8, -4, 0) };
        foreach (var (look, number) in Styles.Select((l, i) => (l, i + 1)))
        {
            var words = new StackPanel { Children = { new TextBlock { Text = $"{number}  {look.Name}", FontSize = 14 }, new TextBlock { Text = look.Suits, FontSize = 12, Opacity = 0.75, TextWrapping = TextWrapping.Wrap } } };
            var b = new Button { Content = words, Margin = new Thickness(4), Padding = new Thickness(12, 8, 12, 8), HorizontalAlignment = HorizontalAlignment.Stretch, HorizontalContentAlignment = HorizontalAlignment.Left };
            System.Windows.Automation.AutomationProperties.SetName(b, $"{look.Name}, {look.Suits}");
            b.Click += (_, _) => demo(look.Id);
            previews.Children.Add(b);
        }
        Row(stage, "Preview", "Plays a short made-up song. Press Esc to close it. During any show, the number keys switch the style, and 0 goes back to the one picked for the song.", previews, below: true);

        var wave = Page();
        Check(wave, "Show waves on the taskbar", null, () => s.WaveEnabled, v => s.WaveEnabled = v);
        Pick(wave, "Place", [("auto", "Pick what works here"), ("behind", "Behind a see-through taskbar"), ("strip", "Its own strip")], () => s.WavePlace, v => s.WavePlace = v,
            (StorePackage.Here ? "The taskbar stays solid unless TranslucentTB is running." : "Windows 11 may keep the taskbar solid unless TranslucentTB is running.")
            + " The strip always works, and looks best with the taskbar set to hide.");
        Shortcut(wave, "Shortcut", "Turns Wave Bar on or off", () => s.WaveHotkey, v => s.WaveHotkey = v);
        Pick(wave, "Pattern", [("smooth", "Smooth waves"), ("liquid", "Liquid"), ("ribbons", "Ribbons"), ("bars", "Bars")], () => s.WavePattern, v => s.WavePattern = v);
        Slide(wave, "Transparency", 0, 100, "%", () => s.WaveTransparency, v => s.WaveTransparency = v);
        Slide(wave, "Height", 20, 150, "%", () => s.WaveHeight, v => s.WaveHeight = v);
        Slide(wave, "Brightness", 10, 150, "%", () => s.WaveStrength, v => s.WaveStrength = v);
        Slide(wave, "Shade behind icons", 0, 100, "%", () => s.WaveTint, v => s.WaveTint = v);
        Pick(wave, "Colors from", [("album", "Album cover"), ("accent", "Windows accent color"), ("custom", "Your own colors")], () => s.WaveColor, v => s.WaveColor = v);
        Color(wave, "Main color", () => s.WaveColorOne, v => s.WaveColorOne = v);
        Color(wave, "Highlight color", () => s.WaveColorTwo, v => s.WaveColorTwo = v);
        Pick(wave, "Reacts to", [("mix", "The whole mix"), ("bass", "Bass"), ("tempo", "Only the tempo")], () => s.WaveReact, v => s.WaveReact = v);
        Slide(wave, "Sensitivity", 30, 250, "%", () => s.WaveSensitivity, v => s.WaveSensitivity = v);
        Pick(wave, "Speed", [("auto", "Follows the song's BPM"), ("custom", "Custom BPM")], () => s.WaveBpmMode, v => s.WaveBpmMode = v);
        Slide(wave, "Custom BPM", 30, 240, "", () => s.WaveBpm, v => s.WaveBpm = v);
        Pick(wave, "When music pauses", [("normal", "Return to the normal taskbar"), ("flat", "Settle to a flat line")], () => s.WavePaused, v => s.WavePaused = v);
        Slide(wave, "Frames per second", 15, 240, "", () => s.WaveFps, v => s.WaveFps = v);

        var text = Page();
        var open = new Button { Content = "Start", Padding = new Thickness(14, 6, 14, 6) };
        open.Click += (_, _) => terminal([]);
        Row(text, "Terminal show", "The song as moving pictures made of text, with the words lit up as they're sung. Press Q in it to close it.", open);
        Pick(text, "Style", [("auto", "Pick for each song"), .. TerminalStyles], () => s.TerminalStyle, v => s.TerminalStyle = v,
            "Press 1 to 9 during the show to switch, or A to let it pick again. Calm mode starts with Relic.");
        var demoText = new Button { Content = "Preview", Padding = new Thickness(14, 6, 14, 6) };
        demoText.Click += (_, _) => terminal(["--demo", .. Logic.TerminalWords(s)]);
        Row(text, "Preview", "Plays a short made-up song without sound.", demoText);
        var late = new Button { Content = "Measure", Padding = new Thickness(14, 6, 14, 6) };
        late.Click += (_, _) => terminal(["--calibrate"]);
        Row(text, "Bluetooth headphones", "Put them on and tap along to a few clicks, so the words land on the voice. Once for each pair.", late);

        var general = Page();
        Check(general, "Start with Windows", null, () => s.StartWithWindows, v => s.StartWithWindows = v);
        Check(general, "Show Hindi, Punjabi and Urdu in English letters", "Converted automatically, so some spellings may be a little off.",
            () => s.LatinLyrics, v => s.LatinLyrics = v);
        Check(general, "Look up lyrics online", "Sends the song's title, artist, album and length to lrclib.net. " + (TerminalShow.Here ? "The terminal show also asks iTunes and MusicBrainz for the genre. " : "") + "Nothing else is sent, and sound never leaves this computer.",
            () => s.OnlineLyrics, v => s.OnlineLyrics = v);

        updateNote = Row(general, "Updates", StorePackage.Here ? "The Microsoft Store keeps Skyzic up to date." : $"You have version {Current}.", update)!;
        System.Windows.Automation.AutomationProperties.SetLiveSetting(updateNote, System.Windows.Automation.AutomationLiveSetting.Polite);
        // The button's own words change, so don't give it a fixed name.
        update.ClearValue(System.Windows.Automation.AutomationProperties.NameProperty);
        update.Click += (_, _) =>
        {
            if (download is not null)
                download.Cancel();
            else if (byHand)
                Open(Updates.Page);
            else
                CheckForUpdates();
        };

        foreach (var (title, page) in new[] { ("Stage", stage), ("Wave Bar", wave), ("Terminal", text), ("General", general) }.Where(p => p.Item2 != text || TerminalShow.Here))
            tabs.Items.Add(new TabItem { Header = title, Content = new ScrollViewer { Content = page, VerticalScrollBarVisibility = ScrollBarVisibility.Auto } });
        Content = tabs;
        Closed += (_, _) => download?.Cancel();
    }

    static Version Current => Updates.Trim(typeof(SettingsWindow).Assembly.GetName().Version!);

    static void Open(string address) => System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo(address) { UseShellExecute = true })?.Dispose();

    // Only what the installer put here can be replaced by it. The portable version is updated by hand.
    static bool Installed => File.Exists(Path.Combine(AppContext.BaseDirectory, "unins000.exe"));

    /// <summary>Shows the General tab, asks GitHub if there's a newer version, and installs it.</summary>
    public async void CheckForUpdates()
    {
        tabs.SelectedIndex = tabs.Items.Count - 1;
        if (!update.IsEnabled || download is not null)
            return;
        if (StorePackage.Here)
        {
            Open("ms-windows-store://downloadsandupdates");
            return;
        }
        update.IsEnabled = false;
        updateNote.Text = "Checking\u2026";
        var result = await Updates.CheckAsync(Current);
        updateNote.Text = result.Message;
        update.IsEnabled = true;
        byHand = result.Newer is not null && (result.Installer is null || !Installed);
        update.Content = byHand ? $"Download {result.Newer}" : "Check for updates";
        if (result.Newer is not null && !byHand)
            await InstallAsync(result.Newer, result.Installer!);
    }

    async Task InstallAsync(string version, Updates.Installer installer)
    {
        // Setup can't replace a program that's open.
        if (TerminalShow.Running)
        {
            updateNote.Text = $"Version {version} is ready to install. Close the terminal show first, then check again.";
            return;
        }
        using var stop = download = new CancellationTokenSource();
        update.Content = "Cancel";
        void Say(double done) => updateNote.Text = $"Downloading version {version}: {done:P0}. Skyzic will restart by itself.";
        Say(0);
        try
        {
            var shown = 0;
            var file = await Updates.DownloadAsync(installer, Path.Combine(Web.DataFolder, "update"), new Progress<double>(done =>
            {
                if (download is not null && (int)(done * 100) > shown)
                    Say((shown = (int)(done * 100)) / 100.0);
            }), stop.Token);
            // Setup waits for Skyzic to close, replaces it, and starts it again, also if something goes wrong.
            var setup = new System.Diagnostics.ProcessStartInfo(file) { UseShellExecute = false };
            foreach (var word in new[] { "/SILENT", "/SUPPRESSMSGBOXES", "/NOCANCEL", "/NORESTART", "/SP-", "/UPDATE=1", $"/DIR={AppContext.BaseDirectory.TrimEnd('\\')}" })
                setup.ArgumentList.Add(word);
            System.Diagnostics.Process.Start(setup)?.Dispose();
            System.Windows.Application.Current.Shutdown();
        }
        catch (OperationCanceledException) when (stop.IsCancellationRequested)
        {
            updateNote.Text = $"Stopped. You still have version {Current}.";
            update.Content = "Check for updates";
        }
        catch (Exception x) when (x is System.Net.Http.HttpRequestException or OperationCanceledException or InvalidDataException or IOException or UnauthorizedAccessException or System.ComponentModel.Win32Exception)
        {
            updateNote.Text = x switch
            {
                InvalidDataException => "The download was damaged, so it wasn't installed. Try again, or get it from the website.",
                System.ComponentModel.Win32Exception => "Windows didn't let the update start. You can install it by hand.",
                _ => "Couldn't download the update. Try again later, or install it by hand.",
            };
            byHand = true;
            update.Content = $"Download {version}";
        }
        finally
        {
            download = null;
        }
    }

    static StackPanel Page() => new() { Margin = new Thickness(16, 12, 16, 16) };

    static TextBlock? Row(StackPanel page, string title, string? note, FrameworkElement control, bool below = false)
    {
        var text = new StackPanel { VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 0, 16, 0) };
        text.Children.Add(new TextBlock { Text = title, FontSize = 14 });
        var small = note is null ? null : new TextBlock { Text = note, FontSize = 12, Opacity = 0.75, TextWrapping = TextWrapping.Wrap };
        if (small is not null)
            text.Children.Add(small);
        System.Windows.Automation.AutomationProperties.SetName(control, title);
        var row = new DockPanel { Margin = new Thickness(0, 0, 0, 18) };
        DockPanel.SetDock(control, below ? Dock.Bottom : Dock.Right);
        control.VerticalAlignment = VerticalAlignment.Center;
        row.Children.Add(control);
        row.Children.Add(text);
        page.Children.Add(row);
        return small;
    }

    void Check(StackPanel page, string title, string? note, Func<bool> get, Action<bool> set)
    {
        var box = new CheckBox { IsChecked = get(), MinWidth = 0 };
        // Not Click: screen readers and voice control switch it without one.
        void Switched(object sender, RoutedEventArgs e)
        {
            set(box.IsChecked == true);
            apply();
        }
        box.Checked += Switched;
        box.Unchecked += Switched;
        Row(page, title, note, box);
    }

    void Pick(StackPanel page, string title, (string Id, string Name)[] options, Func<string> get, Action<string> set, string? note = null)
    {
        var box = new ComboBox { Width = 260, ItemsSource = options.Select(o => o.Name).ToList(), SelectedIndex = Math.Max(0, Array.FindIndex(options, o => o.Id == get())) };
        box.SelectionChanged += (_, _) =>
        {
            set(options[box.SelectedIndex].Id);
            apply();
        };
        Row(page, title, note, box);
    }

    void Slide(StackPanel page, string title, int low, int high, string unit, Func<int> get, Action<int> set)
    {
        var value = new TextBlock { Width = 48, TextAlignment = TextAlignment.Right, VerticalAlignment = VerticalAlignment.Center, Text = $"{get()}{unit}" };
        var slider = new Slider { Minimum = low, Maximum = high, Value = get(), Width = 204, IsSnapToTickEnabled = true, TickFrequency = 1, SmallChange = 1, LargeChange = 10 };
        System.Windows.Automation.AutomationProperties.SetName(slider, title);
        slider.ValueChanged += (_, _) =>
        {
            set((int)slider.Value);
            value.Text = $"{(int)slider.Value}{unit}";
            apply();
        };
        var both = new StackPanel { Orientation = Orientation.Horizontal, Children = { slider, value } };
        Row(page, title, null, both);
    }

    void Color(StackPanel page, string title, Func<string> get, Action<string> set)
    {
        var swatch = new Button { Width = 64, Height = 28, HorizontalAlignment = HorizontalAlignment.Right };
        void Paint() => swatch.Background = (System.Windows.Media.Brush)new System.Windows.Media.BrushConverter().ConvertFromString(get())!;
        Paint();
        swatch.Click += (_, _) =>
        {
            using var dialog = new System.Windows.Forms.ColorDialog { FullOpen = true, Color = System.Drawing.ColorTranslator.FromHtml(get()) };
            if (dialog.ShowDialog() != System.Windows.Forms.DialogResult.OK)
                return;
            set($"#{dialog.Color.R:x2}{dialog.Color.G:x2}{dialog.Color.B:x2}");
            Paint();
            apply();
        };
        Row(page, title, "Used when \"Your own colors\" is chosen", swatch);
    }

    void Shortcut(StackPanel page, string title, string note, Func<string> get, Action<string> set)
    {
        var box = new TextBox { Width = 180, Text = get(), IsReadOnly = true, TextAlignment = TextAlignment.Center };
        box.GotKeyboardFocus += (_, _) => box.Text = "Press the new shortcut";
        box.LostKeyboardFocus += (_, _) => box.Text = get();
        box.PreviewKeyDown += (_, e) =>
        {
            var key = e.Key == Key.System ? e.SystemKey : e.Key;
            if (key == Key.Tab)
                return;
            e.Handled = true;
            var name = key is >= Key.D0 and <= Key.D9 ? ((char)('0' + (key - Key.D0))).ToString() : key.ToString();
            var m = Keyboard.Modifiers;
            var text = string.Join("+", new[]
            {
                m.HasFlag(ModifierKeys.Control) ? "Ctrl" : null, m.HasFlag(ModifierKeys.Alt) ? "Alt" : null,
                m.HasFlag(ModifierKeys.Shift) ? "Shift" : null, name,
            }.Where(p => p is not null));
            if (Logic.ParseHotkey(text) is null)
                return;
            set(text);
            box.Text = text;
            apply();
        };
        Row(page, title, note, box);
    }
}
