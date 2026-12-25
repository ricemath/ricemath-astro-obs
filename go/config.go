package astroobs

import (
	"fmt"
	"math"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"unicode"
)

// ConfigErrorKind is the kind of a config error.
type ConfigErrorKind int

// The kinds of a config error, in the order of the Rust crate.
const (
	// UnknownKey is a key that this library does not have.
	UnknownKey ConfigErrorKind = iota
	// UnknownSet is a name that the set field does not have.
	UnknownSet
	// BadNumber is a value that is not a finite number.
	BadNumber
	// OutOfRange is a value outside the range of its key.
	OutOfRange
	// NegativeStdDev is a standard deviation below 0.
	NegativeStdDev
	// BadSyntax is a text that the grammar does not accept.
	BadSyntax
	// TooDeep is a block with more than two levels below the section name.
	TooDeep
	// DuplicateKey is a key that occurs two times.
	DuplicateKey
	// DuplicateSection is a section astroobs that occurs two times.
	DuplicateSection
	// NotSupported is correct YAML that is outside the subset (a list, an anchor).
	NotSupported
)

var (
	kindNames = [...]string{"UnknownKey", "UnknownSet", "BadNumber", "OutOfRange", "NegativeStdDev", "BadSyntax", "TooDeep", "DuplicateKey", "DuplicateSection", "NotSupported"}
	kindTexts = [...]string{"unknown key", "unknown set name", "not a finite number", "value outside its range", "negative standard deviation", "bad syntax", "more than two levels below the section name", "key occurs two times", "section occurs two times", "YAML outside the supported subset"}
)

// String returns the name of the kind, such as "UnknownKey".
func (k ConfigErrorKind) String() string { return kindNames[k] }

// Text returns one line that says what is wrong.
func (k ConfigErrorKind) Text() string { return kindTexts[k] }

// ConfigError is the error of a config call: the kind, the line (first line 1; 0 for a call of
// Set) and the byte range [Start, End) of the key or value in the text.
type ConfigError struct {
	Kind             ConfigErrorKind
	Line, Start, End uint32
}

// Error returns "line N: text".
func (e *ConfigError) Error() string { return fmt.Sprintf("line %d: %s", e.Line, e.Kind.Text()) }

func callError(k ConfigErrorKind) *ConfigError { return &ConfigError{Kind: k} }

const (
	envPrefix = "RICEMATH_ASTROOBS_"
	section   = "astroobs"
	maxKey    = 64
)

type rng [2]uint32

// u32 keeps the low 32 bits of an offset of a text.
func u32(x int) uint32 {
	if x < 0 || x > math.MaxUint32 {
		return math.MaxUint32
	}
	return uint32(x)
}

func cerr(kind ConfigErrorKind, line uint32, r rng) *ConfigError {
	return &ConfigError{Kind: kind, Line: line, Start: r[0], End: r[1]}
}

type entry struct {
	key, value           string
	line                 uint32
	keyRange, valueRange rng
	setLine              bool
}

func trimEnd(s string) string { return strings.TrimRightFunc(s, unicode.IsSpace) }

func stripComment(s string) string {
	var quote byte
	prev := byte(' ')
	cut := len(s)
	for i := 0; i < len(s); i++ {
		b := s[i]
		switch {
		case quote != 0 && b == quote:
			quote = 0
		case quote == 0 && (b == '\'' || b == '"') && (prev == ' ' || prev == ':'):
			quote = b
		case quote == 0 && b == '#' && prev == ' ':
			cut = i
		}
		if cut != len(s) {
			break
		}
		prev = b
	}
	return strings.TrimRight(s[:cut], " \t")
}

// parseValue returns the unquoted value and its offset in v.
func parseValue(v string) (text string, offset int, kind ConfigErrorKind, ok bool) {
	if v == "" {
		return "", 0, BadSyntax, false
	}
	first := v[0]
	if strings.IndexByte("[{&*!|>%@`", first) >= 0 || v == "-" || strings.HasPrefix(v, "- ") {
		return "", 0, NotSupported, false
	}
	if first == '\'' || first == '"' {
		if len(v) < 2 || v[len(v)-1] != first {
			return "", 0, BadSyntax, false
		}
		inner := v[1 : len(v)-1]
		if strings.IndexByte(inner, first) >= 0 {
			return "", 0, BadSyntax, false
		}
		return inner, 1, 0, true
	}
	if !plainScalar(v) {
		return "", 0, BadSyntax, false
	}
	return v, 0, 0, true
}

// plainScalar tells if v has only the bytes of an unquoted value.
func plainScalar(v string) bool {
	frac := strings.Contains(v, "/")
	for i := 0; i < len(v); i++ {
		b := v[i]
		okc := isKeyByte(b) || b == '+' || b == '-' || b == '/' || (frac && (b == ' ' || b == '\t'))
		if !okc {
			return false
		}
	}
	return true
}

func badKeyKind(key string) ConfigErrorKind {
	if key != "" && strings.IndexByte("[{?&*!", key[0]) >= 0 {
		return NotSupported
	}
	return BadSyntax
}

func isKeyByte(b byte) bool {
	return b >= '0' && b <= '9' || b >= 'a' && b <= 'z' || b >= 'A' && b <= 'Z' || b == '_' || b == '.'
}

func validKey(k string) bool {
	if k == "" {
		return false
	}
	for i := 0; i < len(k); i++ {
		b := k[i]
		if !isKeyByte(b) {
			return false
		}
	}
	return true
}

type part int

const (
	outside part = iota
	mine
	other
)

type block struct {
	name        string
	headerLine  uint32
	headerRange rng
	indent      int // -1: not set
	members     int
	deeperLine  uint32 // 0: none
	deeperRange rng
}

type where struct {
	no                  uint32
	indent              int
	keyRange, lineRange rng
}

type yamlIter struct {
	text        string
	pos         int
	lineNo      uint32
	started     bool
	part        part
	seenSection bool
	secIndent   int // -1: not set
	block       *block
}

func (it *yamlIter) nextLine() (line string, start int, no uint32, ok bool) {
	if it.pos >= len(it.text) {
		return "", 0, 0, false
	}
	rest := it.text[it.pos:]
	end, adv := len(rest), len(rest)
	if i := strings.IndexByte(rest, '\n'); i >= 0 {
		end, adv = i, i+1
	}
	start = it.pos
	it.pos += adv
	it.lineNo++
	return strings.TrimSuffix(rest[:end], "\r"), start, it.lineNo, true
}

func (it *yamlIter) closeBlock() *ConfigError {
	b := it.block
	it.block = nil
	if b != nil && b.members == 0 {
		return cerr(BadSyntax, b.headerLine, b.headerRange)
	}
	return nil
}

func (it *yamlIter) topLine(body string, bodyStart int, no uint32, split int) *ConfigError {
	lineRange := rng{u32(bodyStart), u32(bodyStart + len(body))}
	if e := it.closeBlock(); e != nil {
		return e
	}
	if split < 0 {
		return cerr(BadSyntax, no, lineRange)
	}
	name := trimEnd(body[:split])
	if name != section {
		it.part = other
		return nil
	}
	if it.seenSection {
		return cerr(DuplicateSection, no, rng{u32(bodyStart), u32(bodyStart + len(name))})
	}
	if strings.TrimSpace(body[split+1:]) != "" {
		return cerr(BadSyntax, no, lineRange)
	}
	it.seenSection, it.part, it.secIndent = true, mine, -1
	return nil
}

// memberTarget returns the full key; skip is true for a block header.
func (it *yamlIter) memberTarget(key, value string, at where) (full string, setLine, skip bool, e *ConfigError) {
	no, indent := at.no, at.indent
	if it.secIndent < 0 {
		it.secIndent = indent
	}
	secIndent := it.secIndent
	if b := it.block; b != nil && b.deeperLine != 0 {
		if b.indent >= 0 && indent > b.indent {
			return "", false, false, cerr(TooDeep, no, at.keyRange)
		}
		return "", false, false, cerr(BadSyntax, b.deeperLine, b.deeperRange)
	}
	if indent < secIndent {
		return "", false, false, cerr(BadSyntax, no, at.lineRange)
	}
	tooLong := cerr(UnknownKey, no, at.keyRange)
	if indent == secIndent {
		if e := it.closeBlock(); e != nil {
			return "", false, false, e
		}
		if len(key) > maxKey {
			return "", false, false, tooLong
		}
		if value == "" {
			it.block = &block{name: key, headerLine: no, headerRange: at.keyRange, indent: -1}
			return "", false, true, nil
		}
		return key, false, false, nil
	}
	b := it.block
	if b == nil {
		return "", false, false, cerr(BadSyntax, no, at.lineRange)
	}
	if b.indent < 0 {
		b.indent = indent
	}
	if indent > b.indent {
		return "", false, false, cerr(TooDeep, no, at.keyRange)
	}
	if indent < b.indent {
		return "", false, false, cerr(BadSyntax, no, at.lineRange)
	}
	if value == "" {
		b.deeperLine, b.deeperRange = no, at.keyRange
		return "", false, true, nil
	}
	b.members++
	setLine = key == "set"
	full = b.name
	if !setLine {
		full += "." + key
	}
	if len(full) > maxKey {
		return "", false, false, tooLong
	}
	return full, setLine, false, nil
}

// entries reads all the entries of a YAML text; the error stops the reading.
func yamlEntries(text string) ([]entry, *ConfigError) {
	it := &yamlIter{text: text, secIndent: -1}
	var out []entry
	for {
		raw, start, no, ok := it.nextLine()
		if !ok {
			return out, it.closeBlock()
		}
		indent := 0
		for indent < len(raw) && (raw[indent] == ' ' || raw[indent] == '\t') {
			indent++
		}
		if strings.Contains(raw[:indent], "\t") {
			return out, cerr(BadSyntax, no, rng{u32(start), u32(start + indent)})
		}
		body := stripComment(raw[indent:])
		if body == "" {
			continue
		}
		if indent == 0 && body == "---" {
			if it.started {
				return out, cerr(BadSyntax, no, rng{u32(start), u32(start + 3)})
			}
			it.started = true
			continue
		}
		it.started = true
		bodyStart := start + indent
		lineRange := rng{u32(bodyStart), u32(bodyStart + len(body))}
		split := strings.Index(body, ": ")
		if split < 0 && strings.HasSuffix(body, ":") {
			split = len(body) - 1
		}
		if indent == 0 {
			if e := it.topLine(body, bodyStart, no, split); e != nil {
				return out, e
			}
			continue
		}
		switch it.part {
		case outside:
			return out, cerr(BadSyntax, no, lineRange)
		case other:
			continue
		case mine:
		}
		ent, skip, e := it.memberEntry(body, bodyStart, no, indent, split)
		if e != nil {
			return out, e
		}
		if !skip {
			out = append(out, ent)
		}
	}
}

// memberEntry reads one line inside the section; skip is true for a block header.
func (it *yamlIter) memberEntry(body string, bodyStart int, no uint32, indent, split int) (ent entry, skip bool, e *ConfigError) {
	lineRange := rng{u32(bodyStart), u32(bodyStart + len(body))}
	if body == "-" || strings.HasPrefix(body, "- ") {
		return ent, false, cerr(NotSupported, no, lineRange)
	}
	if split < 0 {
		return ent, false, cerr(BadSyntax, no, lineRange)
	}
	key := trimEnd(body[:split])
	afterColon := body[split+1:]
	value := strings.TrimLeftFunc(afterColon, unicode.IsSpace)
	keyRange := rng{u32(bodyStart), u32(bodyStart + len(key))}
	if !validKey(key) {
		return ent, false, cerr(badKeyKind(key), no, keyRange)
	}
	at := where{no: no, indent: indent, keyRange: keyRange, lineRange: lineRange}
	full, setLine, skip, e := it.memberTarget(key, value, at)
	if e != nil || skip {
		return ent, skip, e
	}
	valueAt := bodyStart + split + 1 + (len(afterColon) - len(value))
	inner, o, kind, okv := parseValue(value)
	if !okv {
		return ent, false, cerr(kind, no, rng{u32(valueAt), u32(valueAt + len(value))})
	}
	vs := valueAt + o
	ent = entry{key: full, value: inner, line: no, keyRange: keyRange, valueRange: rng{u32(vs), u32(vs + len(inner))}, setLine: setLine}
	return ent, false, nil
}

func envKey(rest string) (string, bool) {
	var b strings.Builder
	for i := 0; i < len(rest); i++ {
		c := rest[i]
		if c >= 0x80 {
			return "", false
		}
		switch {
		case c == '_' && i+1 < len(rest) && rest[i+1] == '_':
			b.WriteByte('.')
			i++
		case c >= 'A' && c <= 'Z':
			b.WriteByte(c + 32)
		default:
			b.WriteByte(c)
		}
	}
	if b.Len() > maxKey {
		return "", false
	}
	return b.String(), true
}

func envEntry(name, value string, line uint32, nameOff, valueOff int) (entry, *ConfigError) {
	rest := strings.TrimPrefix(name, envPrefix)
	keyStart := nameOff + len(envPrefix)
	keyRange := rng{u32(keyStart), u32(nameOff + len(name))}
	key, ok := envKey(rest)
	if !ok {
		return entry{}, cerr(UnknownKey, line, keyRange)
	}
	if len(value) >= 2 && (value[0] == '"' || value[0] == '\'') && value[len(value)-1] == value[0] {
		value, valueOff = value[1:len(value)-1], valueOff+1
	}
	return entry{key: key, value: value, line: line, keyRange: keyRange, valueRange: rng{u32(valueOff), u32(valueOff + len(value))}}, nil
}

func envEntries(text string) ([]entry, *ConfigError) {
	var out []entry
	pos, lineNo := 0, uint32(0)
	for pos < len(text) {
		rest := text[pos:]
		end, adv := len(rest), len(rest)
		if i := strings.IndexByte(rest, '\n'); i >= 0 {
			end, adv = i, i+1
		}
		start := pos
		pos += adv
		lineNo++
		line := strings.TrimSuffix(rest[:end], "\r")
		body := strings.TrimSpace(line)
		if body == "" || strings.HasPrefix(body, "#") {
			continue
		}
		if r, ok := strings.CutPrefix(body, "export "); ok {
			body = strings.TrimLeftFunc(r, unicode.IsSpace)
		}
		if !strings.HasPrefix(body, envPrefix) {
			continue
		}
		bodyOff := start + strings.Index(line, body)
		eq := strings.IndexByte(body, '=')
		if eq < 0 {
			return out, cerr(BadSyntax, lineNo, rng{u32(bodyOff), u32(bodyOff + len(body))})
		}
		name := trimEnd(body[:eq])
		rawValue := body[eq+1:]
		value := strings.TrimSpace(rawValue)
		valueOff := bodyOff + eq + 1 + strings.Index(rawValue, value)
		e, err := envEntry(name, value, lineNo, bodyOff, valueOff)
		if err != nil {
			return out, err
		}
		out = append(out, e)
	}
	return out, nil
}

func parseNumber(s string) (float64, bool) {
	if strings.Contains(s, "/") {
		neg := false
		switch {
		case strings.HasPrefix(s, "-"):
			neg, s = true, s[1:]
		case strings.HasPrefix(s, "+"):
			s = s[1:]
		}
		p, q, ok := strings.Cut(s, "/")
		if !ok {
			return 0, false
		}
		pn, ok1 := fractionDigits(p)
		qn, ok2 := fractionDigits(q)
		if !ok1 || !ok2 {
			return 0, false
		}
		return fractionParts(neg, pn, qn)
	}
	if strings.ContainsAny(s, "xXpP_") {
		return 0, false
	}
	v, err := strconv.ParseFloat(s, 64)
	if err != nil || math.IsNaN(v) || math.IsInf(v, 0) {
		return 0, false
	}
	return v, true
}

func fractionDigits(s string) (uint64, bool) {
	if s == "" {
		return 0, false
	}
	var acc uint64
	for i := 0; i < len(s); i++ {
		if s[i] < '0' || s[i] > '9' {
			return 0, false
		}
		acc = acc*10 + uint64(s[i]-'0')
		if acc > 1<<53 {
			return 0, false
		}
	}
	return acc, true
}

func located(e entry, kind ConfigErrorKind) *ConfigError {
	r := e.valueRange
	if kind == UnknownKey || kind == DuplicateKey {
		r = e.keyRange
	}
	return cerr(kind, e.line, r)
}

func (s *Settings) applyEntries(entries []entry, iterErr *ConfigError) (int, error) {
	for i, e := range entries {
		for _, p := range entries[:i] {
			if p.key == e.key {
				return 0, located(e, DuplicateKey)
			}
		}
		if e.setLine && !isSetKey(e.key) {
			return 0, located(e, UnknownKey)
		}
	}
	if iterErr != nil {
		return 0, iterErr
	}
	t := *s
	for phase := 0; phase < 3; phase++ {
		for _, e := range entries {
			set, sd := isSetKey(e.key), strings.HasSuffix(e.key, "_sd")
			var kind ConfigErrorKind
			ok := true
			switch {
			case phase == 0 && set:
				kind, ok = t.setNamedKind(e.key, e.value)
			case phase == 1 && !set && !sd, phase == 2 && !set && sd:
				v, good := parseNumber(e.value)
				if !good {
					kind, ok = BadNumber, false
				} else {
					kind, ok = t.setNumKind(e.key, v)
				}
			}
			if !ok {
				return 0, located(e, kind)
			}
		}
	}
	*s = t
	return len(entries), nil
}

// ApplyYAML applies the `.yml` text and returns the count of the keys that it set. Only the
// section astroobs is read. On an error the settings do not change.
func (s *Settings) ApplyYAML(text string) (int, error) {
	e, err := yamlEntries(text)
	return s.applyEntries(e, err)
}

// ApplyEnvText applies `.env` text (lines NAME=value with the prefix RICEMATH_ASTROOBS_; a line
// with another prefix is skipped). On an error the settings do not change.
func (s *Settings) ApplyEnvText(text string) (int, error) {
	e, err := envEntries(text)
	return s.applyEntries(e, err)
}

// ApplyEnvVar applies one environment variable; it reports false for a name without the prefix.
func (s *Settings) ApplyEnvVar(name, value string) (bool, error) {
	if !strings.HasPrefix(name, envPrefix) {
		return false, nil
	}
	e, err := envEntry(name, value, 0, 0, 0)
	if err != nil {
		return false, err
	}
	if _, err := s.applyEntries([]entry{e}, nil); err != nil {
		return false, err
	}
	return true, nil
}

// SettingsFromYAML returns the defaults with the `.yml` text applied.
func SettingsFromYAML(text string) (Settings, error) {
	s := DefaultSettings()
	if _, err := s.ApplyYAML(text); err != nil {
		return DefaultSettings(), err
	}
	return s, nil
}

// SettingsFromFile reads a `.yml` file by its name and returns the defaults with its text applied.
// Nothing is read when the package starts: a program calls this itself.
func SettingsFromFile(path string) (Settings, error) {
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		return DefaultSettings(), err
	}
	return SettingsFromYAML(string(data))
}

// SettingsFromEnv returns the defaults with the environment variables that have the prefix
// RICEMATH_ASTROOBS_ applied, in the order that the environment lists them.
func SettingsFromEnv() (Settings, error) {
	s := DefaultSettings()
	for _, kv := range os.Environ() {
		name, value, _ := strings.Cut(kv, "=")
		if _, err := s.ApplyEnvVar(name, value); err != nil {
			return DefaultSettings(), err
		}
	}
	return s, nil
}
