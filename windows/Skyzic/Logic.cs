// The parts with no Windows in them, so they can be tested anywhere.

using System.IO;
using System.Text.Json;
using System.Text.Json.Serialization;

namespace Skyzic;

public sealed class Settings
{
    public string Hotkey { get; set; } = "Ctrl+Alt+L";
    public string WaveHotkey { get; set; } = "Ctrl+Alt+K";
    public bool OnlineLyrics { get; set; } = true;
    public bool LatinLyrics { get; set; } = true;
    public bool StartWithWindows { get; set; }

    public bool StageIdle { get; set; } = true;
    public int StageIdleMinutes { get; set; } = 5;
    public string StageMonitors { get; set; } = "primary";
    public string StageStyle { get; set; } = "auto";
    public bool StageCalm { get; set; }

    public bool WaveEnabled { get; set; } = true;
    /// <summary>"behind" draws behind a see-through taskbar; "strip" is Skyzic's own strip, for a hidden taskbar.</summary>
    public string WavePlace { get; set; } = "behind";
    public string WavePattern { get; set; } = "smooth";
    public int WaveTransparency { get; set; } = 35;
    public int WaveHeight { get; set; } = 100;
    public int WaveStrength { get; set; } = 90;
    public int WaveTint { get; set; } = 35;
    public string WaveReact { get; set; } = "mix";
    public int WaveSensitivity { get; set; } = 100;
    public string WaveBpmMode { get; set; } = "auto";
    public int WaveBpm { get; set; } = 110;
    public string WaveColor { get; set; } = "album";
    public string WaveColorOne { get; set; } = "#ff3d2e";
    public string WaveColorTwo { get; set; } = "#ffd9a0";
    public string WavePaused { get; set; } = "normal";
    public int WaveFps { get; set; } = 60;

    static readonly JsonSerializerOptions Format = new() { WriteIndented = true, DefaultIgnoreCondition = JsonIgnoreCondition.Never };

    public static Settings Load(string path)
    {
        try
        {
            return Clean(JsonSerializer.Deserialize<Settings>(File.ReadAllText(path)) ?? new Settings());
        }
        catch (Exception e) when (e is IOException or JsonException or UnauthorizedAccessException)
        {
            return new Settings();
        }
    }

    public void Save(string path)
    {
        Directory.CreateDirectory(Path.GetDirectoryName(path)!);
        // Write beside it, then swap, so a crash can't leave half a file.
        var fresh = path + ".new";
        File.WriteAllText(fresh, JsonSerializer.Serialize(this, Format));
        File.Move(fresh, path, true);
    }

    static Settings Clean(Settings s)
    {
        s.StageIdleMinutes = Math.Clamp(s.StageIdleMinutes, 1, 120);
        s.WaveBpm = Math.Clamp(s.WaveBpm, 30, 240);
        s.WaveFps = Math.Clamp(s.WaveFps, 15, 240);
        s.WaveTransparency = Math.Clamp(s.WaveTransparency, 0, 100);
        return s;
    }

    /// <summary>The names stage/bar.js expects.</summary>
    public string ForBar(string? accent) => JsonSerializer.Serialize(new
    {
        enabled = WaveEnabled, pattern = WavePattern, transparency = WaveTransparency, height = WaveHeight, strength = WaveStrength,
        tint = WaveTint, react = WaveReact, sensitivity = WaveSensitivity, bpmMode = WaveBpmMode, bpm = WaveBpm, color = WaveColor,
        colorOne = WaveColorOne, colorTwo = WaveColorTwo, accent, paused = WavePaused, fps = WaveFps, online = OnlineLyrics,
    });
}

public sealed record Song(string Id, string Title, string Artist, string Album, double Duration, bool Browser, string? Art);

public static class Logic
{
    static readonly string[] Browsers = ["chrome", "msedge", "firefox", "brave", "opera", "vivaldi", "arc", "zen", "308046B0AF4A39CB"];

    public static bool IsBrowser(string appId) => Browsers.Any(b => appId.Contains(b, StringComparison.OrdinalIgnoreCase));

    /// <summary>Players report a position and when it was true. Work out where the song is now.</summary>
    public static double PositionNow(double reported, DateTimeOffset at, DateTimeOffset now, bool playing, double rate, double end)
    {
        // Some players never fill in the time, which would put the song years ahead.
        var passed = playing && at.Year > 2000 ? Math.Max(0, (now - at).TotalSeconds) * (rate > 0 ? rate : 1) : 0;
        var position = reported + passed;
        return end > 0 ? Math.Min(position, end) : position;
    }

    /// <summary>Apple Music for Windows puts "Artist — Album" in the artist field.</summary>
    public static (string Artist, string Album) SplitArtist(string appId, string artist, string album)
    {
        var cut = artist.IndexOf(" — ", StringComparison.Ordinal);
        return appId.Contains("AppleMusic", StringComparison.OrdinalIgnoreCase) && cut > 0
            ? (artist[..cut], string.IsNullOrEmpty(album) ? artist[(cut + 3)..] : album)
            : (artist, album);
    }

    /// <summary>Mix any number of channels to one, as 16-bit samples in base64 for the web page.</summary>
    public static string Pack(ReadOnlySpan<float> samples, int channels)
    {
        var frames = samples.Length / channels;
        var bytes = new byte[frames * 2];
        for (var i = 0; i < frames; i++)
        {
            var sum = 0f;
            for (var c = 0; c < channels; c++)
                sum += samples[i * channels + c];
            var v = (short)(Math.Clamp(sum / channels, -1f, 1f) * 32767);
            bytes[i * 2] = (byte)v;
            bytes[i * 2 + 1] = (byte)(v >> 8);
        }
        return Convert.ToBase64String(bytes);
    }

    /// <summary>"Ctrl+Alt+L" to the numbers RegisterHotKey wants. Null if it isn't a usable shortcut.</summary>
    public static (uint Modifiers, uint Key)? ParseHotkey(string? text)
    {
        uint mods = 0, key = 0;
        foreach (var part in (text ?? "").Split('+', StringSplitOptions.TrimEntries | StringSplitOptions.RemoveEmptyEntries))
        {
            switch (part.ToLowerInvariant())
            {
                case "alt": mods |= 1; break;
                case "ctrl": mods |= 2; break;
                case "shift": mods |= 4; break;
                case "win": mods |= 8; break;
                default:
                    if (part.Length == 1 && char.IsAsciiLetterOrDigit(part[0]))
                        key = char.ToUpperInvariant(part[0]);
                    else if (part.Length is 2 or 3 && part[0] is 'F' or 'f' && uint.TryParse(part[1..], out var f) && f is >= 1 and <= 24)
                        key = 0x6F + f;
                    else
                        return null;
                    break;
            }
        }
        return key != 0 && (mods & ~4u) != 0 ? (mods, key) : null;
    }
}
