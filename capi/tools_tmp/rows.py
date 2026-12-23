p = 'capi/tests/uncertain_propagate.rs'
s = open(p).read()
t = ''
for l in open('capi/tools_tmp/exports.txt'):
    parts = [x.strip() for x in l.strip()[len('prop! { '):-2].split(',')]
    base, cname, path, n = parts[:4]
    t += '    row!(table, "%s", %s, %s, %s);\n' % (base, n, cname, path.split('::')[1])
open(p, 'w').write(s.replace('//ROWS\n', t))
