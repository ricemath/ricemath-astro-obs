# Language coverage

Each language folder of this library should have each function of the C header. Some functions are
not there yet, and a few cannot be there. This page lists the functions that a language will not
have, with the technical reason. The functions that are only not written yet are in
`tools/language_gaps/LANGUAGE.txt`, one file for each language; other tasks write them.

| language | function | reason |
| --- | --- | --- |
| ada | align | Ada owns a typed Settings_Record, not an opaque C settings handle; the compiler supplies its alignment. |
| ada | apply_env_var | the name is Ricemath_Astro_Obs.Settings.Apply_Env_Text for a NAME=value line; Ada takes caller-supplied text rather than reading the process environment. |
| ada | get | the name is Ricemath_Astro_Obs.Settings.Get_Value |
| ada | info | Ada exposes the fields of Settings_Record directly; Kind_Name describes configuration errors. There is no C key metadata record in this native binding. |
| ada | key_count | Ada exposes the keys as fields of Settings_Record rather than a C key registry to enumerate. |
| ada | validate | Ada checks values through Settings.Set, Set_Named and the text parsers when they are assigned; direct record edits bypass those checks. |
| ada | write_yaml | the name is Ricemath_Astro_Obs.Settings.Yaml |
