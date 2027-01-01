# Writes src/c*.rs: one small function for every method of the standard library that is in
# daily use, for values of many kinds, in every way such a value can get into a function.
# `python3 make.py 10 3` keeps every 10th, starting with the 3rd. That is what is checked in.
# Without numbers it makes all of them, more than twelve thousand, which take some minutes to build.
import re,os,sys
D=os.path.dirname(os.path.abspath(__file__))
class T:
    def __init__(s,ty,lits,pred,key,tags,mp=None): s.ty,s.l,s.p,s.k,s.t,s.mp=ty,lits,pred,key,set(tags.split()),mp or key
# x is a reference to one
E={
 'i32':T('i32',['3','1','2','1'],'*x > 1','*x as i64','eq ord hash clone copy default num show plain'),
 'u8':T('u8',['3','1','2','1'],'*x > 1','*x as i64','eq ord hash clone copy default num show plain'),
 'usize':T('usize',['3','1','2','1'],'*x > 1','*x as i64','eq ord hash clone copy default num show plain'),
 'u64':T('u64',['3','18446744073709551615','2','1'],'*x > 1','(*x % 100) as i64','eq ord hash clone copy default show plain'),
 'f64':T('f64',['3.5','1.0','2.25','1.0'],'*x > 1.0','*x as i64','eq pord clone copy default num show plain'),
 'bool':T('bool',['true','false','true','false'],'*x','*x as i64','eq ord hash clone copy default show plain'),
 'char':T('char',["'c'","'a'","'ß'","'a'"],"*x != 'a'",'*x as i64','eq ord hash clone copy default show plain'),
 'string':T('String',['"cc".to_string()','"a".to_string()','"bé".to_string()','"a".to_string()'],'x.len() > 1','x.len() as i64','eq ord hash clone default show text'),
 'text':T("&'static str",['"cc"','"a"','"bé"','"a"'],'x.len() > 1','x.len() as i64','eq ord hash clone copy default show text'),
 'own':T('Own',['Own::new(3, "c")','Own::new(1, "a")','Own::new(2, "b")','Own::new(1, "a")'],'x.n > 1','x.n','eq ord hash clone default show'),
 'pair':T('Pair',['Pair(3, 1)','Pair(1, 2)','Pair(2, 2)','Pair(1, 2)'],'x.0 > 1','x.0 as i64','eq ord hash clone copy default'),
 'kind':T('Kind',['Kind::Two(3)','Kind::One','Kind::Named { a: 2, b: "b".to_string() }','Kind::One'],'!matches!(x, Kind::One)','x.size()','eq ord hash clone default'),
 'odd':T('Odd',['Odd(3)','Odd(-1)','Odd(2)','Odd(1)'],'x.0 > 1','x.0 as i64','eq ord hash clone default'),
 'bare':T('Bare',['Bare(3)','Bare(1)','Bare(2)','Bare(1)'],'x.0 > 1','x.0 as i64',''),
 'tup':T('(i32, String)',['(3, "c".to_string())','(1, "a".to_string())','(2, "b".to_string())','(1, "a".to_string())'],'x.0 > 1','x.0 as i64','eq ord hash clone default'),
 'opt':T('Option<String>',['Some("c".to_string())','None','Some("b".to_string())','None'],'x.is_some()','x.iter().count() as i64','eq ord hash clone default'),
 'list':T('Vec<i32>',['vec![3, 1]','vec![1]','vec![2, 2, 2]','vec![1]'],'x.len() > 1','x.len() as i64','eq ord hash clone default'),
 'boxed':T('Box<Own>',['Box::new(Own::new(3, "c"))','Box::new(Own::new(1, "a"))','Box::new(Own::new(2, "b"))','Box::new(Own::new(1, "a"))'],'x.n > 1','x.n','eq ord hash clone default show'),
 'rc':T('Rc<Own>',['Rc::new(Own::new(3, "c"))','Rc::new(Own::new(1, "a"))','Rc::new(Own::new(2, "b"))','Rc::new(Own::new(1, "a"))'],'x.n > 1','x.n','eq ord hash clone default show'),
 'arr':T('[u8; 2]',['[3, 1]','[1, 0]','[2, 9]','[1, 0]'],'x[0] > 1','x[0] as i64','eq ord hash clone copy default'),
 'dur':T('Duration',['Duration::from_millis(3)','Duration::from_millis(1)','Duration::from_millis(2)','Duration::from_millis(1)'],'x.as_millis() > 1','x.as_millis() as i64','eq ord hash clone copy default'),
}
# Without a `clone`, which is a way of its own through everything: `python3 make.py id` makes these.
E_ID=T('Id',['Id("cc".to_string())','Id("a".to_string())','Id("bé".to_string())','Id("a".to_string())'],'x.0.len() > 1','x.0.len() as i64','eq ord hash default')
# Numbers with 128 bits are something else to the interpreter: `python3 make.py wide` makes these.
E_WIDE={t:T(t,[a,'1','2','1'],'*x > 1','(*x % 100) as i64','eq ord hash clone copy default num show plain') for t,a in (('u128','340282366920938463463374607431768211400'),('i128','170141183460469231731687303715884105700'))}
only=None
ALL=list(E); CORE=['i32','string','own','text','kind','f64','pair','tup','opt','boxed']
out=[]; n=0; turn={}
def pick(tags,want,k):
    # k kinds of values that can do this, others for the next one
    if only: return [only] if set(tags)<=E[only].t else []
    l=[e for e in (ALL if tags else CORE) if set(tags)<=E[e].t|({'pord'} if 'ord' in E[e].t else set())]
    if want=='all': return l
    key=(tuple(tags),); i=turn.get(key,0); turn[key]=i+k; return [l[(i+j)%len(l)] for j in range(min(k,len(l)))]
def case(name,params,ret,body,args,show=None,dbg=True):
    # params: [(name, type)], args: how the caller makes them; what is `&mut` is shown afterwards
    global n; n+=1
    out.append((f'{name}_{n}',params,ret,body,args))
def fill(s,e,i='a'):
    t=E[e]
    s=s.replace('{T}',t.ty).replace('{p}',t.p).replace('{k}',t.k)
    for j in range(4): s=s.replace('{%d}'%j,t.l[j])
    return s
def container(kind,e):
    t=E[e]; l=t.l
    return {
     'vec':(f'Vec<{t.ty}>',f'vec![{", ".join(l)}]'),
     'array':(f'[{t.ty}; 4]',f'[{", ".join(l)}]'),
     'deque':(f'VecDeque<{t.ty}>',f'VecDeque::from(vec![{", ".join(l)}])'),
     'opt':(f'Option<{t.ty}>',f'Some({l[0]})'), 'none':(f'Option<{t.ty}>',f'None'),
     'ok':(f'Result<{t.ty}, String>',f'Ok({l[0]})'), 'err':(f'Result<{t.ty}, String>',f'Err("bad".to_string())'),
     'hset':(f'HashSet<{t.ty}>',f'HashSet::from([{", ".join(l)}])'), 'bset':(f'BTreeSet<{t.ty}>',f'BTreeSet::from([{", ".join(l)}])'),
     'hmap':(f'HashMap<String, {t.ty}>','HashMap::from(['+', '.join(f'("{k}".to_string(), {x})' for k,x in zip('abcd',l))+'])'),
     'bmap':(f'BTreeMap<i32, {t.ty}>','BTreeMap::from(['+', '.join(f'({k}, {x})' for k,x in zip((4,1,3,2),l))+'])'),
     'kmap':(f'HashMap<{t.ty}, i32>','HashMap::from(['+', '.join(f'({x}, {k})' for k,x in enumerate(l))+'])'),
     'kbmap':(f'BTreeMap<{t.ty}, i32>','BTreeMap::from(['+', '.join(f'({x}, {k})' for k,x in enumerate(l))+'])'),
     'cell':(f'RefCell<{t.ty}>',f'RefCell::new({l[0]})'), 'mutex':(f'Mutex<{t.ty}>',f'Mutex::new({l[0]})'),
     'box':(f'Box<{t.ty}>',f'Box::new({l[0]})'), 'rc':(f'Rc<{t.ty}>',f'Rc::new({l[0]})'), 'arc':(f'Arc<{t.ty}>',f'Arc::new({l[0]})'),
     'rcell':(f'Rc<RefCell<{t.ty}>>',f'Rc::new(RefCell::new({l[0]}))'), 'optbox':(f'Option<Box<{t.ty}>>',f'Some(Box::new({l[0]}))'),
     'vecopt':(f'Vec<Option<{t.ty}>>',f'vec![Some({l[0]}), None, Some({l[1]})]'), 'vecvec':(f'Vec<Vec<{t.ty}>>',f'vec![vec![{l[0]}, {l[1]}], vec![], vec![{l[2]}]]'),
     'one':(t.ty,l[0]),
    }[kind]
def nice(s): return re.sub(r'\W+','_',s).strip('_')[:28].lower()
def add(kind,lines,mode,k=3,tags=''):
    '''One line: `expression : type` or `statement;`. `a` is the container. mode: r looks at it, m changes it, o takes it.'''
    for line in lines.strip().split('\n'):
        line=line.strip()
        if not line: continue
        tg=tags
        if line.startswith('['): x,line=line[1:].split(']',1); tg=(tags+' '+x).strip(); line=line.strip()
        body,ret=(line.rsplit(' : ',1)+[''])[:2] if ' : ' in line else (line,'')
        for q,e in enumerate(pick(tg.split(),None,k)):
            ty,mk=container(kind,e); b=fill(body,e); r=fill(ret,e); nm=f'{kind}_{e}_{nice(body)}'
            nob='&' if mode=='r' else '&mut ' if mode=='m' else ''
            life="'_ " if 0 else ''
            # a parameter
            case(nm,[('a',nob+ty)],r,b,[(nob,mk)])
            lent='&' in r
            # made right here
            if q!=1 and not lent and mode!='o' and re.search(r'\*a\b|\(a[,)]|\ba @|in a \{|match a |= a |Some\(a|: a\b|a & |&\*a|\{a',b): case(nm+'_here',[('_n','i32')],f'({r or "()"}, {ty})',f'let mut v: {ty} = {mk}; let r = {{ let a = {nob}v; {b} }}; (r, v)',[('', '1')])
            elif q!=1 and not lent: case(nm+'_here',[('_n','i32')],(r if mode=='o' else f'({r or "()"}, {ty})'),f'#[allow(unused_mut)] let mut a: {ty} = {mk}; '+(f'let r = {{ {b} }}; (r, a)' if mode!='o' else b),[('', '1')])
            # a field of something
            if q!=0 and mode!='o': case(nm+'_in',[('h',nob+f'Holder<{ty}>')],r,'let a = '+nob+'h.x; h.count.get(); '+b if 0 else b_field(b,nob),[(nob,f'Holder {{ id: 7, x: {mk}, name: "h".to_string() }}')])
def b_field(b,nob): return re.sub(r'(?<![\w.\'"])a(?=[.\[])','h.x',re.sub(r'(?<![\w.\'"&])a(?![\w.\[\'"(])','('+nob.strip()+(' ' if 'mut' in nob else '')+'h.x)',b))
def one(params,ret,body,args,name): case(name,params,ret,body,args)
exec(open(os.path.join(D,'table.py')).read())
EVERY,AT=(int(x) for x in (sys.argv[1:3] if len(sys.argv)>2 else (1,0)))
usual=len(out); E['id']=E_ID; only='id'; exec(open(os.path.join(D,'table.py')).read())
ids=len(out); E.update(E_WIDE)
for only in E_WIDE: exec(open(os.path.join(D,'table.py')).read())
WHICH=next((k for k in ('id','wide') if k in sys.argv),'')
drop=set(open(os.path.join(D,'drop.txt')).read().split()) if os.path.exists(os.path.join(D,'drop.txt')) else set()
seen=set(); kept=0; files={}
for at,(nm,params,ret,body,args) in enumerate(out):
    k=(tuple(params),ret,body)
    if k in seen or nm in drop: continue
    seen.add(k)
    if len(seen)%EVERY!=AT or ('' if at<usual else 'id' if at<ids else 'wide')!=WHICH: continue
    kept+=1; files.setdefault(kept//400,[]).append((nm,params,ret,body,args))
for f in os.listdir(D+'/src'):
    if f.startswith('c') and f[1:-3].isdigit(): os.remove(D+'/src/'+f)
for i,l in files.items():
    s='#![allow(warnings)]\nuse crate::kinds::*;\n'
    for nm,params,ret,body,args in l:
        ps=', '.join(f'{p}: {t}' for p,t in params); refs=sum('&' in t.replace("&'static",'') for _,t in params)
        life="<'a>" if '&' in (ret or '').replace("&'static",'') or "'a" in (ret or '') or 'Iter<' in ret else ''
        if life: ps=re.sub(r"&(?!'static)",r"&'a ",ps); ret=re.sub(r"&(?!'static)",r"&'a ",ret)
        s+=f'pub fn {nm}{life}({ps}){" -> "+ret if ret else ""} {{ {body} }}\n'
    s+='pub fn run(t: &mut Told) {\n'
    for nm,params,ret,body,args in l:
        pre=''; call=[]
        for j,((nob,mk),(p,t)) in enumerate(zip(args,params)):
            if nob: pre+=f'let mut p{j}: {t[len(nob):]} = {mk}; '; call.append(f'{nob}p{j}')
            else: call.append(mk)
        wrap=None
        if len(args)==1 and args[0][1].startswith('WRAP'): wrap=args[0][1][4:]; call=['5']; pre=''
        after=''.join(f' format!(" | {{:?}}", p{j})' for j,(nob,_) in enumerate(args) if nob=='&mut ')
        s+=f'    t.one("c{i}::{nm}", || {{ {pre}let r = format!("{{:?}}", {{ {(wrap or '%s') % (nm+'('+", ".join(call)+')')} }}); r{" + &"+after.strip() if after else ""} }});\n'
    s+='}\n'
    open(f'{D}/src/c{i}.rs','w').write(s)
# `open.py` writes these.
l=[f'c{i}' for i in files]+(['g0'] if os.path.exists(D+'/src/g0.rs') else [])
open(D+'/src/lib.rs','w').write('pub mod kinds;\n'+''.join(f'pub mod {i};\n' for i in l)+'pub fn all(t: &mut kinds::Told) { '+' '.join(f'{i}::run(t);' for i in l)+' }\n')
print(kept,'functions in',len(files),'files')
