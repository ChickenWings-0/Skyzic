using System.Runtime.InteropServices;
using NAudio.CoreAudioApi;
using NAudio.CoreAudioApi.Interfaces;
using NAudio.Wave;

namespace Skyzic;

/// <summary>
/// Hears the music player, and hands its sound over as small mono chunks. Nothing is kept or sent anywhere.
/// If the player's own sound can't be singled out, it hears everything the speakers play.
/// </summary>
sealed class Sound : IMMNotificationClient, IDisposable
{
    readonly MMDeviceEnumerator devices = new();
    readonly object gate = new();
    readonly System.Threading.Timer timer;
    WasapiLoopbackCapture? everything;
    AppSound? one;
    volatile bool wanted, stale;
    volatile string? app;
    uint refused;

    /// <summary>Base64 16-bit mono samples, and the sample rate. Raised on a background thread.</summary>
    public event Action<string, int>? Heard;
    public string? DeviceName { get; private set; }
    /// <summary>The process being heard, or 0 for everything.</summary>
    public uint Hearing => one?.Process ?? 0;

    public Sound()
    {
        timer = new System.Threading.Timer(_ => Check());
        FindDevice();
        devices.RegisterEndpointNotificationCallback(this);
    }

    public void Listen(bool on, string? appId)
    {
        if (wanted == on && app == appId)
            return;
        wanted = on;
        app = appId;
        // Players open and close their sound as they please, so keep looking for it.
        timer.Change(0, on ? 3000 : Timeout.Infinite);
    }

    void FindDevice()
    {
        try
        {
            using var list = new MMDeviceEnumerator();
            using var device = list.GetDefaultAudioEndpoint(DataFlow.Render, Role.Multimedia);
            DeviceName = device.ID;
        }
        catch (COMException)
        {
            DeviceName = null;
        }
    }

    // Runs in the background, because asking Windows who is making sound takes a moment.
    void Check()
    {
        lock (gate)
        {
            if (!wanted)
            {
                Close();
                return;
            }
            var process = AppSound.Supported ? FindProcess(app) : 0;
            if (process == refused)
                process = 0;
            var good = !stale && (process == 0 ? everything is not null : one is { Alive: true } && one.Process == process);
            if (good)
                return;
            stale = false;
            Close();
            if (process != 0)
            {
                try
                {
                    one = new AppSound(process, (samples, rate) => Heard?.Invoke(Logic.Pack(samples, AppSound.Channels), rate));
                    return;
                }
                catch (Exception e) when (e is COMException or InvalidCastException or TimeoutException)
                {
                    // Windows won't share this one; don't keep asking.
                    refused = process;
                }
            }
            HearEverything();
        }
    }

    void Close()
    {
        one?.Dispose();
        one = null;
        if (everything is null)
            return;
        everything.DataAvailable -= OnData;
        everything.StopRecording();
        everything.Dispose();
        everything = null;
    }

    void HearEverything()
    {
        try
        {
            using var list = new MMDeviceEnumerator();
            everything = new WasapiLoopbackCapture(list.GetDefaultAudioEndpoint(DataFlow.Render, Role.Multimedia));
            everything.DataAvailable += OnData;
            everything.StartRecording();
        }
        catch (COMException)
        {
            // No speaker right now. The next check tries again.
            everything = null;
        }
    }

    // Which process makes this player's sound? Prefers one that is making sound right now.
    static uint FindProcess(string? appId)
    {
        if (string.IsNullOrEmpty(appId))
            return 0;
        try
        {
            using var list = new MMDeviceEnumerator();
            using var device = list.GetDefaultAudioEndpoint(DataFlow.Render, Role.Multimedia);
            var sessions = device.AudioSessionManager.Sessions;
            var best = (Score: 0, Id: 0u);
            for (var i = 0; i < sessions.Count; i++)
            {
                using var session = sessions[i];
                var id = session.GetProcessID;
                if (id == 0)
                    continue;
                var (name, family) = Native.DescribeProcess(id);
                var score = Logic.MatchPlayer(appId, name, family) * 2;
                if (score > 0 && session.State == AudioSessionState.AudioSessionStateActive)
                    score++;
                if (score > best.Score)
                    best = (score, id);
            }
            return best.Id;
        }
        catch (COMException)
        {
            return 0;
        }
    }

    void OnData(object? sender, WaveInEventArgs e)
    {
        if (sender is not WasapiLoopbackCapture from || e.BytesRecorded == 0 || from.WaveFormat.BitsPerSample != 32)
            return;
        var samples = MemoryMarshal.Cast<byte, float>(e.Buffer.AsSpan(0, e.BytesRecorded));
        Heard?.Invoke(Logic.Pack(samples, from.WaveFormat.Channels), from.WaveFormat.SampleRate);
    }

    public void OnDefaultDeviceChanged(DataFlow flow, Role role, string defaultDeviceId)
    {
        if (flow != DataFlow.Render || role != Role.Multimedia)
            return;
        // Windows doesn't allow audio calls from inside this callback.
        Task.Run(() =>
        {
            FindDevice();
            stale = true;
            Check();
        });
    }

    public void OnDeviceStateChanged(string deviceId, DeviceState newState) { }
    public void OnDeviceAdded(string pwstrDeviceId) { }
    public void OnDeviceRemoved(string deviceId) { }
    public void OnPropertyValueChanged(string pwstrDeviceId, PropertyKey key) { }

    public void Dispose()
    {
        wanted = false;
        timer.Dispose();
        Check();
        devices.UnregisterEndpointNotificationCallback(this);
        devices.Dispose();
    }
}
