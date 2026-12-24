using System.Net;
using System.Net.Http;
using System.Text.Json;

namespace Skyzic;

/// <summary>Asks GitHub for the newest release. Only when someone presses the button, and nothing is installed by itself.</summary>
public static class Updates
{
    public const string Page = "https://github.com/ChickenWings-0/Skyzic/releases/latest";
    const string Latest = "https://api.github.com/repos/ChickenWings-0/Skyzic/releases/latest";

    /// <summary>What to tell the person, and the new version if there is one.</summary>
    public sealed record Result(string Message, string? Newer = null);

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
                ? new($"Version {newest} is ready. You have {Trim(current)}.", newest.ToString())
                : new($"You have the newest version, {Trim(current)}.");
        }
        catch (Exception e) when (e is HttpRequestException or OperationCanceledException or JsonException or KeyNotFoundException or InvalidOperationException)
        {
            return new("Couldn't check. Are you online?");
        }
    }

    /// <summary>"v0.2.0" to a version, or null if it isn't one.</summary>
    static Version? Read(string? tag) => Version.TryParse((tag ?? "").Trim().TrimStart('v', 'V'), out var v) ? Trim(v) : null;

    public static Version Trim(Version v) => new(v.Major, v.Minor, Math.Max(0, v.Build));
}
