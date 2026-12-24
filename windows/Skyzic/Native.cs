using System.Runtime.InteropServices;

namespace Skyzic;

static partial class Native
{
    public const int WmHotkey = 0x0312;
    public const int GwlExStyle = -20;
    public const long WsExTransparent = 0x20, WsExToolWindow = 0x80, WsExNoActivate = 0x08000000;
    public const uint SwpNoSize = 1, SwpNoMove = 2, SwpNoActivate = 0x10, SwpShowWindow = 0x40;
    public static readonly nint TopMost = -1;

    [StructLayout(LayoutKind.Sequential)]
    public struct Rect { public int Left, Top, Right, Bottom; }

    [StructLayout(LayoutKind.Sequential)]
    struct LastInput { public uint Size, Time; }

    [StructLayout(LayoutKind.Sequential)]
    struct Accent { public int State, Flags; public uint Color; public int Animation; }

    [StructLayout(LayoutKind.Sequential)]
    struct CompositionData { public int Attribute; public nint Data; public int Size; }

    [StructLayout(LayoutKind.Sequential)]
    public struct AppBarData { public uint Size; public nint Window; public uint Callback, Edge; public Rect Area; public nint Param; }

    [LibraryImport("user32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    public static partial bool RegisterHotKey(nint window, int id, uint modifiers, uint key);

    [LibraryImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    public static partial bool UnregisterHotKey(nint window, int id);

    [LibraryImport("user32.dll", EntryPoint = "FindWindowW", StringMarshalling = StringMarshalling.Utf16)]
    public static partial nint FindWindow(string className, string? title);

    [LibraryImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    public static partial bool GetWindowRect(nint window, out Rect rect);

    [LibraryImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    public static partial bool SetWindowPos(nint window, nint after, int x, int y, int width, int height, uint flags);

    [LibraryImport("user32.dll", EntryPoint = "GetWindowLongPtrW")]
    public static partial nint GetWindowLong(nint window, int index);

    [LibraryImport("user32.dll", EntryPoint = "SetWindowLongPtrW")]
    public static partial nint SetWindowLong(nint window, int index, nint value);

    [LibraryImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    public static partial bool SetForegroundWindow(nint window);

    [LibraryImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static partial bool GetLastInputInfo(ref LastInput info);

    [LibraryImport("user32.dll")]
    private static partial int SetWindowCompositionAttribute(nint window, ref CompositionData data);

    [LibraryImport("shell32.dll")]
    private static partial int SHQueryUserNotificationState(out int state);

    [DllImport("shell32.dll")]
    public static extern nuint SHAppBarMessage(uint message, ref AppBarData data);

    [LibraryImport("kernel32.dll")]
    public static partial uint SetThreadExecutionState(uint flags);

    public static TimeSpan IdleTime()
    {
        var info = new LastInput { Size = (uint)Marshal.SizeOf<LastInput>() };
        return GetLastInputInfo(ref info) ? TimeSpan.FromMilliseconds(unchecked((uint)Environment.TickCount - info.Time)) : TimeSpan.Zero;
    }

    /// <summary>True while a game, film or presentation fills the screen.</summary>
    public static bool ScreenIsBusy() => SHQueryUserNotificationState(out var state) == 0 && state is 2 or 3 or 4;

    /// <summary>
    /// Asks Windows to stop painting the taskbar's background. It's undocumented: it works on Windows 10,
    /// while newer Windows 11 versions may ignore it.
    /// </summary>
    public static void ClearTaskbar(nint taskbar, bool clear)
    {
        var accent = new Accent { State = clear ? 2 : 0, Flags = 2, Color = 0x00000000 };
        var size = Marshal.SizeOf<Accent>();
        var memory = Marshal.AllocHGlobal(size);
        try
        {
            Marshal.StructureToPtr(accent, memory, false);
            var data = new CompositionData { Attribute = 19, Data = memory, Size = size };
            _ = SetWindowCompositionAttribute(taskbar, ref data);
        }
        finally
        {
            Marshal.FreeHGlobal(memory);
        }
    }
}
