using Microsoft.Win32;

namespace Skyzic;

static class AutoStart
{
    public static void Set(bool on)
    {
        if (StorePackage.Here)
        {
            StorePackage.StartWithWindows(on);
            return;
        }
        using var run = Registry.CurrentUser.CreateSubKey(@"Software\Microsoft\Windows\CurrentVersion\Run");
        if (on && Environment.ProcessPath is { } path)
            run.SetValue("Skyzic", $"\"{path}\"");
        else
            run.DeleteValue("Skyzic", false);
    }
}
