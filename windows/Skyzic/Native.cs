using System.Runtime.InteropServices;

namespace Skyzic;

static partial class Native
{
    public const int WmHotkey = 0x0312;
    public const int GwlStyle = -16, GwlExStyle = -20;
    public const long WsExTopMost = 8, WsExTransparent = 0x20, WsExToolWindow = 0x80, WsExNoActivate = 0x08000000;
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

    [LibraryImport("kernel32.dll")]
    private static partial nint OpenProcess(uint access, [MarshalAs(UnmanagedType.Bool)] bool inherit, uint id);

    [LibraryImport("kernel32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static partial bool CloseHandle(nint handle);

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool QueryFullProcessImageName(nint process, uint flags, [Out] char[] path, ref uint size);

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
    private static extern int GetPackageFamilyName(nint process, ref uint size, [Out] char[] name);

    public delegate void WindowMoved(nint hook, uint what, nint window, int part, int child, uint thread, uint time);

    [DllImport("user32.dll")]
    public static extern nint SetWinEventHook(uint first, uint last, nint module, WindowMoved moved, uint process, uint thread, uint flags);

    [LibraryImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    public static partial bool UnhookWinEvent(nint hook);

    [LibraryImport("user32.dll")]
    public static partial uint GetWindowThreadProcessId(nint window, out uint process);

    /// <summary>A process's file name, and its package family if it came from the Store.</summary>
    public static (string Name, string? Family) DescribeProcess(uint id)
    {
        var process = OpenProcess(0x1000, false, id);
        if (process == 0)
            return ("", null);
        try
        {
            var path = new char[1024];
            var size = (uint)path.Length;
            var name = QueryFullProcessImageName(process, 0, path, ref size) ? System.IO.Path.GetFileName(new string(path, 0, (int)size)) : "";
            var family = new char[256];
            size = (uint)family.Length;
            return (name, GetPackageFamilyName(process, ref size, family) == 0 ? new string(family, 0, (int)size - 1) : null);
        }
        finally
        {
            CloseHandle(process);
        }
    }

    /// <summary>True if the taskbar is set to slide away when it isn't used.</summary>
    public static bool TaskbarHides()
    {
        var data = new AppBarData { Size = (uint)Marshal.SizeOf<AppBarData>() };
        return (SHAppBarMessage(4, ref data) & 1) != 0;
    }

    public static TimeSpan IdleTime()
    {
        var info = new LastInput { Size = (uint)Marshal.SizeOf<LastInput>() };
        return GetLastInputInfo(ref info) ? TimeSpan.FromMilliseconds(unchecked((uint)Environment.TickCount - info.Time)) : TimeSpan.Zero;
    }

    /// <summary>True while a game, film or presentation fills the screen.</summary>
    public static bool ScreenIsBusy()
    {
        var state = SHQueryUserNotificationState(out var s) == 0 ? s : 0;
        // Windows also says 2 for a plain maximised window once the taskbar slides away, so look for ourselves then.
        return state is 3 or 4 || (TaskbarHides() ? ScreenIsFilled(System.Windows.Forms.Screen.PrimaryScreen!.Bounds) : state == 2);
    }

    [LibraryImport("user32.dll")]
    private static partial nint GetForegroundWindow();

    [LibraryImport("user32.dll")]
    private static partial nint WindowFromPoint(long point);

    [LibraryImport("user32.dll")]
    private static partial nint GetAncestor(nint window, uint which);

    [LibraryImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static partial bool IsZoomed(nint window);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern int GetClassName(nint window, [Out] char[] name, int size);

    static bool ScreenIsFilled(System.Drawing.Rectangle screen)
    {
        // The middle of the screen matters too: a film goes on while you use another monitor.
        var middle = (long)(uint)(screen.Left + screen.Width / 2) | (long)(screen.Top + screen.Height / 2) << 32;
        return Fills(GetForegroundWindow(), screen) || Fills(GetAncestor(WindowFromPoint(middle), 2), screen);
    }

    static bool Fills(nint window, System.Drawing.Rectangle screen)
    {
        if (window == 0 || !GetWindowRect(window, out var r)
            || r.Left > screen.Left || r.Top > screen.Top || r.Right < screen.Right || r.Bottom < screen.Bottom)
            return false;
        var name = new char[128];
        var length = GetClassName(window, name, name.Length);
        // Maximised windows cover the screen too, but keep their frame.
        var framed = (GetWindowLong(window, GwlStyle) & 0x00040000) != 0;
        return !Logic.IsShell(new string(name, 0, length)) && !(IsZoomed(window) && framed);
    }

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
