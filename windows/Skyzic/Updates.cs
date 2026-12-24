using System.IO;
using System.Net;
using System.Net.Http;
using System.Security.Cryptography;
using System.Text.Json;

namespace Skyzic;

/// <summary>Finds the newest release on GitHub and downloads its installer. Only when someone presses the button.</summary>
public static class Updates
{
    public const string Page = "https://github.com/ChickenWings-0/Skyzic/releases/latest";
#if UPDATE_TEST
    // Only in a build made for testing updates, which never leaves this computer.
    static readonly string Latest = Environment.GetEnvironmentVariable("SKYZIC_UPDATES") + "/latest";
    static readonly string Files = Environment.GetEnvironmentVariable("SKYZIC_UPDATES") + "/";
#else
    const string Latest = "https://api.github.com/repos/ChickenWings-0/Skyzic/releases/latest";
    const string Files = "https://github.com/ChickenWings-0/Skyzic/releases/download/";
#endif

    /// <summary>What to tell the person, and the new version if there is one.</summary>
    public sealed record Result(string Message, string? Newer = null, Installer? Installer = null);

    /// <summary>Where the installer is, and the SHA-256 that GitHub worked out when it was uploaded.</summary>
    public sealed record Installer(string Address, string Sha256);

    public static async Task<Result> CheckAsync(Version current, HttpMessageHandler? handler = null)
    {
        try
        {
            using var web = handler is null ? new HttpClient() : new HttpClient(handler);
            web.Timeout = TimeSpan.FromSeconds(15);
            // GitHub turns away requests that don't name an app.
            web.DefaultRequestHeaders.UserAgent.ParseAdd("Skyzic");
            using var answer = await web.GetAsync(Latest);
            if (answer.StatusCode == HttpStatusCode.NotFound)
                return new("No version has been published yet.");
            if (answer.StatusCode is HttpStatusCode.Forbidden or HttpStatusCode.TooManyRequests)
                return new("GitHub is busy. Try again in an hour.");
            answer.EnsureSuccessStatusCode();
            using var release = JsonDocument.Parse(await answer.Content.ReadAsStringAsync());
            if (Read(release.RootElement.GetProperty("tag_name").GetString()) is not { } newest)
                return new("Couldn't read the newest version. Try again later.");
            return newest > Trim(current)
                ? new($"Version {newest} is ready. You have {Trim(current)}.", newest.ToString(), FindInstaller(release.RootElement))
                : new($"You have the newest version, {Trim(current)}.");
        }
        catch (Exception e) when (e is HttpRequestException or OperationCanceledException or JsonException or KeyNotFoundException or InvalidOperationException)
        {
            return new("Couldn't check. Are you online?");
        }
    }

    // Without a fingerprint to check it against, a file isn't worth running.
    static Installer? FindInstaller(JsonElement release)
    {
        if (!release.TryGetProperty("assets", out var assets) || assets.ValueKind != JsonValueKind.Array)
            return null;
        foreach (var file in assets.EnumerateArray())
        {
            string? Text(string name) => file.TryGetProperty(name, out var v) && v.ValueKind == JsonValueKind.String ? v.GetString() : null;
            if (Text("name") is { } name && name.StartsWith("SkyzicSetup", StringComparison.Ordinal) && name.EndsWith(".exe", StringComparison.Ordinal)
                && Text("browser_download_url") is { } address && address.StartsWith(Files, StringComparison.Ordinal)
                && Text("digest") is { Length: 71 } digest && digest.StartsWith("sha256:", StringComparison.Ordinal))
                return new(address, digest[7..]);
        }
        return null;
    }

    /// <summary>Downloads the installer and returns its path. Throws InvalidDataException if it isn't exactly the published file.</summary>
    public static async Task<string> DownloadAsync(Installer installer, string folder, IProgress<double> progress, CancellationToken stop, HttpMessageHandler? handler = null)
    {
        Directory.CreateDirectory(folder);
        var path = Path.Combine(folder, "SkyzicSetup.exe");
        try
        {
            using var web = handler is null ? new HttpClient() : new HttpClient(handler);
            web.DefaultRequestHeaders.UserAgent.ParseAdd("Skyzic");
            using var answer = await web.GetAsync(installer.Address, HttpCompletionOption.ResponseHeadersRead, stop);
            answer.EnsureSuccessStatusCode();
            using var hash = IncrementalHash.CreateHash(HashAlgorithmName.SHA256);
            await using (var from = await answer.Content.ReadAsStreamAsync(stop))
            await using (var to = File.Create(path))
            {
                var total = answer.Content.Headers.ContentLength ?? 0;
                var part = new byte[1 << 17];
                long done = 0;
                while (true)
                {
                    // A connection that goes quiet would otherwise be waited for forever.
                    using var quiet = CancellationTokenSource.CreateLinkedTokenSource(stop);
                    quiet.CancelAfter(TimeSpan.FromSeconds(30));
                    var n = await from.ReadAsync(part, quiet.Token);
                    if (n == 0)
                        break;
                    hash.AppendData(part, 0, n);
                    await to.WriteAsync(part.AsMemory(0, n), stop);
                    done += n;
                    if (total > 0)
                        progress.Report((double)done / total);
                }
            }
            if (!Convert.ToHexString(hash.GetHashAndReset()).Equals(installer.Sha256, StringComparison.OrdinalIgnoreCase))
                throw new InvalidDataException("The download isn't the published file.");
            return path;
        }
        catch
        {
            File.Delete(path);
            throw;
        }
    }

    /// <summary>"v0.2.0" to a version, or null if it isn't one.</summary>
    static Version? Read(string? tag) => Version.TryParse((tag ?? "").Trim().TrimStart('v', 'V'), out var v) ? Trim(v) : null;

    public static Version Trim(Version v) => new(v.Major, v.Minor, Math.Max(0, v.Build));
}
