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
Check("Hindi and Punjabi are shown in English letters unless turned off", back.LatinLyrics && !JsonSerializer.Deserialize<Settings>("{\"LatinLyrics\":false}")!.LatinLyrics);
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
