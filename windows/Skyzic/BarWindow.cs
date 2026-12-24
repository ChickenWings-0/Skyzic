using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text.Json;
using System.Windows;
using System.Windows.Interop;
using System.Windows.Threading;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.Wpf;
using Brushes = System.Windows.Media.Brushes;

namespace Skyzic;

/// <summary>
/// The waves. Either tucked behind a see-through taskbar, or as Skyzic's own strip at the bottom edge.
/// This page also finds lyrics and colors for the whole app.
/// </summary>
sealed class BarWindow : Window
{
    readonly WebView2CompositionControl view = new() { DefaultBackgroundColor = System.Drawing.Color.Transparent };
    readonly DispatcherTimer follow = new() { Interval = TimeSpan.FromMilliseconds(500) };
    readonly Action<JsonElement> hear;
    readonly Native.WindowMoved moved;
    string wanted = "auto";
    bool ready, shown, docked, cleared, helped;
    nint handle, hook, hooked;
    Native.Rect area;
    DateTime lookedAt;

    /// <summary>True while any of the waves can be seen. Hidden waves aren't drawn, and need no sound.</summary>
    public bool Seen { get; private set; }
    public string Place { get; private set; } = "";
    public event Action? SeenChanged;

    public BarWindow(Action<JsonElement> hear)
    {
        this.hear = hear;
        moved = (_, _, window, part, _, _, _) =>
        {
            if (window == hooked && part == 0)
                Follow();
        };
        Title = "Skyzic Wave Bar";
        WindowStyle = WindowStyle.None;
        ResizeMode = ResizeMode.NoResize;
        AllowsTransparency = true;
        Background = Brushes.Transparent;
        ShowInTaskbar = false;
        ShowActivated = false;
        IsHitTestVisible = false;
        Left = Top = -10000;
        Width = 800;
        Height = 48;
        Content = view;
        follow.Tick += (_, _) => Follow();
    }

    public async Task OpenAsync()
    {
        Show();
        handle = new WindowInteropHelper(this).Handle;
        // Clicks pass straight through to the taskbar, and it never shows up in Alt+Tab.
        var style = Native.GetWindowLong(handle, Native.GwlExStyle);
        Native.SetWindowLong(handle, Native.GwlExStyle, style | (nint)(Native.WsExTransparent | Native.WsExToolWindow | Native.WsExNoActivate));
        await view.EnsureCoreWebView2Async(await Web.Environment_());
        Web.Prepare(view.CoreWebView2, text =>
        {
            using var message = JsonDocument.Parse(text);
            if (message.RootElement.GetProperty("type").GetString() == "ready")
            {
                ready = true;
                Run(Seen ? "skyzicBar.seen(true)" : "skyzicBar.seen(false)");
            }
            hear(message.RootElement);
        });
        view.CoreWebView2.ProcessFailed += (_, e) =>
        {
            // Lyrics come from this page too, so bring it back.
            if (e.ProcessFailedKind is not (CoreWebView2ProcessFailedKind.RenderProcessExited or CoreWebView2ProcessFailedKind.GpuProcessExited))
                return;
            ready = false;
            Dispatcher.BeginInvoke(view.CoreWebView2.Reload);
        };
        Web.Open(view.CoreWebView2, "bar.html");
        follow.Start();
    }

    public void Run(string code)
    {
        if (ready)
            _ = view.CoreWebView2.ExecuteScriptAsync(code);
    }

    /// <summary>What the page says it's doing, as JSON. For tests.</summary>
    public Task<string> StateAsync() => ready ? view.CoreWebView2.ExecuteScriptAsync("skyzicBar.state()") : Task.FromResult("null");

    public void Arrange(bool visible, string where)
    {
        if (shown == visible && wanted == where)
            return;
        shown = visible;
        wanted = where;
        lookedAt = default;
        Follow();
    }

    // TranslucentTB clears the taskbar in ways Skyzic doesn't, and it should be left to do so.
    void Look()
    {
        if (DateTime.UtcNow - lookedAt < TimeSpan.FromSeconds(10))
            return;
        lookedAt = DateTime.UtcNow;
        var tools = Process.GetProcessesByName("TranslucentTB");
        helped = tools.Length > 0;
        foreach (var tool in tools)
            tool.Dispose();
        var place = wanted != "auto" ? wanted : helped || !StorePackage.Here && Environment.OSVersion.Version.Build < 22000 ? "behind" : "strip";
        if (place == Place)
            return;
        Undock();
        Clear(0, false);
        Place = place;
    }

    // Explorer restarts, moves and repaints the taskbar at will, so keep putting things back.
    void Follow()
    {
        var taskbar = Native.FindWindow("Shell_TrayWnd", null);
        Watch(taskbar);
        if (!shown || taskbar == 0 || !Native.GetWindowRect(taskbar, out var r))
        {
            Undock();
            Clear(taskbar, false);
            PutAway();
            return;
        }
        Look();
        var screen = System.Windows.Forms.Screen.PrimaryScreen!.Bounds;
        if (Place == "strip")
        {
            Dock(screen, r);
            return;
        }
        Clear(taskbar, true);
        if (Native.ScreenIsBusy())
        {
            PutAway();
            return;
        }
        // When the taskbar slides away the waves stay in its place, so it comes back in front of them.
        var (x, y) = Logic.KeepOn(screen, r.Left, r.Top, r.Right - r.Left, r.Bottom - r.Top);
        // Only a topmost window stays above other apps once the taskbar is gone.
        if ((Native.GetWindowLong(handle, Native.GwlExStyle) & Native.WsExTopMost) == 0)
            Native.SetWindowPos(handle, Native.TopMost, 0, 0, 0, 0, Native.SwpNoSize | Native.SwpNoMove | Native.SwpNoActivate);
        Native.SetWindowPos(handle, taskbar, x, y, r.Right - r.Left, r.Bottom - r.Top, Native.SwpNoActivate | Native.SwpShowWindow);
        See(true);
    }

    // Hear about the taskbar moving the moment it happens.
    void Watch(nint taskbar)
    {
        if (taskbar == hooked)
            return;
        if (hook != 0)
            Native.UnhookWinEvent(hook);
        hooked = taskbar;
        hook = taskbar == 0 ? 0 : Native.SetWinEventHook(0x800B, 0x800B, 0, moved, 0, Native.GetWindowThreadProcessId(taskbar, out _), 0);
    }

    void Clear(nint taskbar, bool clear)
    {
        // The Store doesn't allow undocumented ways of changing Windows.
        if (StorePackage.Here)
            return;
        if (helped || !clear && !cleared)
        {
            cleared &= !helped;
            return;
        }
        if (clear)
            Guard.Start();
        cleared = clear;
        if (taskbar == 0)
            taskbar = Native.FindWindow("Shell_TrayWnd", null);
        if (taskbar != 0)
            Native.ClearTaskbar(taskbar, clear);
    }

    void PutAway()
    {
        Native.SetWindowPos(handle, 0, -10000, -10000, 0, 0, Native.SwpNoSize | Native.SwpNoActivate);
        See(false);
    }

    void See(bool seen)
    {
        if (Seen == seen)
            return;
        Seen = seen;
        Run(seen ? "skyzicBar.seen(true)" : "skyzicBar.seen(false)");
        SeenChanged?.Invoke();
    }

    // As a strip, reserve the space so other windows don't cover it.
    void Dock(System.Drawing.Rectangle screen, Native.Rect taskbar)
    {
        var height = Math.Clamp(Math.Min(taskbar.Bottom - taskbar.Top, taskbar.Right - taskbar.Left), 24, screen.Height / 8);
        var data = new Native.AppBarData { Size = (uint)Marshal.SizeOf<Native.AppBarData>(), Window = handle, Edge = 3 };
        if (!docked)
        {
            _ = Native.SHAppBarMessage(0, ref data);
            docked = true;
        }
        // Keep the reserved space during a film or game, or every window would jump when it ends.
        if (Native.ScreenIsBusy())
        {
            PutAway();
            return;
        }
        data.Area = new Native.Rect { Left = screen.Left, Right = screen.Right, Bottom = screen.Bottom, Top = screen.Bottom - height };
        _ = Native.SHAppBarMessage(2, ref data);
        data.Area.Top = data.Area.Bottom - height;
        if (!data.Area.Equals(area))
        {
            area = data.Area;
            _ = Native.SHAppBarMessage(3, ref data);
        }
        var a = data.Area;
        Native.SetWindowPos(handle, Native.TopMost, a.Left, a.Top, a.Right - a.Left, a.Bottom - a.Top, Native.SwpNoActivate | Native.SwpShowWindow);
        See(true);
    }

    void Undock()
    {
        if (!docked)
            return;
        docked = false;
        area = default;
        var data = new Native.AppBarData { Size = (uint)Marshal.SizeOf<Native.AppBarData>(), Window = handle };
        _ = Native.SHAppBarMessage(1, ref data);
    }

    protected override void OnClosed(EventArgs e)
    {
        follow.Stop();
        if (hook != 0)
            Native.UnhookWinEvent(hook);
        Undock();
        Clear(0, false);
        view.Dispose();
        base.OnClosed(e);
    }
}
