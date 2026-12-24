using System.Runtime.InteropServices;
using Windows.ApplicationModel;

namespace Skyzic;

/// <summary>What's different when Skyzic comes from the Microsoft Store: updates, starting with Windows, and no undocumented tricks.</summary>
static partial class StorePackage
{
    /// <summary>True in the Store version. 15700 means "not a package".</summary>
    public static bool Here { get; } = IsPackage();

    [LibraryImport("kernel32.dll")]
    private static partial int GetCurrentPackageFullName(ref uint length, nint name);

    static bool IsPackage()
    {
        uint length = 0;
        return GetCurrentPackageFullName(ref length, 0) != 15700;
    }

    /// <summary>The task is declared in store/AppxManifest.xml. Someone who turned it off in Task Manager has the last word.</summary>
    public static async void StartWithWindows(bool on)
    {
        try
        {
            var task = await StartupTask.GetAsync("SkyzicStart");
            if (on)
                await task.RequestEnableAsync();
            else
                task.Disable();
        }
        catch (Exception e) when (e is COMException or ArgumentException or InvalidOperationException)
        {
            // Windows doesn't know the task, so there's nothing to switch.
        }
    }
}
