// Settings: the config cases of the Rust test, the order of the sources and a changed setting.

using RiceMath.AstroObs;

internal static class SettingsTests
{
    private static readonly string[] Good =
    [
        "astroobs:\n  dust_curve: calzetti00\n  dust_curve.r_v: 4.05\n  dust_curve.r_v_sd: 0.80\n  stellar_to_nebular: 0.44\n  velocity_convention: radio\n  ab_zero_point: 48.60\n",
        "astroobs:\r\n  dawes_coefficient: '1.2e2'\r\n",
        string.Empty,
        "astroobs:\n  air_index: edlen1953\n  seeing_fried_factor: 0.9\n",
    ];

    internal static void Run()
    {
        foreach (string text in Good)
        {
            var first = new Settings();
            first.ApplyYaml(text);
            first.Validate();
            var again = new Settings();
            again.ApplyYaml(first.Yaml());
            Check(again.Equals(first) && again.Fingerprint() == first.Fingerprint(), "round trip");
        }

        (string Text, ulong Line)[] bad =
        [
            ("astroobs:\n  no_such_key: 1\n", 2),
            ("astroobs:\n  ab_zero_point: abc\n", 2),
            ("astroobs:\n  ab_zero_point: 70\n", 2),
            ("astroobs:\n  ab_zero_point: 1\n  ab_zero_point: 2\n", 3),
        ];
        foreach (var (text, line) in bad)
        {
            var s = new Settings();
            string before = s.Yaml();
            var error = Expect(() => s.ApplyYaml(text));
            Check((error.Set & 4) != 0 && error.Index == line && error.Field.Length > 0, "line and key");
            Check(s.Yaml() == before, "an error changes nothing");
        }

        string path = Path.GetTempFileName();
        File.WriteAllText(path, "astroobs:\n  dawes_coefficient: 100\n  seeing_fried_factor: 0.9\n");
        var file = Settings.FromFile(path);
        Check((double)file.Get("dawes_coefficient") == 100.0, "file");
        file.ApplyEnvVar("RICEMATH_ASTROOBS_DAWES_COEFFICIENT", "110");
        Check((double)file.Get("dawes_coefficient") == 110.0 && (double)file.Get("seeing_fried_factor") == 0.9, "variable over file");
        file.Set("dawes_coefficient", 120);
        Check((double)file.Get("dawes_coefficient") == 120.0, "program over variable");
        var env = Settings.FromEnvironment(new Dictionary<string, string> { ["RICEMATH_ASTROOBS_DAWES_COEFFICIENT"] = "105", ["OTHER"] = "x" });
        Check((double)env.Get("dawes_coefficient") == 105.0 && env.Describe()["dawes_coefficient"].Source == "environment", "environment");
        env.SetNamed("velocity_convention", "radio");
        Check((string)env.Get("velocity_convention") == "radio", "named");

        var defaults = new Settings();
        Check(BitConverter.DoubleToInt64Bits(AstroObsLib.DawesLimit(100.0, defaults)) == BitConverter.DoubleToInt64Bits(AstroObsLib.DawesLimit(100.0)), "default settings give the old bits");
        Check(AstroObsLib.DawesLimit(100.0, file) == AstroObsLib.DawesLimit(100.0) * 120.0 / (double)defaults.Get("dawes_coefficient"), "changed setting");
        Check(Expect(() => AstroObsLib.DawesLimit(-1.0, file)).Kind == AstroObsErrorKind.InvalidInput, "kind");
        Console.WriteLine("settings: config cases, order of sources and a changed setting");
    }

    private static AstroObsException Expect(Action action)
    {
        try
        {
            action();
        }
        catch (AstroObsException e)
        {
            return e;
        }

        throw new InvalidOperationException("no error");
    }

    private static void Check(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }
}
