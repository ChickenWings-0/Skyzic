using Windows.Media.Control;
using Windows.Storage.Streams;
using Manager = Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager;
using Session = Windows.Media.Control.GlobalSystemMediaTransportControlsSession;
using Status = Windows.Media.Control.GlobalSystemMediaTransportControlsSessionPlaybackStatus;

namespace Skyzic;

/// <summary>Follows whatever is playing, through Windows' own media controls. The most recently started player wins.</summary>
sealed class Media : IDisposable
{
    sealed class Entry(Session session)
    {
        public Session Session { get; } = session;
        public bool Playing;
        public long StartedAt;
    }

    readonly object gate = new();
    readonly Dictionary<string, Entry> entries = [];
    Manager? manager;
    Entry? current;
    string? key;
    int ticket;

    public event Action<Song?>? SongChanged;
    public event Action? ClockChanged;

    public async Task StartAsync()
    {
        manager = await Manager.RequestAsync();
        manager.SessionsChanged += (_, _) => Scan();
        Scan();
    }

    public (double Position, bool Playing) Clock()
    {
        Entry? entry;
        lock (gate)
            entry = current;
        if (entry is null)
            return (0, false);
        try
        {
            var line = entry.Session.GetTimelineProperties();
            var info = entry.Session.GetPlaybackInfo();
            var playing = info.PlaybackStatus == Status.Playing;
            return (Logic.PositionNow(line.Position.TotalSeconds, line.LastUpdatedTime, DateTimeOffset.UtcNow, playing,
                info.PlaybackRate ?? 1, line.EndTime.TotalSeconds), playing);
        }
        catch (Exception)
        {
            // The player closed between two checks.
            return (0, false);
        }
    }

    void Scan()
    {
        IReadOnlyList<Session> sessions;
        try
        {
            sessions = manager!.GetSessions();
        }
        catch (Exception)
        {
            return;
        }
        lock (gate)
        {
            var ids = sessions.Select(s => s.SourceAppUserModelId).ToHashSet();
            foreach (var gone in entries.Keys.Where(k => !ids.Contains(k)).ToList())
                entries.Remove(gone);
            foreach (var session in sessions)
            {
                if (entries.ContainsKey(session.SourceAppUserModelId))
                    continue;
                var entry = new Entry(session);
                entries[session.SourceAppUserModelId] = entry;
                session.PlaybackInfoChanged += (_, _) => Update(entry);
                session.MediaPropertiesChanged += (_, _) => Choose(true);
                session.TimelinePropertiesChanged += (_, _) => ClockChanged?.Invoke();
                Update(entry);
            }
        }
        Choose(false);
    }

    void Update(Entry entry)
    {
        try
        {
            var playing = entry.Session.GetPlaybackInfo().PlaybackStatus == Status.Playing;
            if (playing && !entry.Playing)
                entry.StartedAt = Environment.TickCount64;
            entry.Playing = playing;
        }
        catch (Exception)
        {
            entry.Playing = false;
        }
        Choose(false);
        ClockChanged?.Invoke();
    }

    void Choose(bool refresh)
    {
        Entry? next;
        lock (gate)
        {
            next = entries.Values.Where(e => e.Playing).OrderByDescending(e => e.StartedAt).FirstOrDefault()
                ?? (current is not null && entries.ContainsValue(current) ? current : entries.Values.FirstOrDefault());
            if (next == current && !refresh)
                return;
            current = next;
        }
        _ = ReadAsync(next, Interlocked.Increment(ref ticket));
    }

    async Task ReadAsync(Entry? entry, int mine)
    {
        Song? song = null;
        if (entry is not null)
        {
            try
            {
                var info = await entry.Session.TryGetMediaPropertiesAsync();
                var app = entry.Session.SourceAppUserModelId;
                if (!string.IsNullOrWhiteSpace(info?.Title))
                {
                    var (artist, album) = Logic.SplitArtist(app, info.Artist ?? "", info.AlbumTitle ?? "");
                    var length = entry.Session.GetTimelineProperties().EndTime.TotalSeconds;
                    song = new Song($"{app}|{artist}|{info.Title}|{Math.Round(length)}", info.Title, artist, album, length,
                        Logic.IsBrowser(app), await CoverAsync(info.Thumbnail));
                }
            }
            catch (Exception)
            {
                // Treated as nothing playing; the next change tries again.
            }
        }
        if (mine != Volatile.Read(ref ticket))
            return;
        var now = $"{song?.Id}|{song?.Art?.Length}";
        if (now == key)
            return;
        key = now;
        SongChanged?.Invoke(song);
    }

    static async Task<string?> CoverAsync(IRandomAccessStreamReference? cover)
    {
        if (cover is null)
            return null;
        try
        {
            using var stream = await cover.OpenReadAsync();
            if (stream.Size is 0 or > 20_000_000)
                return null;
            using var reader = new DataReader(stream);
            await reader.LoadAsync((uint)stream.Size);
            var bytes = new byte[stream.Size];
            reader.ReadBytes(bytes);
            return $"data:{(string.IsNullOrEmpty(stream.ContentType) ? "image/png" : stream.ContentType)};base64,{Convert.ToBase64String(bytes)}";
        }
        catch (Exception)
        {
            return null;
        }
    }

    public void Dispose()
    {
        lock (gate)
        {
            entries.Clear();
            current = null;
        }
        manager = null;
    }
}
