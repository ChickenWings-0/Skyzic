using System.IO;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;

namespace Skyzic;

/// <summary>Small JSON files on this computer: saved lyrics, and what was set for each song and speaker.</summary>
public sealed class Store(string folder)
{
    readonly Dictionary<string, Dictionary<string, double>> numbers = [];

    string PathOf(string key)
    {
        Directory.CreateDirectory(folder);
        return Path.Combine(folder, Convert.ToHexString(SHA256.HashData(Encoding.UTF8.GetBytes(key)))[..40] + ".json");
    }

    public string? Read(string key)
    {
        try
        {
            var text = File.ReadAllText(PathOf(key));
            using (JsonDocument.Parse(text))
                return text;
        }
        catch (Exception e) when (e is IOException or JsonException or UnauthorizedAccessException)
        {
            return null;
        }
    }

    public void Write(string key, string json)
    {
        try
        {
            File.WriteAllText(PathOf(key), json);
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
            // Not being able to save is never worth stopping the music for.
        }
    }

    Dictionary<string, double> Numbers(string key)
    {
        if (!numbers.TryGetValue(key, out var all))
        {
            try
            {
                all = JsonSerializer.Deserialize<Dictionary<string, double>>(Read("numbers:" + key) ?? "{}");
            }
            catch (JsonException)
            {
                all = null;
            }
            numbers[key] = all ??= [];
        }
        return all;
    }

    public double Get(string key, string name, double otherwise) => Numbers(key).GetValueOrDefault(name, otherwise);

    public void Set(string key, string name, double value)
    {
        Numbers(key)[name] = value;
        Write("numbers:" + key, JsonSerializer.Serialize(Numbers(key)));
    }
}
