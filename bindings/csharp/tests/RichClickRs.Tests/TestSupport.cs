using System.Reflection;
using System.Runtime.InteropServices;
using System.Text.RegularExpressions;

namespace RichClickRs.Tests;

internal static partial class TestSupport
{
    internal static string RepositoryRoot()
    {
        DirectoryInfo? current = new(AppContext.BaseDirectory);
        while (current is not null)
        {
            if (File.Exists(Path.Combine(current.FullName, "ffi", "include", "rich_click.h")))
            {
                return current.FullName;
            }
            current = current.Parent;
        }
        throw new DirectoryNotFoundException("Could not locate rich-click-rs repository root.");
    }

    internal static byte[] Fixture(string name)
    {
        string hex = File.ReadAllText(Path.Combine(
            RepositoryRoot(), "snapshot-renderer", "tests", "fixtures", $"canonical_{name}.hex")).Trim();
        return Convert.FromHexString(hex);
    }

    internal static HashSet<string> HeaderSymbols()
    {
        string header = File.ReadAllText(Path.Combine(RepositoryRoot(), "ffi", "include", "rich_click.h"));
        return SymbolRegex().Matches(header).Select(match => match.Groups[1].Value)
            .Where(name => !name.StartsWith("rich_click_test_", StringComparison.Ordinal))
            .ToHashSet(StringComparer.Ordinal);
    }

    internal static HashSet<string> ProjectedSymbols() => typeof(NativeMethods)
        .GetMethods(BindingFlags.Static | BindingFlags.NonPublic)
        .Select(method => method.GetCustomAttribute<LibraryImportAttribute>()?.EntryPoint)
        .Where(name => name is not null)
        .Cast<string>()
        .ToHashSet(StringComparer.Ordinal);

    [GeneratedRegex(@"\b(rich_click_[a-z0-9_]+)\s*\(")]
    private static partial Regex SymbolRegex();
}

