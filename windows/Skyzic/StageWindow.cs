using System.Text.Json;
using System.Windows;
using System.Windows.Input;
using System.Windows.Interop;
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
    bool ready;

    public StageWindow(Screen screen, Action<StageWindow, JsonElement> hear)
    {
        this.screen = screen;
        this.hear = hear;
        Title = "Skyzic";
        WindowStyle = WindowStyle.None;
        ResizeMode = ResizeMode.NoResize;
        Topmost = true;
        ShowInTaskbar = false;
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
        Native.SetWindowPos(new WindowInteropHelper(this).Handle, Native.TopMost, b.X, b.Y, b.Width, b.Height, Native.SwpShowWindow);
    }

    public async Task OpenAsync(string query)
    {
        Show();
        Place();
        await view.EnsureCoreWebView2Async(await Web.Environment_());
        Web.Prepare(view.CoreWebView2, text =>
        {
            using var message = JsonDocument.Parse(text);
            ready |= message.RootElement.GetProperty("type").GetString() == "ready";
            hear(this, message.RootElement);
        });
        view.CoreWebView2.ProcessFailed += (_, _) => Close();
        Web.Open(view.CoreWebView2, "index.html" + query);
        Native.SetForegroundWindow(new WindowInteropHelper(this).Handle);
        Activate();
        view.Focus();
    }

    public void Run(string code)
    {
        if (ready)
            _ = view.CoreWebView2.ExecuteScriptAsync(code);
    }

    protected override void OnClosed(EventArgs e)
    {
        ready = false;
        view.Dispose();
        base.OnClosed(e);
    }
}
