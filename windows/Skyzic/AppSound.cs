using System.Runtime.InteropServices;

namespace Skyzic;

/// <summary>Hears one app and the processes it started, and nothing else. Needs Windows 11.</summary>
sealed class AppSound : IDisposable
{
    public const int Channels = 2;
    const int Rate = 48000;

    public static bool Supported { get; } = OperatingSystem.IsWindowsVersionAtLeast(10, 0, 20348);

    public delegate void Listener(ReadOnlySpan<float> samples, int rate);

    readonly Listener heard;
    readonly AutoResetEvent arrived = new(false);
    readonly Thread thread;
    volatile bool stop;

    public uint Process { get; }
    public bool Alive => thread.IsAlive;

    public AppSound(uint process, Listener heard)
    {
        Process = process;
        this.heard = heard;
        var opened = new TaskCompletionSource();
        thread = new Thread(() => Run(opened)) { IsBackground = true, Name = "Skyzic sound" };
        thread.SetApartmentState(ApartmentState.MTA);
        thread.Start();
        opened.Task.GetAwaiter().GetResult();
    }

    void Run(TaskCompletionSource opened)
    {
        IAudioClient? client = null;
        try
        {
            client = Activate(Process);
            // 32-bit float stereo; Windows converts whatever the app plays.
            var format = new WaveFormat { Tag = 3, Channels = Channels, Rate = Rate, BytesPerSecond = Rate * Channels * 4, Align = Channels * 4, Bits = 32 };
            // Loopback, event driven, convert, good conversion.
            const uint flags = 0x00020000 | 0x00040000 | 0x80000000 | 0x08000000;
            Marshal.ThrowExceptionForHR(client.Initialize(0, flags, 200_000, 0, ref format, 0));
            Marshal.ThrowExceptionForHR(client.SetEventHandle(arrived.SafeWaitHandle.DangerousGetHandle()));
            Marshal.ThrowExceptionForHR(client.GetService(typeof(IAudioCaptureClient).GUID, out var service));
            var capture = (IAudioCaptureClient)service;
            Marshal.ThrowExceptionForHR(client.Start());
            opened.SetResult();
            while (!stop)
            {
                arrived.WaitOne(200);
                while (!stop && capture.GetNextPacketSize(out var waiting) == 0 && waiting > 0)
                {
                    if (capture.GetBuffer(out var data, out var frames, out var state, out _, out _) != 0)
                        return;
                    Deliver(data, (int)frames * Channels, (state & 2) != 0);
                    _ = capture.ReleaseBuffer(frames);
                }
            }
            _ = client.Stop();
        }
        catch (Exception e)
        {
            // After opening, the check in Sound notices that this thread ended.
            opened.TrySetException(e);
        }
        finally
        {
            if (client is not null)
                Marshal.ReleaseComObject(client);
        }
    }

    unsafe void Deliver(nint data, int count, bool silent) =>
        heard(silent ? new float[count] : new ReadOnlySpan<float>((void*)data, count), Rate);

    static unsafe IAudioClient Activate(uint process)
    {
        var target = new Target { Type = 1, Process = process, Mode = 0 };
        // A PROPVARIANT holding a blob.
        var wrapped = new Blob { Kind = 65, Size = (uint)sizeof(Target), Data = (nint)(&target) };
        var done = new Done();
        Marshal.ThrowExceptionForHR(ActivateAudioInterfaceAsync(@"VAD\Process_Loopback", typeof(IAudioClient).GUID, (nint)(&wrapped), done, out var operation));
        if (!done.Finished.Wait(5000))
            throw new TimeoutException();
        Marshal.ThrowExceptionForHR(operation.GetActivateResult(out var result, out var client));
        Marshal.ThrowExceptionForHR(result);
        return (IAudioClient)client;
    }

    public void Dispose()
    {
        stop = true;
        arrived.Set();
        thread.Join(1000);
    }

    [StructLayout(LayoutKind.Sequential)]
    struct Target { public int Type; public uint Process; public int Mode; }

    [StructLayout(LayoutKind.Explicit, Size = 24)]
    struct Blob { [FieldOffset(0)] public ushort Kind; [FieldOffset(8)] public uint Size; [FieldOffset(16)] public nint Data; }

    [StructLayout(LayoutKind.Sequential, Pack = 2)]
    struct WaveFormat { public ushort Tag, Channels; public uint Rate, BytesPerSecond; public ushort Align, Bits, Extra; }

    sealed class Done : IActivateAudioInterfaceCompletionHandler
    {
        public ManualResetEventSlim Finished { get; } = new();
        public void ActivateCompleted(IActivateAudioInterfaceAsyncOperation operation) => Finished.Set();
    }

    [DllImport("mmdevapi.dll", CharSet = CharSet.Unicode, ExactSpelling = true)]
    static extern int ActivateAudioInterfaceAsync(string device, in Guid type, nint options, IActivateAudioInterfaceCompletionHandler done,
        out IActivateAudioInterfaceAsyncOperation operation);

    [ComImport, Guid("41D949AB-9862-444A-80F6-C261334DA5EB"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IActivateAudioInterfaceCompletionHandler
    {
        void ActivateCompleted(IActivateAudioInterfaceAsyncOperation operation);
    }

    [ComImport, Guid("72A22D78-CDE4-431D-B8CC-843A71199B6D"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IActivateAudioInterfaceAsyncOperation
    {
        [PreserveSig] int GetActivateResult(out int result, [MarshalAs(UnmanagedType.IUnknown)] out object client);
    }

    [ComImport, Guid("1CB9AD4C-DBFA-4C32-B178-C2F568A703B2"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IAudioClient
    {
        [PreserveSig] int Initialize(int shareMode, uint flags, long buffer, long period, ref WaveFormat format, nint session);
        [PreserveSig] int GetBufferSize(out uint frames);
        [PreserveSig] int GetStreamLatency(out long latency);
        [PreserveSig] int GetCurrentPadding(out uint frames);
        [PreserveSig] int IsFormatSupported(int shareMode, ref WaveFormat format, out nint closest);
        [PreserveSig] int GetMixFormat(out nint format);
        [PreserveSig] int GetDevicePeriod(out long normal, out long least);
        [PreserveSig] int Start();
        [PreserveSig] int Stop();
        [PreserveSig] int Reset();
        [PreserveSig] int SetEventHandle(nint handle);
        [PreserveSig] int GetService(in Guid type, [MarshalAs(UnmanagedType.IUnknown)] out object service);
    }

    [ComImport, Guid("C8ADBD64-E71E-48A0-A4DE-185C395CD317"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IAudioCaptureClient
    {
        [PreserveSig] int GetBuffer(out nint data, out uint frames, out uint flags, out ulong position, out ulong time);
        [PreserveSig] int ReleaseBuffer(uint frames);
        [PreserveSig] int GetNextPacketSize(out uint frames);
    }
}
