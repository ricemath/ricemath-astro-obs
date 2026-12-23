import re,sys
for f in sys.argv[1:]:
    L=open(f).read().split('\n'); out=[]; block=[]
    for line in L:
        if line.startswith('///'):
            block.append(line)
        else:
            if line.startswith('pub fn ') and block:
                txt='\n'.join(block)
                if '# How it fits' not in txt and '# See also' in txt:
                    m=re.search(r'\[`(\w+)`\]',txt.split('# See also')[1])
                    rel=m.group(1)
                    i=block.index('/// # See also')
                    ins=['/// # How it fits','///',f'/// This form of [`{rel}`] carries a standard deviation with each number.','///']
                    block[i:i]=ins
            out+=block; block=[]
            out.append(line)
    out+=block
    open(f,'w').write('\n'.join(out))
