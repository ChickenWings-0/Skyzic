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
        public string App { get; } = session.SourceAppUserModelId;
        public bool Playing;
        /// <summary>A chat or a call, not music. Browsers count as one until their tab's name is known.</summary>
        public bool Ignored;
        public int Asked;
        public long StartedAt;
        public Action Forget = () => { };
    }

    readonly object gate = new();
    List<Entry> entries = [];
    Manager? manager;
    Entry? current;
    string? key;
    double length;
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

    // A player that closes and reopens keeps its name but gets a new session, so the list is remade every time.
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
            var old = entries;
            entries = [];
            foreach (var session in sessions)
            {
                try
                {
                    var entry = new Entry(session);
                    entry.Playing = session.GetPlaybackInfo().PlaybackStatus == Status.Playing;
                    entry.Ignored = old.FirstOrDefault(e => e.App == entry.App)?.Ignored ?? Logic.IsBrowser(entry.App);
                    if (entry.Playing)
                        entry.StartedAt = old.FirstOrDefault(e => e.App == entry.App && e.Playing)?.StartedAt ?? Environment.TickCount64;
                    Follow(entry);
                    entries.Add(entry);
                }
                catch (Exception)
                {
                    // It closed while we were looking.
                }
            }
            foreach (var entry in old)
                entry.Forget();
            if (current is not null)
                current = entries.Where(e => e.App == current.App && !e.Ignored).OrderByDescending(e => e.Playing).FirstOrDefault();
            entries.ForEach(e => _ = CheckAsync(e));
        }
        Choose(true);
        ClockChanged?.Invoke();
    }

    // Chats and calls use the same media controls as music, and only their names give them away.
    async Task CheckAsync(Entry entry)
    {
        var mine = Interlocked.Increment(ref entry.Asked);
        var chat = false;
        try
        {
            var info = await entry.Session.TryGetMediaPropertiesAsync();
            chat = Logic.IsChat(entry.App, info?.Title ?? "", info?.Artist ?? "");
        }
        catch (Exception)
        {
            // It closed while we were looking, and the next scan drops it.
        }
        lock (gate)
        {
            if (mine != entry.Asked)
                return;
            entry.Ignored = chat;
        }
        Choose(true);
        ClockChanged?.Invoke();
    }

    void Follow(Entry entry)
    {
        var session = entry.Session;
        void Played(Session s, PlaybackInfoChangedEventArgs e) => Update(entry);
        void Renamed(Session s, MediaPropertiesChangedEventArgs e) => _ = CheckAsync(entry);
        void Moved(Session s, TimelinePropertiesChangedEventArgs e) => Move(entry);
        session.PlaybackInfoChanged += Played;
        session.MediaPropertiesChanged += Renamed;
        session.TimelinePropertiesChanged += Moved;
        entry.Forget = () =>
        {
            try
            {
                session.PlaybackInfoChanged -= Played;
                session.MediaPropertiesChanged -= Renamed;
                session.TimelinePropertiesChanged -= Moved;
            }
            catch (Exception)
            {
                // Already gone along with its player.
            }
        };
    }

    // Many players announce a song first and its length a moment later.
    void Move(Entry entry)
    {
        try
        {
            if (entry == current && Logic.LengthChanged(length, entry.Session.GetTimelineProperties().EndTime.TotalSeconds))
                Choose(true);
        }
        catch (Exception)
        {
            return;
        }
        ClockChanged?.Invoke();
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
            var music = entries.Where(e => !e.Ignored).ToList();
            next = music.Where(e => e.Playing).OrderByDescending(e => e.StartedAt).FirstOrDefault()
                ?? (current is not null && music.Contains(current) ? current : music.FirstOrDefault());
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
                if (!string.IsNullOrWhiteSpace(info?.Title) && !Logic.IsChat(entry.App, info.Title, info.Artist ?? ""))
                {
                    var (artist, album) = Logic.SplitArtist(entry.App, info.Artist ?? "", info.AlbumTitle ?? "");
                    var end = entry.Session.GetTimelineProperties().EndTime.TotalSeconds;
                    // The length isn't part of the id: it's often corrected while the song is already playing.
                    song = new Song($"{entry.App}|{artist}|{info.Title}", info.Title, artist, album, end,
                        Logic.IsBrowser(entry.App), await CoverAsync(info.Thumbnail), entry.App);
                }
            }
            catch (Exception)
            {
                // Treated as nothing playing; the next change tries again.
            }
        }
        lock (gate)
        {
            if (mine != ticket)
                return;
            length = song?.Duration ?? 0;
            var now = $"{song?.Id}|{Math.Round(length)}|{song?.Art?.Length}";
            if (now == key)
                return;
            key = now;
        }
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
            entries.ForEach(e => e.Forget());
            entries.Clear();
            current = null;
        }
        manager = null;
    }
}
