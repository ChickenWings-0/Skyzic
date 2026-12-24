using System.Text.Json;
using System.Windows;
using System.Windows.Input;
using System.Windows.Interop;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.Wpf;
using Brushes = System.Windows.Media.Brushes;
using Screen = System.Windows.Forms.Screen;

namespace Skyzic;

/// <summary>The fullscreen show on one monitor.</summary>
sealed class StageWindow : Window
{
    readonly WebView2 view = new() { DefaultBackgroundColor = System.Drawing.Color.Black };
    readonly Screen screen;
    readonly Action<StageWindow, JsonElement> hear;
    bool ready, closed;

    public StageWindow(Screen screen, Action<StageWindow, JsonElement> hear)
    {
        this.screen = screen;
        this.hear = hear;
        Title = "Skyzic";
        WindowStyle = WindowStyle.None;
        ResizeMode = ResizeMode.NoResize;
        Topmost = true;
        ShowInTaskbar = false;
        ShowActivated = !Web.Offscreen;
        if (Web.Offscreen)
            (WindowStartupLocation, Left, Top) = (WindowStartupLocation.Manual, -30000, 0);
        Background = Brushes.Black;
        Cursor = System.Windows.Input.Cursors.None;
        Content = view;
        SourceInitialized += (_, _) => Place();
        // If the page never gets the keyboard, Escape still works.
        PreviewKeyDown += (_, e) =>
        {
            if (e.Key == Key.Escape)
                Run("skyzic.leave()");
        };
    }

    void Place()
    {
        // Real pixels, so it fits exactly on monitors with different scaling.
        var b = screen.Bounds;
        if (Web.Offscreen)
        {
            Native.SetWindowPos(new WindowInteropHelper(this).Handle, 0, -30000, 0, b.Width, b.Height, Native.SwpNoActivate | Native.SwpShowWindow);
            return;
        }
        Native.SetWindowPos(new WindowInteropHelper(this).Handle, Native.TopMost, b.X, b.Y, b.Width, b.Height, Native.SwpShowWindow);
    }

    public async Task OpenAsync(string query)
    {
        Show();
        Place();
        await view.EnsureCoreWebView2Async(await Web.Environment_());
        if (closed)
            return;
        Web.Prepare(view.CoreWebView2, text =>
        {
            using var message = JsonDocument.Parse(text);
            ready |= message.RootElement.GetProperty("type").GetString() == "ready";
            hear(this, message.RootElement);
        });
        view.CoreWebView2.ProcessFailed += (_, e) =>
        {
            // Without its page or the graphics card there is no picture. Anything else recovers by itself.
            if (e.ProcessFailedKind is CoreWebView2ProcessFailedKind.BrowserProcessExited or CoreWebView2ProcessFailedKind.RenderProcessExited
                or CoreWebView2ProcessFailedKind.RenderProcessUnresponsive or CoreWebView2ProcessFailedKind.GpuProcessExited)
                Dispatcher.BeginInvoke(Close);
        };
        Web.Open(view.CoreWebView2, "index.html" + query);
        if (Web.Offscreen)
            return;
        Native.SetForegroundWindow(new WindowInteropHelper(this).Handle);
        Activate();
        view.Focus();
    }

    public void Run(string code)
    {
        if (ready)
            _ = view.CoreWebView2.ExecuteScriptAsync(code);
    }

    /// <summary>What the page says it's doing, as JSON. For tests.</summary>
    public Task<string> StateAsync() => ready ? view.CoreWebView2.ExecuteScriptAsync("skyzic.state()") : Task.FromResult("null");

    protected override void OnClosed(EventArgs e)
    {
        ready = false;
        closed = true;
        view.Dispose();
        base.OnClosed(e);
    }
}
