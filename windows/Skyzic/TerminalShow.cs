using System.ComponentModel;
using System.Diagnostics;
using System.IO;

namespace Skyzic;

/// <summary>The show made of text, in a terminal window. It's a program of its own, built from terminal/ and kept beside Skyzic.</summary>
static class TerminalShow
{
    static readonly string Program = Path.Combine(AppContext.BaseDirectory, "terminal", "beatscope.exe");
    static readonly string Terminal = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Microsoft", "WindowsApps", "wt.exe");

    static bool busy;

    /// <summary>False when Skyzic was built without it.</summary>
    public static bool Here { get; } = File.Exists(Program);

    /// <summary>The program holds this name for as long as it's open. The installer looks for it too.</summary>
    public static bool Running
    {
        get
        {
            if (!Mutex.TryOpenExisting("Skyzic.Terminal", out var open))
                return false;
            open.Dispose();
            return true;
        }
    }

    /// <summary>Opens it, in place of one that's open. False if it didn't start.</summary>
    public static async Task<bool> OpenAsync(string[] words)
    {
        // The last press is still being worked on.
        if (busy)
            return true;
        busy = true;
        try
        {
            if (!await CloseAsync())
                return false;
            // Windows Terminal can fill the screen. Without it, the program gets whichever console window Windows gives it.
            var full = File.Exists(Terminal) && Start(Terminal, Logic.InWindowsTerminal(Program, words));
            if (!full && !Start(Program, words) || !await Becomes(true, 15))
                return false;
            // Pressing the shortcut again meanwhile gives Skyzic the keyboard. The show needs it.
            nint window = 0;
            for (var i = 0; full && window == 0 && i < 100; i++)
            {
                window = Native.FindWindow("CASCADIA_HOSTING_WINDOW_CLASS", "Skyzic");
                if (window == 0)
                    await Task.Delay(50);
            }
            if (window != 0)
                Native.SetForegroundWindow(window);
            return true;
        }
        finally
        {
            busy = false;
        }
    }

    /// <summary>Asks it to close, and waits until it has. False if it won't.</summary>
    public static async Task<bool> CloseAsync()
    {
        if (!Running)
            return true;
        if (EventWaitHandle.TryOpenExisting("Skyzic.Terminal.Close", out var close))
            using (close)
                close.Set();
        return await Becomes(false, 5);
    }

    static async Task<bool> Becomes(bool running, int seconds)
    {
        for (var i = 0; i < seconds * 20 && Running != running; i++)
            await Task.Delay(50);
        return Running == running;
    }

    static bool Start(string file, IEnumerable<string> words)
    {
        var start = new ProcessStartInfo(file) { UseShellExecute = true, WorkingDirectory = Path.GetDirectoryName(Program) };
        foreach (var word in words)
            start.ArgumentList.Add(word);
        try
        {
            Process.Start(start)?.Dispose();
            return true;
        }
        catch (Exception e) when (e is Win32Exception or FileNotFoundException)
        {
            return false;
        }
    }
}
