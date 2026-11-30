L=open('run.js').read().split('\n')
t='\n'.join(L[:22]+L[176:])
t=t.replace("path.resolve(__dirname, '../../screenshots')","path.resolve(__dirname, '../shots/dev3')")
open('run-tail2.js','w').write(t)
