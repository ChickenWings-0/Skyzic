using System.IO;
using Microsoft.Web.WebView2.Core;

namespace Skyzic;

/// <summary>Sets up a web view that can only load Skyzic's own pages.</summary>
static class Web
{
    const string Host = "app.skyzic.example";
    static Task<CoreWebView2Environment>? environment;

    public static string DataFolder => Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Skyzic");

    public static Task<CoreWebView2Environment> Environment_() => environment ??= CoreWebView2Environment.CreateAsync(null, Path.Combine(DataFolder, "WebView2"),
        new CoreWebView2EnvironmentOptions("--autoplay-policy=no-user-gesture-required --disable-features=CalculateNativeWinOcclusion"));

    public static void Prepare(CoreWebView2 web, Action<string> hear)
    {
        web.SetVirtualHostNameToFolderMapping(Host, Path.Combine(AppContext.BaseDirectory, "web"), CoreWebView2HostResourceAccessKind.Allow);
        var s = web.Settings;
        s.AreDefaultContextMenusEnabled = s.AreDevToolsEnabled = s.IsStatusBarEnabled = s.IsZoomControlEnabled = false;
        s.AreBrowserAcceleratorKeysEnabled = false;
        web.NewWindowRequested += (_, e) => e.Handled = true;
        web.NavigationStarting += (_, e) => e.Cancel = !e.Uri.StartsWith($"https://{Host}/", StringComparison.Ordinal);
        web.WebMessageReceived += (_, e) => hear(e.TryGetWebMessageAsString());
    }

    public static void Open(CoreWebView2 web, string page) => web.Navigate($"https://{Host}/stage/{page}");
}
