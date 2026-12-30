using System.ComponentModel;
using System.Diagnostics;
using System.IO;

namespace Skyzic;

/// <summary>The show made of text, in a terminal window. It's a program of its own, built from terminal/ and kept beside Skyzic.</summary>
static class TerminalShow
{
    static readonly string Program = Path.Combine(AppContext.BaseDirectory, "terminal", "beatscope.exe");
    static readonly string Terminal = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Microsoft", "WindowsApps", "wt.exe");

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

    /// <summary>Opens it, unless it's open already. False if Windows wouldn't start it.</summary>
    public static bool Open(params string[] words)
    {
        if (Running)
            return true;
        // Windows Terminal can fill the screen. Without it, the program gets whichever console window Windows gives it.
        return File.Exists(Terminal) && Start(Terminal, Logic.InWindowsTerminal(Program, words)) || Start(Program, words);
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
