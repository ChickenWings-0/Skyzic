using System.Text.Json;
using Skyzic;

var failed = 0;
void Check(string what, bool ok)
{
    Console.WriteLine($"  {(ok ? "ok   " : "FAIL ")} {what}");
    if (!ok)
        failed++;
}

var now = DateTimeOffset.UtcNow;
Check("position moves on while playing", Math.Abs(Logic.PositionNow(10, now.AddSeconds(-3), now, true, 1, 200) - 13) < 0.001);
Check("position holds while paused", Logic.PositionNow(10, now.AddSeconds(-3), now, false, 1, 200) == 10);
Check("a player with no timestamp doesn't jump years ahead", Logic.PositionNow(10, default, now, true, 1, 200) == 10);
Check("position never passes the end", Logic.PositionNow(190, now.AddSeconds(-60), now, true, 1, 200) == 200);
Check("faster playback counts faster", Math.Abs(Logic.PositionNow(0, now.AddSeconds(-4), now, true, 1.5, 200) - 6) < 0.001);

Check("browsers are recognised", Logic.IsBrowser("Brave.UserData.Default") && Logic.IsBrowser("MSEdge") && Logic.IsBrowser("308046B0AF4A39CB"));
Check("music apps aren't browsers", !Logic.IsBrowser("Spotify.exe") && !Logic.IsBrowser("AppleInc.AppleMusicWin_nzyj5cx40ttqa!App"));
Check("Apple Music's joined field is split", Logic.SplitArtist("AppleInc.AppleMusicWin", "Paper Lanterns — Night Bus", "") == ("Paper Lanterns", "Night Bus"));
Check("other players' artists are left alone", Logic.SplitArtist("Spotify.exe", "A — B", "C") == ("A — B", "C"));

Check("chat and call tabs aren't music", new[] { "(22) WhatsApp", "WhatsApp", "\u200e(3) WhatsApp", "Meet - abc-defg-hij", "Google Meet", "(1) Discord | #general | Friends", "Standup | Microsoft Teams", "Zoom Meeting", "Telegram Web" }
    .All(t => Logic.IsChat("Chrome", t, "")) && Logic.IsChat("MSEdge", "Anything", "web.whatsapp.com") && Logic.IsChat("MSEdge", "Anything", "https://meet.google.com/"));
Check("chat apps aren't music", Logic.IsChat("5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App", "Voice message", "") && Logic.IsChat("com.squirrel.Discord.Discord", "x", ""));
Check("songs that share a chat app's name still count", !Logic.IsChat("Chrome", "Discord", "The Living Tombstone") && !Logic.IsChat("Spotify.exe", "Telegram", "")
    && !Logic.IsChat("Chrome", "Meet Me Halfway", "") && !Logic.IsChat("Chrome", "WhatsApp Status Song 2026 - YouTube", "") && !Logic.IsChat("Chrome", "Tum Hi Ho", "T-Series"));

Check("a player's own process is found", Logic.MatchPlayer("Spotify.exe", "Spotify.exe", null) == 3 && Logic.MatchPlayer("MSEdge", "msedge.exe", null) == 3
    && Logic.MatchPlayer("308046B0AF4A39CB", "firefox.exe", null) == 3 && Logic.MatchPlayer("Brave.UserData.Default", "brave.exe", null) > 0);
Check("Store apps are found by their package", Logic.MatchPlayer("AppleInc.AppleMusicWin_nzyj5cx40ttqa!App", "AMPLibraryAgent.exe", "AppleInc.AppleMusicWin_nzyj5cx40ttqa") == 3);
Check("other apps aren't mistaken for the player", Logic.MatchPlayer("MSEdge", "msedgewebview2.exe", null) == 0 && Logic.MatchPlayer("Spotify.exe", "Discord.exe", null) == 0
    && Logic.MatchPlayer("Arc", "SearchHost.exe", null) == 0 && Logic.MatchPlayer("Spotify.exe", "", null) == 0);
Check("a late song length counts, a growing live stream doesn't", Logic.LengthChanged(0, 213) && Logic.LengthChanged(180, 213) && !Logic.LengthChanged(213, 213.4) && !Logic.LengthChanged(213, 0) && !Logic.LengthChanged(5000, 5010));

var screen = new System.Drawing.Rectangle(0, 0, 2560, 1440);
Check("waves stay on screen when the taskbar slides away", Logic.KeepOn(screen, 0, 1438, 2560, 60) == (0, 1380) && Logic.KeepOn(screen, 0, -58, 2560, 60) == (0, 0)
    && Logic.KeepOn(screen, 2558, 0, 60, 1440) == (2500, 0) && Logic.KeepOn(screen, 0, 1380, 2560, 60) == (0, 1380));

async Task<Updates.Result> Ask(string have, string body, int status = 200) => await Updates.CheckAsync(Version.Parse(have), new FakeGitHub(status, body));
Check("a newer version is offered", (await Ask("0.1.0.0", """{"tag_name":"v0.2.0"}""")).Newer == "0.2.0" && (await Ask("0.9.0", """{"tag_name":"0.10"}""")).Newer == "0.10.0");
Check("the same or an older version isn't", (await Ask("0.2.0.0", """{"tag_name":"v0.2.0"}""")).Newer is null && (await Ask("0.3.0", """{"tag_name":"v0.2.0"}""")).Newer is null);
Check("no release, a busy GitHub and nonsense are explained", (await Ask("0.1.0", "{}", 404)).Message.StartsWith("No version") && (await Ask("0.1.0", "{}", 403)).Message.StartsWith("GitHub is busy")
    && (await Ask("0.1.0", "<html>")).Newer is null && (await Ask("0.1.0", "{}")).Newer is null && (await Ask("0.1.0", """{"tag_name":"banana"}""")).Newer is null && (await Ask("0.1.0", "", 500)).Message.StartsWith("Couldn't check"));

var bytes = System.Text.Encoding.UTF8.GetBytes("pretend installer");
var print = Convert.ToHexString(System.Security.Cryptography.SHA256.HashData(bytes)).ToLowerInvariant();
string Release(string address, string digest) => "{'tag_name':'v0.9.0','assets':[{'name':'Skyzic-0.9.0-x64-portable.zip','browser_download_url':'x','digest':null},{'name':'SkyzicSetup-0.9.0-x64.exe','browser_download_url':'ADDRESS','digest':DIGEST}]}".Replace('\'', '"').Replace("ADDRESS", address).Replace("DIGEST", digest);
const string Real = "https://github.com/ChickenWings-0/Skyzic/releases/download/v0.9.0/SkyzicSetup-0.9.0-x64.exe";
Check("the installer is found with its fingerprint", (await Ask("0.2.0", Release(Real, $"\"sha256:{print}\""))).Installer == new Updates.Installer(Real, print));
Check("a file from elsewhere or without a fingerprint isn't used", (await Ask("0.2.0", Release("https://example.com/SkyzicSetup.exe", $"\"sha256:{print}\""))) is { Newer: "0.9.0", Installer: null }
    && (await Ask("0.2.0", Release(Real, "null"))) is { Newer: "0.9.0", Installer: null });
var inbox = Directory.CreateTempSubdirectory("skyzic-update").FullName;
async Task<string?> Fetch(string sha, int status = 200, bool cancel = false)
{
    try { return await Updates.DownloadAsync(new(Real, sha), inbox, new Progress<double>(), new CancellationToken(cancel), new FakeGitHub(status, "pretend installer")); }
    catch (Exception e) when (e is InvalidDataException or HttpRequestException or OperationCanceledException) { return null; }
}
Check("the published installer is kept", await Fetch(print) is { } got && File.ReadAllText(got) == "pretend installer");
Check("a changed, missing or cancelled download leaves nothing behind", await Fetch(new string('0', 64)) is null && !Directory.EnumerateFiles(inbox).Any()
    && await Fetch(print, 404) is null && await Fetch(print, cancel: true) is null && !Directory.EnumerateFiles(inbox).Any());
Directory.Delete(inbox, true);

Check("shortcuts are read", Logic.ParseHotkey("Ctrl+Alt+L") == (3u, 'L') && Logic.ParseHotkey("ctrl + shift + F9") == (6u, 0x78u));
Check("plain letters can't be shortcuts", Logic.ParseHotkey("L") is null && Logic.ParseHotkey("Shift+L") is null);
Check("nonsense isn't a shortcut", Logic.ParseHotkey("Ctrl+Banana") is null && Logic.ParseHotkey("") is null && Logic.ParseHotkey("Ctrl") is null);

var packed = Convert.FromBase64String(Logic.Pack([1f, 0f, -1f, -1f, 0.5f, 0.5f], 2));
Check("stereo is mixed to mono", packed.Length == 6 && BitConverter.ToInt16(packed, 0) == 16383 && BitConverter.ToInt16(packed, 2) == -32767 && BitConverter.ToInt16(packed, 4) == 16383);

var folder = Directory.CreateTempSubdirectory("skyzic-test").FullName;
var path = Path.Combine(folder, "deep", "settings.json");
new Settings { WavePattern = "liquid", StageIdleMinutes = 9 }.Save(path);
var back = Settings.Load(path);
Check("settings survive a restart", back.WavePattern == "liquid" && back.StageIdleMinutes == 9);
Check("the show closes easily unless told to stay", !new Settings().StageStay && JsonSerializer.Deserialize<Settings>("{\"StageStay\":true}")!.StageStay);
Check("Hindi and Punjabi are shown in English letters unless turned off", back.LatinLyrics && !JsonSerializer.Deserialize<Settings>("{\"LatinLyrics\":false}")!.LatinLyrics);
Check("the terminal show picks a style, and stays offline when asked", Logic.TerminalWords(new Settings()).SequenceEqual(["--style", "auto"])
    && Logic.TerminalWords(new Settings { TerminalStyle = "5", OnlineLyrics = false }).SequenceEqual(["--style", "5", "--offline"]));
Check("calm mode keeps the terminal show calm", Logic.TerminalWords(new Settings { TerminalStyle = "2", StageCalm = true }).SequenceEqual(["--style", "1"]));
Check("Windows Terminal gets one command, whatever the folder is called", Logic.InWindowsTerminal(@"C:\a;b\beatscope.exe", "--demo") is [.., @"C:\a\;b\beatscope.exe", "--demo"]);
File.WriteAllText(path, "{ broken");
Check("broken settings fall back to defaults", Settings.Load(path).StageIdleMinutes == 5);
File.WriteAllText(path, """{"StageIdleMinutes": -4, "WaveFps": 9999}""");
Check("silly values are corrected", Settings.Load(path) is { StageIdleMinutes: 1, WaveFps: 240 });
using (var bar = JsonDocument.Parse(new Settings().ForBar("#112233")))
    Check("the page gets the names it expects", new[] { "enabled", "pattern", "transparency", "height", "strength", "tint", "react", "sensitivity", "bpmMode", "bpm", "color", "colorOne", "colorTwo", "accent", "paused", "fps", "online" }
        .All(n => bar.RootElement.TryGetProperty(n, out _)));

var store = new Store(Path.Combine(folder, "library"));
store.Set("song", "delay", 0.15);
store.Write("lyrics:x", """{"at":1}""");
var again = new Store(Path.Combine(folder, "library"));
Check("timing and lyrics are kept", again.Get("song", "delay", 0) == 0.15 && again.Read("lyrics:x") == """{"at":1}""");
Check("unknown keys are just empty", again.Read("nope") is null && again.Get("nope", "delay", 7) == 7);
Directory.Delete(folder, true);

Console.WriteLine(failed == 0 ? "\nAll passed" : $"\n{failed} failed");
return failed == 0 ? 0 : 1;

sealed class FakeGitHub(int status, string body) : HttpMessageHandler
{
    protected override Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken stop) =>
        Task.FromResult(new HttpResponseMessage((System.Net.HttpStatusCode)status) { Content = new StringContent(body) });
}
