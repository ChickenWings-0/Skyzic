using System.Runtime.InteropServices;
using NAudio.CoreAudioApi;
using NAudio.CoreAudioApi.Interfaces;
using NAudio.Wave;

namespace Skyzic;

/// <summary>Hears what the speakers play, and hands it over as small mono chunks. Nothing is kept or sent anywhere.</summary>
sealed class Sound : IMMNotificationClient, IDisposable
{
    readonly MMDeviceEnumerator devices = new();
    readonly object gate = new();
    WasapiLoopbackCapture? capture;
    bool wanted;

    /// <summary>Base64 16-bit mono samples, and the sample rate. Raised on a background thread.</summary>
    public event Action<string, int>? Heard;
    public string? DeviceName { get; private set; }

    public Sound() => devices.RegisterEndpointNotificationCallback(this);

    public void Listen(bool on)
    {
        lock (gate)
        {
            if (wanted == on && capture is not null == on)
                return;
            wanted = on;
            Restart();
        }
    }

    void Restart()
    {
        var old = capture;
        capture = null;
        if (old is not null)
        {
            old.DataAvailable -= OnData;
            old.StopRecording();
            old.Dispose();
        }
        if (!wanted)
            return;
        try
        {
            var device = devices.GetDefaultAudioEndpoint(DataFlow.Render, Role.Multimedia);
            DeviceName = device.ID;
            capture = new WasapiLoopbackCapture(device);
            capture.DataAvailable += OnData;
            capture.StartRecording();
        }
        catch (COMException)
        {
            // No speaker right now. A device change will try again.
            capture = null;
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
            lock (gate)
                Restart();
        });
    }

    public void OnDeviceStateChanged(string deviceId, DeviceState newState) { }
    public void OnDeviceAdded(string pwstrDeviceId) { }
    public void OnDeviceRemoved(string deviceId) { }
    public void OnPropertyValueChanged(string pwstrDeviceId, PropertyKey key) { }

    public void Dispose()
    {
        lock (gate)
        {
            wanted = false;
            Restart();
        }
        devices.UnregisterEndpointNotificationCallback(this);
        devices.Dispose();
    }
}
