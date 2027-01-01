# Language coverage

Each language folder of this library should have each function of the C header. Some functions are
not there yet, and a few cannot be there. This page lists the functions that a language will not
have, with the technical reason. The functions that are only not written yet are in
`tools/language_gaps/LANGUAGE.txt`, one file for each language; other tasks write them.

| language | function | reason |
| --- | --- | --- |
| csharp | align | the settings block is a managed byte array that the runtime aligns to 8 bytes, so the package needs no align call |
| csharp | info | the result is a record with five fixed text buffers that a .NET caller reads only through an unsafe struct; Describe() gives the keys, the values and the layers |
| csharp | key_count | the package has no call that lists the C key table; the count of keys is the count of entries that Describe() returns |
| go | align | the Go package is pure Go and holds the settings in the Settings struct, not in a C memory block, so no alignment exists |
| go | key_count | the name is len(Info()) |
| go | write_yaml | the name is YAML |
| java | info | the result is a record with five fixed text buffers that a Java caller reads only through a foreign memory layout; describe() gives the keys, the values and the layers |
| java | key_count | the package has no call that lists the C key table; the count of keys is the count of entries that describe() returns |
