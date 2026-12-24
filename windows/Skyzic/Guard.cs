using System.Diagnostics;

namespace Skyzic;

/// <summary>
/// A second, tiny Skyzic that waits for the first one to end. If that was a crash, nobody else would
/// give the taskbar its normal background back.
/// </summary>
static class Guard
{
    static Process? running;

    public static void Start()
    {
        if (running is { HasExited: false } || Environment.ProcessPath is not { } path)
            return;
        running = Process.Start(new ProcessStartInfo(path, ["--guard", Environment.ProcessId.ToString()]) { UseShellExecute = false });
    }

    public static void Watch(string parent)
    {
        try
        {
            using var process = Process.GetProcessById(int.Parse(parent));
            process.WaitForExit();
        }
        catch (ArgumentException)
        {
            // Already gone.
        }
        var taskbar = Native.FindWindow("Shell_TrayWnd", null);
        if (taskbar != 0)
            Native.ClearTaskbar(taskbar, false);
    }
}
