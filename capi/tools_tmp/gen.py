import re, glob, os
out = []
for f in sorted(glob.glob('src/*.rs')):
    mod = os.path.basename(f)[:-3]
    s = open(f).read()
    for m in re.finditer(r'pub fn (\w+)_propagate\(\s*value: \[f64; (\d+)\]', s):
        base = m.group(1)
        n = int(m.group(2))
        pm = re.search(r'pub fn ' + base + r'(?:<[^>]*>)?\(([^)]*)\)', s)
        if not pm:
            print("NOPLAIN", base)
            continue
        names = re.findall(r'(\w+):', pm.group(1))
        if len(names) != n:
            print("MISMATCH", base, n, names)
        out.append((mod, base, n, names))
for o in out:
    print(o)
print(len(out))

with open('capi/tools_tmp/exports.txt', 'w') as fh:
    for mod, base, n, names in out:
        fh.write('prop! { %s, rm_astroobs_%s_propagate, %s::%s_propagate, %d, %s }\n' % (base, base, mod, base, n, ', '.join(names)))
