# Writes drop.txt: the functions that rustc does not take, which nobody finds out by looking at them.
# For a new line in table.py or a new version of rustc. It changes src/, so run it in a copy.
import subprocess,json,re,os,sys
# `python3 fit.py`, then `python3 fit.py id` and `python3 fit.py wide`.
drop=set() if len(sys.argv)<2 else set(open('drop.txt').read().split())
if not drop: open('drop.txt','w')
for i in range(12):
    subprocess.run(['python3','make.py']+sys.argv[1:],check=True,capture_output=True)
    r=subprocess.run(['cargo','check','--message-format=json'],capture_output=True,text=True); new=set()
    for l in r.stdout.splitlines():
        m=json.loads(l).get('message')
        if not m or m['level']!='error': continue
        for s in m['spans']:
            f=open(s['file_name']).read().split('\n'); ln=f[s['line_start']-1]
            g=re.search(r'"c\d+::(\w+)"',ln) or re.match(r'pub fn (\w+)',ln)
            if g and s['is_primary']: new.add(g[1])
    print(i,len(new)); 
    if not new: print(r.stderr[-600:]); break
    drop|=new; open('drop.txt','w').write('\n'.join(sorted(drop)))
