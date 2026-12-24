using System.Runtime.InteropServices;
using System.Text.Json;
using System.Windows;
using System.Windows.Interop;
using System.Windows.Threading;
using Microsoft.Web.WebView2.Wpf;
using Brushes = System.Windows.Media.Brushes;

namespace Skyzic;

/// <summary>
/// The waves. Either tucked behind a see-through taskbar, or as Skyzic's own strip at the bottom edge
/// for people who hide the taskbar. This page also finds lyrics and colors for the whole app.
/// </summary>
sealed class BarWindow : Window
{
    readonly WebView2CompositionControl view = new() { DefaultBackgroundColor = System.Drawing.Color.Transparent };
    readonly DispatcherTimer follow = new() { Interval = TimeSpan.FromMilliseconds(500) };
    readonly Action<JsonElement> hear;
    string place = "behind";
    bool ready, shown, docked;
    nint handle;

    public BarWindow(Action<JsonElement> hear)
    {
        this.hear = hear;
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
            ready |= message.RootElement.GetProperty("type").GetString() == "ready";
            hear(message.RootElement);
        });
        Web.Open(view.CoreWebView2, "bar.html");
        follow.Start();
    }

    public void Run(string code)
    {
        if (ready)
            _ = view.CoreWebView2.ExecuteScriptAsync(code);
    }

    public void Arrange(bool visible, string where)
    {
        if (place != where)
        {
            Undock();
            Restore();
        }
        shown = visible;
        place = where;
        Follow();
    }

    // Explorer restarts, moves and repaints the taskbar at will, so keep putting things back.
    void Follow()
    {
        var taskbar = Native.FindWindow("Shell_TrayWnd", null);
        if (!shown || taskbar == 0 || !Native.GetWindowRect(taskbar, out var r))
        {
            Undock();
            Restore();
            Native.SetWindowPos(handle, 0, -10000, -10000, 0, 0, Native.SwpNoSize | Native.SwpNoActivate);
            return;
        }
        if (place == "strip")
        {
            Dock(r.Bottom - r.Top);
            return;
        }
        Undock();
        Native.ClearTaskbar(taskbar, true);
        Native.SetWindowPos(handle, taskbar, r.Left, r.Top, r.Right - r.Left, r.Bottom - r.Top, Native.SwpNoActivate | Native.SwpShowWindow);
    }

    static void Restore()
    {
        var taskbar = Native.FindWindow("Shell_TrayWnd", null);
        if (taskbar != 0)
            Native.ClearTaskbar(taskbar, false);
    }

    // As a strip, reserve the space so other windows don't cover it.
    void Dock(int height)
    {
        var data = new Native.AppBarData { Size = (uint)Marshal.SizeOf<Native.AppBarData>(), Window = handle, Edge = 3 };
        if (!docked)
        {
            _ = Native.SHAppBarMessage(0, ref data);
            docked = true;
        }
        var screen = System.Windows.Forms.Screen.PrimaryScreen!.Bounds;
        data.Area = new Native.Rect { Left = screen.Left, Right = screen.Right, Bottom = screen.Bottom, Top = screen.Bottom - Math.Max(24, height) };
        _ = Native.SHAppBarMessage(2, ref data);
        data.Area.Top = data.Area.Bottom - Math.Max(24, height);
        _ = Native.SHAppBarMessage(3, ref data);
        var a = data.Area;
        Native.SetWindowPos(handle, Native.TopMost, a.Left, a.Top, a.Right - a.Left, a.Bottom - a.Top, Native.SwpNoActivate | Native.SwpShowWindow);
    }

    void Undock()
    {
        if (!docked)
            return;
        docked = false;
        var data = new Native.AppBarData { Size = (uint)Marshal.SizeOf<Native.AppBarData>(), Window = handle };
        _ = Native.SHAppBarMessage(1, ref data);
    }

    protected override void OnClosed(EventArgs e)
    {
        follow.Stop();
        Undock();
        Restore();
        view.Dispose();
        base.OnClosed(e);
    }
}
