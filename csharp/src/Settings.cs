// The settings record of the C library with its config text.

using System.Text;

namespace RiceMath.AstroObs;

/// <summary>One key of <see cref="Settings.Describe"/>.</summary>
/// <param name="Value">The written value.</param>
/// <param name="StdDev">The standard deviation, or null.</param>
/// <param name="Source">The layer that last changed the value: default, file, environment or program.</param>
public sealed record SettingEntry(string Value, string? StdDev, string Source);

/// <summary>
/// The settings of the library. The C library parses the config text; C# reads files and environment variables only.
/// The order of the layers is: defaults, file (RICEMATH_CONFIG), environment (RICEMATH_ASTROOBS_*), program calls, and the
/// settings argument of a function. There is no search for a file. An error is an <see cref="AstroObsException"/>:
/// <see cref="AstroObsException.Field"/> is the key and <see cref="AstroObsException.Index"/> is the line (bit 4 of Set).
/// </summary>
public sealed class Settings
{
    private const string Prefix = "RICEMATH_ASTROOBS_";
    private static readonly int Size = checked((int)Native.rm_astroobs_settings_size());
    private readonly byte[] block = new byte[Size];
    private readonly Dictionary<string, string> source = [];

    /// <summary>Initializes a new instance of the <see cref="Settings"/> class with the default values.</summary>
    public Settings()
    {
        var detail = default(ErrorDetail);
        Check(Native.rm_astroobs_settings_default(block, ref detail), in detail);
    }

    internal byte[] Block => block;

    /// <summary>Defaults, then the file: .yml text, or .env text for a name that ends in .env.</summary>
    /// <param name="path">The file.</param>
    /// <returns>The settings.</returns>
    public static Settings FromFile(string path)
    {
        var settings = new Settings();
        settings.ApplyFile(path);
        return settings;
    }

    /// <summary>Defaults, then each variable RICEMATH_ASTROOBS_* of the map.</summary>
    /// <param name="environment">The variables.</param>
    /// <returns>The settings.</returns>
    public static Settings FromEnvironment(IReadOnlyDictionary<string, string> environment)
    {
        var settings = new Settings();
        settings.ApplyEnvironment(environment);
        return settings;
    }

    /// <summary>Defaults, then the file named by RICEMATH_CONFIG, then the environment. No search for a file.</summary>
    /// <returns>The settings.</returns>
    public static Settings FromProcess()
    {
        var settings = new Settings();
        string? named = Environment.GetEnvironmentVariable("RICEMATH_CONFIG");
        if (!string.IsNullOrEmpty(named))
        {
            settings.ApplyFile(named);
        }

        var all = new Dictionary<string, string>();
        foreach (System.Collections.DictionaryEntry entry in Environment.GetEnvironmentVariables())
        {
            all[(string)entry.Key] = (string?)entry.Value ?? string.Empty;
        }

        settings.ApplyEnvironment(all);
        return settings;
    }

    /// <summary>Gets the value of a key: a number (double), or the name for a set key (string).</summary>
    /// <param name="key">The key; a key that ends in _sd gives the standard deviation.</param>
    /// <returns>A double or a string.</returns>
    public object Get(string key)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_settings_get(block, key, out double value, ref detail);
        if (code == 0)
        {
            return value;
        }

        var first = new AstroObsException(code, in detail);
        var buffer = new byte[64];
        var detail2 = default(ErrorDetail);
        int code2 = Native.rm_astroobs_settings_get_named(block, key, buffer, 63, out nuint length, ref detail2);
        if (code2 != 0)
        {
            throw first;
        }

        return Encoding.UTF8.GetString(buffer, 0, (int)length);
    }

    /// <summary>Sets a number.</summary>
    /// <param name="key">The key.</param>
    /// <param name="value">The value.</param>
    public void Set(string key, double value)
    {
        string before = Yaml();
        var detail = default(ErrorDetail);
        Check(Native.rm_astroobs_settings_set(block, key, value, ref detail), in detail);
        Mark(before, "program");
    }

    /// <summary>Sets the name of a set key.</summary>
    /// <param name="key">The key.</param>
    /// <param name="name">The name.</param>
    public void SetNamed(string key, string name)
    {
        string before = Yaml();
        var detail = default(ErrorDetail);
        Check(Native.rm_astroobs_settings_set_named(block, key, name, ref detail), in detail);
        Mark(before, "program");
    }

    /// <summary>Applies .yml text. A refused text changes nothing.</summary>
    /// <param name="text">The text.</param>
    /// <returns>The number of entries.</returns>
    public long ApplyYaml(string text)
    {
        return Apply(text, "program", true);
    }

    /// <summary>Applies .env text (lines RICEMATH_ASTROOBS_KEY=value).</summary>
    /// <param name="text">The text.</param>
    /// <returns>The number of entries.</returns>
    public long ApplyEnvText(string text)
    {
        return Apply(text, "program", false);
    }

    /// <summary>Applies one variable.</summary>
    /// <param name="name">The variable name.</param>
    /// <param name="value">The value.</param>
    /// <returns>False when the name has no prefix RICEMATH_ASTROOBS_.</returns>
    public bool ApplyEnvVar(string name, string value)
    {
        return ApplyVar(name, value, "program");
    }

    /// <summary>Returns the settings as .yml text; the same text applied gives equal settings.</summary>
    /// <returns>The text.</returns>
    public string Yaml()
    {
        int capacity = 4096;
        while (true)
        {
            var buffer = new byte[capacity];
            var detail = default(ErrorDetail);
            int code = Native.rm_astroobs_settings_write_yaml(block, buffer, (nuint)capacity, out nuint length, ref detail);
            if (code == 0)
            {
                return Encoding.UTF8.GetString(buffer, 0, (int)length);
            }

            if ((detail.Set & 1) == 0 || detail.Expected <= (ulong)capacity)
            {
                throw new AstroObsException(code, in detail);
            }

            capacity = checked((int)detail.Expected);
        }
    }

    /// <summary>Returns a 64 bit number of the .yml text; equal settings have the same number.</summary>
    /// <returns>The number.</returns>
    public ulong Fingerprint()
    {
        var detail = default(ErrorDetail);
        Check(Native.rm_astroobs_settings_fingerprint(block, out ulong value, ref detail), in detail);
        return value;
    }

    /// <summary>Throws <see cref="AstroObsException"/> when a value is outside its range.</summary>
    public void Validate()
    {
        var detail = default(ErrorDetail);
        Check(Native.rm_astroobs_settings_validate(block, ref detail), in detail);
    }

    /// <summary>For each key: the value, the standard deviation and the layer that last changed it.</summary>
    /// <returns>The table.</returns>
    public SortedDictionary<string, SettingEntry> Describe()
    {
        var now = Lines(Yaml());
        var result = new SortedDictionary<string, SettingEntry>(StringComparer.Ordinal);
        foreach (var pair in now)
        {
            if (pair.Key.EndsWith("_sd", StringComparison.Ordinal))
            {
                continue;
            }

            now.TryGetValue(pair.Key + "_sd", out string? sd);
            result[pair.Key] = new SettingEntry(pair.Value, sd, source.GetValueOrDefault(pair.Key, "default"));
        }

        return result;
    }

    /// <summary>Returns an independent copy with the same values and sources.</summary>
    /// <returns>The copy.</returns>
    public Settings Copy()
    {
        var other = new Settings();
        other.ApplyYaml(Yaml());
        foreach (var pair in source)
        {
            other.source[pair.Key] = pair.Value;
        }

        return other;
    }

    /// <inheritdoc/>
    public override bool Equals(object? obj)
    {
        return obj is Settings other && Yaml() == other.Yaml();
    }

    /// <inheritdoc/>
    public override int GetHashCode()
    {
        return Fingerprint().GetHashCode();
    }

    private static void Check(int code, in ErrorDetail detail)
    {
        if (code != 0)
        {
            throw new AstroObsException(code, in detail);
        }
    }

    private static SortedDictionary<string, string> Lines(string text)
    {
        var result = new SortedDictionary<string, string>(StringComparer.Ordinal);
        foreach (string raw in text.Split('\n'))
        {
            string line = raw.TrimEnd();
            int colon = line.IndexOf(':', StringComparison.Ordinal);
            if (line.StartsWith(' ') && colon > 0)
            {
                result[line[..colon].Trim()] = line[(colon + 1)..].Trim();
            }
        }

        return result;
    }

    private void Mark(string before, string layer)
    {
        var was = Lines(before);
        foreach (var pair in Lines(Yaml()))
        {
            if (!was.TryGetValue(pair.Key, out string? old) || old != pair.Value)
            {
                source[pair.Key.EndsWith("_sd", StringComparison.Ordinal) ? pair.Key[..^3] : pair.Key] = layer;
            }
        }
    }

    private long Apply(string text, string layer, bool yaml)
    {
        string before = Yaml();
        var detail = default(ErrorDetail);
        int code = yaml
            ? Native.rm_astroobs_settings_apply_yaml(block, text, out nuint count, ref detail)
            : Native.rm_astroobs_settings_apply_env_text(block, text, out count, ref detail);
        Check(code, in detail);
        Mark(before, layer);
        return (long)count;
    }

    private bool ApplyVar(string name, string value, string layer)
    {
        string before = Yaml();
        var detail = default(ErrorDetail);
        Check(Native.rm_astroobs_settings_apply_env_var(block, name, value, out int applied, ref detail), in detail);
        Mark(before, layer);
        return applied != 0;
    }

    private void ApplyFile(string path)
    {
        string text = File.ReadAllText(path, Encoding.UTF8);
        string name = Path.GetFileName(path);
        bool env = name == ".env" || name.EndsWith(".env", StringComparison.Ordinal) || name.StartsWith(".env.", StringComparison.Ordinal);
        Apply(text, "file", !env);
    }

    private void ApplyEnvironment(IReadOnlyDictionary<string, string> environment)
    {
        foreach (string name in environment.Keys.Order(StringComparer.Ordinal))
        {
            if (name.StartsWith(Prefix, StringComparison.Ordinal))
            {
                ApplyVar(name, environment[name], "environment");
            }
        }
    }
}
