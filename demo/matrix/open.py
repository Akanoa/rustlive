# Writes src/g*.rs: functions and methods with type parameters, for every bound in daily use, in
# every place where such a value can be, and called for several types each.
import re,os,sys
D=sys.argv[3] if len(sys.argv)>3 else os.path.dirname(os.path.abspath(__file__))
EVERY,AT=(int(x) for x in (sys.argv[1:3] if len(sys.argv)>2 else (1,0)))
items=[]; n=0
def nice(s): return re.sub(r'\W+','_',s).strip('_')[:30].lower()
def put(owner,name,code,calls):
    '''calls: (what T is, statements before, the call, what to look at afterwards)'''
    global n; n+=1
    items.append((owner,name,code,calls))
def show(after): return ''.join(f' + &format!(" | {{:?}}", {a})' for a in after)
def lines(s): return [((l.rsplit(' : ',1)+[''])[:2] if ' : ' in l else (l,'')) for l in (x.strip() for x in s.strip().split('\n')) if l]
arrow=lambda r: f' -> {r}' if r else ''

# ---- something to write to, or to read from ----
def bound(tag,b,bodies,insts,dyn=None,by='&mut '):
    '''The body calls the value `w`. insts: name, type, expression, how to look at it afterwards'''
    for body,ret in lines(bodies):
        i=len(items); nm=f'{tag}_{nice(body)}_{i}'
        ref=by.strip()+(' ' if 'mut' in by else '')
        f=lambda b,w: re.sub(r'(?<![\w.])w(?![\w(])',w,b)
        # `w` is a `&mut W` here, and `self.out` a `W`
        put('',nm+'_ref',f'pub fn {nm}_ref<W: {b}>(w: {ref}W){arrow(ret)} {{ {body} }}',[(k,f'let mut v: {t} = {e};',f'{nm}_ref({ref}v)',[s.replace('$','v')] if s else []) for k,t,e,s in insts])
        put('',nm+'_impl',f'pub fn {nm}_impl(w: {ref}impl {b}){arrow(ret)} {{ {body} }}',[(k,f'let mut v: {t} = {e};',f'{nm}_impl({ref}v)',[s.replace('$','v')] if s else []) for k,t,e,s in insts[:2]])
        put('',nm+'_own',f'pub fn {nm}_own<W: {b}>(mut w: W){arrow(ret)} {{ {body} }}',[(k,f'let mut v: {t} = {e};',f'{nm}_own(v)',[]) for k,t,e,s in insts])
        if dyn: put('',nm+'_dyn',f'pub fn {nm}_dyn(w: {ref}dyn {b}){arrow(ret)} {{ {body} }}',[(k,f'let mut v: {t} = {e};',f'{nm}_dyn({ref}v)',[s.replace('$','v')] if s else []) for k,t,e,s in insts])
        O='O'+tag.capitalize()
        put(f'impl<W: {b}> {O}<W>',f'{O}::{nm}_in',f'pub fn {nm}_in(&mut self){arrow(ret)} {{ self.n += 1; {f(body,"self.out")} }}',[(k,f'let mut v = {O} {{ out: {{ let v: {t} = {e}; v }}, n: 1 }};',f'v.{nm}_in()',['v.n']+([s.replace('$','v.out')] if s else [])) for k,t,e,s in insts])
        put(f"impl<'a, W: {b}> S{tag}<'a> for &'a mut {O}<W>",f'{O}::{nm}_tr',f'fn {nm}_tr(self){arrow(ret)} {{ {f(body,"self.out")} }}',[(k,f'let mut v = {O} {{ out: {{ let v: {t} = {e}; v }}, n: 1 }};',f'(&mut v).{nm}_tr()',[s.replace('$','v.out')] if s else []) for k,t,e,s in insts[:3]])
    return
def decl(tag,b): return f'pub struct O{tag.capitalize()}<W> {{ pub out: W, pub n: usize }}\n'
FW='''
w.write_str("ab") : fmt::Result
w.write_char('x') : fmt::Result
write!(w, "{}-{:?}", 1, "a") : fmt::Result
writeln!(w) : fmt::Result
{ w.write_str("a")?; w.write_char('b')?; writeln!(w, "{:>4}", 7)?; Ok(()) } : fmt::Result
{ for i in 0..3 { if i > 0 { let _ = w.write_str(", "); } let _ = write!(w, "{i}"); } }
{ let s = String::from("xy"); w.write_str(&s).map_err(|_| s.len()) } : Result<(), usize>
write!(w, "{}", if 1 + 1 == 2 { "yes" } else { "no" }).is_ok() : bool
'''
bound('fw','fmt::Write',FW,[('String','String','String::from("s")','$'),('mutString','&mut String','Box::leak(Box::new(String::from("s")))','$'),('dyn','&mut dyn fmt::Write','Box::leak(Box::new(String::from("s"))) as &mut dyn fmt::Write',''),('Upper','Upper','Upper("s".to_string())','$.0')],1)
IW='''
w.write_all(b"ab").is_ok() : bool
w.write(&[1, 2, 3]).unwrap() : usize
write!(w, "{}-{:?}", 1, "a").is_ok() : bool
w.flush().is_ok() : bool
{ w.write_all("é".as_bytes())?; writeln!(w, "{:03}", 7)?; w.flush()?; Ok(()) } : std::io::Result<()>
{ let mut n = 0; for l in ["a", "bc"] { w.write_all(l.as_bytes()).unwrap(); n += l.len(); } n } : usize
'''
bound('iw','std::io::Write',IW,[('Vec','Vec<u8>','vec![9]','$'),('mutVec','&mut Vec<u8>','Box::leak(Box::new(vec![9]))','$'),('Cursor','std::io::Cursor<Vec<u8>>','std::io::Cursor::new(vec![9])','$'),('Buf','std::io::BufWriter<Vec<u8>>','std::io::BufWriter::new(vec![])','$'),('Box','Box<dyn std::io::Write>','Box::new(std::io::sink())','')],1)
IR='''
{ let mut s = String::new(); w.read_to_string(&mut s).unwrap(); s } : String
{ let mut b = [0u8; 3]; w.read_exact(&mut b).unwrap(); b } : [u8; 3]
{ let mut b = vec![]; let n = w.read_to_end(&mut b).unwrap(); (b, n) } : (Vec<u8>, usize)
{ let mut b = [0u8; 2]; let n = w.read(&mut b)?; Ok((n, b[0])) } : std::io::Result<(usize, u8)>
'''
RD=[('bytes',"&'static [u8]",'&b"ab\\ncd\\n"[..]','$'),('Cursor','std::io::Cursor<Vec<u8>>','std::io::Cursor::new(b"ab\\ncd\\n".to_vec())','$'),('Box','Box<dyn std::io::Read>','Box::new(&b"abcd"[..])',''),('File','std::io::BufReader<std::io::Cursor<Vec<u8>>>','std::io::BufReader::new(std::io::Cursor::new(b"ab\\ncd\\n".to_vec()))','')]
bound('ir','std::io::Read',IR,RD,1)
BR='''
{ let mut s = String::new(); let n = w.read_line(&mut s).unwrap(); (s, n) } : (String, usize)
{ let mut b = vec![]; w.read_until(b'b', &mut b).unwrap(); b } : Vec<u8>
{ let mut l = vec![]; loop { let mut s = String::new(); if w.read_line(&mut s).unwrap() == 0 { break; } l.push(s.trim().to_string()); } l } : Vec<String>
'''
bound('br','std::io::BufRead',BR,[RD[0],RD[1],RD[3]],1)

# ---- what can become something else ----
def conv(tag,b,bodies,insts,ways=('own','impl','in')):
    for body,ret in lines(bodies):
        i=len(items); nm=f'{tag}_{nice(body)}_{i}'; f=lambda w: re.sub(r'(?<![\w.])x(?![\w(])',w,body)
        if 'own' in ways: put('',nm+'_own',f'pub fn {nm}_own<X: {b}>(x: X){arrow(ret)} {{ {body} }}',[(k,'',f'{nm}_own({e})',[]) for k,t,e in insts])
        if 'impl' in ways: put('',nm+'_impl',f'pub fn {nm}_impl(m: i32, x: impl {b}){arrow(ret)} {{ {body} }}',[(k,'',f'{nm}_impl(1, {e})',[]) for k,t,e in insts])
        if 'ref' in ways: put('',nm+'_ref',f'pub fn {nm}_ref<X: {b}>(x: &X){arrow(ret)} {{ {body} }}',[(k,'',f'{nm}_ref(&{e})',[]) for k,t,e in insts])
        if '{x' in body: ways=tuple(w for w in ways if w not in('in','seen'))
        if 'in' in ways: put(f'impl<X: {b}> Has<X>',f'Has::{nm}_in',f'pub fn {nm}_in(self){arrow(ret)} {{ {f("self.x")} }}',[(k,f'let v = Has {{ x: {e}, n: 1 }};',f'v.{nm}_in()',[]) for k,t,e in insts])
        if 'seen' in ways: put(f'impl<X: {b}> Has<X>',f'Has::{nm}_seen',f'pub fn {nm}_seen(&self){arrow(ret)} {{ {f("self.x")} }}',[(k,f'let v = Has {{ x: {e}, n: 1 }};',f'v.{nm}_seen()',[]) for k,t,e in insts])
S=[('str','&str','"ab"'),('String','String','"ab".to_string()'),('char','char',"'c'"),('Box','Box<str>','Box::<str>::from("ab")'),('Cow','Cow<str>','Cow::Borrowed("ab")')]
conv('istr','Into<String>','x.into() : String\n{ let s: String = x.into(); s.len() } : usize\nSome(x.into()) : Option<String>\n{ let mut l = vec!["a".to_string()]; l.push(x.into()); l } : Vec<String>\nOwn { n: 1, s: x.into() } : Own\nformat!("{}!", x.into()) : String\n{ let m = BTreeMap::from([(x.into(), 1)]); m } : BTreeMap<String, i32>',S)
conv('ii64','Into<i64>','x.into() : i64\nx.into() + 1 : i64\n{ let n: i64 = x.into(); n * 3_000_000_000 } : i64\nformat!("{}", x.into()) : String\nVal::Num(x.into()) : Val\nx.into().checked_pow(2) : Option<i64>',[('i32','i32','-3i32'),('u8','u8','200u8'),('i64','i64','5i64'),('u32','u32','4_000_000_000u32'),('bool','bool','true')])
conv('if64','Into<f64>','x.into() : f64\nx.into() / 2.0 : f64\nformat!("{:?}", x.into()) : String',[('f32','f32','0.1f32'),('i32','i32','3'),('f64','f64','0.1'),('u8','u8','7u8')])
conv('ival','Into<Val>','x.into() : Val\nSome(x.into()) : Option<Val>\n{ let mut m = BTreeMap::new(); m.insert(1, x.into()); m } : BTreeMap<i32, Val>\nmatches!(x.into(), Val::Num(_)) : bool\nBox::new(x.into()) : Box<Val>\nvec![x.into(), Val::Nil] : Vec<Val>\nx.into().size() : usize',[('i32','i32','3i32'),('u8','u8','3u8'),('bool','bool','true'),('str','&str','"a"'),('String','String','"b".to_string()'),('opt','Option<i32>','Some(3)'),('vec','Vec<i32>','vec![1, 2]'),('Val','Val','Val::Nil'),('Own','Own','Own::new(1, "o")')])
conv('ipath','Into<PathBuf>','x.into() : PathBuf\nx.into().join("c") : PathBuf',[('str','&str','"a/b"'),('PathBuf','PathBuf','PathBuf::from("a/b")'),('String','String','"a".to_string()')])
conv('ierr','Into<Box<dyn std::error::Error>>','x.into().to_string() : String\nErr(x.into()) : Result<(), Box<dyn std::error::Error>>',[('str','&str','"bad"'),('String','String','"bad".to_string()'),('fmt','fmt::Error','fmt::Error')])
conv('iopt','Into<Option<i32>>','x.into() : Option<i32>\nx.into().unwrap_or(9) : i32',[('i32','i32','3'),('some','Option<i32>','Some(4)'),('none','Option<i32>','None::<i32>')])
conv('ibytes','Into<Vec<u8>>','x.into() : Vec<u8>\nx.into().len() : usize',[('str','&str','"ab"'),('String','String','"ab".to_string()'),('Vec','Vec<u8>','vec![1u8]')])
conv('iarc','Into<Arc<str>>','x.into() : Arc<str>\nx.into().len() : usize',[('str','&str','"ab"'),('String','String','"ab".to_string()')])
conv('tryi','TryInto<u8>','x.try_into().ok() : Option<u8>\nx.try_into().is_err() : bool\nx.try_into().unwrap_or(1) : u8',[('i32','i32','300i32'),('u64','u64','7u64'),('i64','i64','-1i64')])
A=[('str','&str','"ab"'),('String','String','"ab".to_string()'),('ref','&String','&"ab".to_string()'),('Cow','Cow<str>','Cow::Borrowed("ab")'),('Box','Box<str>','Box::<str>::from("ab")')]
conv('astr','AsRef<str>','x.as_ref().len() : usize\nx.as_ref().to_string() : String\nx.as_ref() == "ab" : bool\nformat!("{}!", x.as_ref()) : String\nx.as_ref().chars().rev().collect::<String>() : String\n{ let s = x.as_ref(); s.starts_with(\'a\') } : bool\nmatch x.as_ref() { "ab" => 1, _ => 2 } : i32\nx.as_ref().parse::<i32>().is_err() : bool',A,('own','impl','ref','seen'))
conv('apath','AsRef<Path>','x.as_ref().to_path_buf() : PathBuf\nx.as_ref().join("c") : PathBuf\nx.as_ref().exists() : bool\nx.as_ref().display().to_string() : String\nx.as_ref().extension().is_some() : bool\nstd::fs::read_to_string(&x).is_err() : bool\nstd::fs::read_to_string(x.as_ref()).is_err() : bool',[('str','&str','"/no/a.b"'),('String','String','"/no/a.b".to_string()'),('PathBuf','PathBuf','PathBuf::from("/no/a.b")'),('Path','&Path','Path::new("/no/a.b")'),('ref','&PathBuf','&PathBuf::from("/no/a.b")')],('own','impl','ref','seen'))
conv('abytes','AsRef<[u8]>','x.as_ref().len() : usize\nx.as_ref()[0] : u8\nx.as_ref().to_vec() : Vec<u8>\nx.as_ref().iter().map(|b| *b as u32).sum::<u32>() : u32\nx.as_ref().first().copied() : Option<u8>',[('str','&str','"ab"'),('String','String','"ab".to_string()'),('Vec','Vec<u8>','vec![1u8, 2]'),('slice','&[u8]','&[3u8, 4][..]'),('arr','[u8; 2]','[5u8, 6]')],('own','ref','seen'))
conv('alist','AsRef<[Own]>','x.as_ref().len() : usize\nx.as_ref().iter().map(|o| o.n).sum::<i64>() : i64\nx.as_ref().first().cloned() : Option<Own>',[('Vec','Vec<Own>','vec![Own::new(1, "a"), Own::new(2, "b")]'),('arr','[Own; 1]','[Own::new(3, "a")]')],('own','ref','seen'))
conv('bstr','std::borrow::Borrow<str>','x.borrow().len() : usize\nx.borrow().to_uppercase() : String',A[:2],('own','ref'))
conv('dstr','std::ops::Deref<Target = str>','x.len() : usize\nx.to_uppercase() : String\n&**x == "ab" : bool',[a for a in A[1:] if a[0]!='ref'],('own','ref'))
SH=[('i32','i32','3'),('str','&str','"a"'),('String','String','"b".to_string()'),('f64','f64','1.5'),('char','char',"'c'"),('Own','Own','Own::new(1, "o")'),('box','Box<Own>','Box::new(Own::new(1, "o"))'),('ref','&Own','&Own::new(1, "o")'),('args','bool','true')]
conv('show','fmt::Display','x.to_string() : String\nformat!("{x}") : String\nformat!("[{:>6}]", x) : String\nformat!("{}{}", x, 1) : String\nx.to_string().len() : usize\n{ let mut s = String::new(); s.push_str(&x.to_string()); s.push_str(&format!("{x}")); s } : String\nErr(format!("bad {x}")) : Result<(), String>',SH,('own','impl','ref','in','seen'))
DB=SH+[('vec','Vec<i32>','vec![1, 2]'),('opt','Option<Own>','Some(Own::new(1, "o"))'),('pair','Pair','Pair(1, 2)'),('kind','Kind','Kind::Two(2)'),('tup','(i32, String)','(1, "a".to_string())')]
conv('dbg','fmt::Debug','format!("{x:?}") : String\nformat!("{:#?}", x) : String\nformat!("{:?}", Some(&x)) : String\n{ let l = vec![x]; format!("{l:?}") } : String',DB,('own','impl','seen'))
conv('cln','Clone + fmt::Debug','{ let y = x.clone(); format!("{y:?}") } : String\n{ let l = vec![x.clone(), x.clone()]; format!("{l:?} {}", l.len()) } : String\nformat!("{:?}", Some(x.clone())) : String',DB,('own','ref','seen'))
conv('trait','Area','x.area() : i64\nx.area() + 1 : i64\nx.name() : String\nx.twice() : i64\nformat!("{} {}", x.name(), x.area()) : String',[('Own','Own','Own::new(4, "o")'),('Pair','Pair','Pair(2, 3)'),('i32','i32','5'),('String','String','"abc".to_string()'),('ref','&Own','&Own::new(4, "o")'),('box','Box<dyn Area>','Box::new(Pair(1, 2))'),('vec','Vec<Pair>','vec![Pair(1, 1), Pair(2, 2)]')],('own','impl','ref','in','seen'))
conv('loud','Loud','x.loud() : String\nx.loud().len() : usize',SH[:6],('own','ref','seen'))
conv('num','Copy + std::ops::Add<Output = X> + PartialOrd + fmt::Debug','format!("{:?}", x + x) : String\nx + x > x : bool\nformat!("{:?}", if x < x + x { x } else { x + x }) : String',[('i32','i32','3'),('f64','f64','1.5'),('u8','u8','4u8'),('dur','Duration','Duration::from_millis(3)'),('Add2','Add2','Add2(4)')],('own','ref'))
conv('ord','Ord + Clone + fmt::Debug','format!("{:?}", x.clone().max(x)) : String\nx.cmp(&x) == Ordering::Equal : bool\n{ let mut l = vec![x.clone(), x]; l.sort(); format!("{l:?}") } : String',[('i32','i32','3'),('String','String','"a".to_string()'),('Odd','Odd','Odd(3)'),('Own','Own','Own::new(1, "o")')],('own',))
conv('eq','PartialEq + fmt::Debug','x == x : bool\nvec![&x].contains(&&x) : bool',[('i32','i32','3'),('f64','f64','f64::NAN'),('String','String','"a".to_string()'),('Odd','Odd','Odd(3)'),('vec','Vec<Own>','vec![Own::new(1, "o")]')],('own','ref','seen'))

# ---- types with a parameter ----
L=[('i32','i32',['3','1','2']),('String','String',['"cc".to_string()','"a".to_string()','"b".to_string()']),('Own','Own',['Own::new(3, "c")','Own::new(1, "a")','Own::new(2, "b")']),('Odd','Odd',['Odd(3)','Odd(-1)','Odd(2)']),('opt','Option<Kind>',['Some(Kind::Two(1))','None','Some(Kind::One)']),('box','Box<Own>',['Box::new(Own::new(3, "c"))','Box::new(Own::new(1, "a"))','Box::new(Own::new(2, "b"))'])]
def meth(ty,head,mk,bodies,insts=L):
    for l in lines(bodies):
        body,ret=l; b=''
        if body.startswith('['): b,body=body[1:].split('] ',1)
        slf,body=body.split(' ; ',1); args=''
        if '|' in slf: slf,args=slf.split('|')
        i=len(items); nm=f'm_{nice(body)}_{i}'
        calls=[]
        for k,t,e in insts:
            fill=lambda s: s.replace('{T}',t).replace('{0}',e[0]).replace('{1}',e[1]).replace('{2}',e[2])
            a=''.join(', '+{'x: T':e[1],'x: &T':'&'+e[1],'i: usize':'1','k: &str':'"b"','k: String':'"z".to_string()','l: Vec<T>':f'vec![{e[1]}]','l: &[T]':f'&[{e[2]}, {e[0]}]','o: Option<T>':f'Some({e[2]})','x: impl Into<T>':e[1]}[p.strip()] for p in args.split(',') if p.strip())
            pre=f'let mut v: {ty.replace("<T>","<"+t+">")} = {fill(mk)};'
            if slf=='new': calls.append((k,'',f'{ty.split("<")[0]}::<{t}>::{nm}({a[2:]})',[])); continue
            calls.append((k,pre,f'v.{nm}({a[2:]})',['v'] if slf!='self' else []))
        ps=', '.join(x for x in ('' if slf=='new' else slf,args) if x)
        put(head.replace('$',(': '+b) if b else ''),f'{ty.split("<")[0]}::{nm}',f'pub fn {nm}({ps}){arrow(ret)} {{ {body} }}',calls)
ST='''
&self ; self.items.len() : usize
&self ; self.items.is_empty() : bool
&self ; self.items.last() : Option<&T>
&self|i: usize ; self.items.get(i) : Option<&T>
&self|i: usize ; &self.items[i] : &T
&mut self|x: T ; self.items.push(x);
&mut self|x: T ; { self.items.push(x); self.top += 1; self } : &mut Self
&mut self ; self.items.pop() : Option<T>
&mut self ; { let x = self.items.pop()?; self.top -= 1; Some(x) } : Option<T>
&mut self|x: T ; { let old = std::mem::replace(&mut self.items[0], x); old } : T
&mut self|x: T ; self.items.insert(0, x);
&mut self|i: usize ; self.items.remove(i) : T
&mut self ; self.items.last_mut() : Option<&mut T>
&mut self ; self.items.clear();
&mut self ; self.items.swap(0, 2);
&mut self ; self.items.reverse();
&mut self ; std::mem::take(&mut self.items) : Vec<T>
&mut self|l: Vec<T> ; self.items.extend(l);
&mut self|x: T ; match self.items.first_mut() { Some(y) => *y = x, None => self.items.push(x) }
self ; self.items : Vec<T>
self ; self.items.into_iter().rev().collect() : Vec<T>
self ; self.items.into_iter().next() : Option<T>
self ; { let Stack { items, top } = self; (items.len(), top) } : (usize, usize)
self ; Stack { top: 0, ..self } : Stack<T>
self|x: T ; { let mut s = self; s.items.push(x); s } : Self
new|x: T ; Stack { items: vec![x], top: 1 } : Stack<T>
new|x: T ; Self { items: vec![x], top: 1 } : Self
new|l: Vec<T> ; { let top = l.len(); Self { items: l, top } } : Self
[Clone] &self ; self.items.clone() : Vec<T>
[Clone] &self ; self.items.first().cloned() : Option<T>
[Clone] &self|l: &[T] ; { let mut a = self.items.clone(); a.extend_from_slice(l); a } : Vec<T>
[Clone] &self ; self.items.iter().rev().cloned().collect() : Vec<T>
[Clone] &self|x: &T ; Stack { items: vec![x.clone(); 2], top: 2 } : Stack<T>
[PartialEq] &self|x: &T ; self.items.contains(x) : bool
[PartialEq] &self|x: &T ; self.items.iter().position(|y| y == x) : Option<usize>
[PartialEq] &self|x: T ; self.items.iter().filter(|y| **y == x).count() : usize
[Ord] &self ; self.items.iter().max() : Option<&T>
[Ord] &mut self ; self.items.sort();
[Ord + Clone] &self ; { let mut a = self.items.clone(); a.sort(); a.dedup(); a } : Vec<T>
[fmt::Debug] &self ; format!("{:?}", self.items) : String
[fmt::Debug] &self ; self.items.iter().map(|x| format!("{x:?}")).collect::<Vec<_>>().join(",") : String
&self ; { let mut n = 0; for (i, _) in self.items.iter().enumerate() { n += i; } n } : usize
&mut self|x: impl Into<T> ; self.items.push(x.into());
'''
meth('Stack<T>','impl<T$> Stack<T>','Stack { items: vec![{0}, {1}, {2}], top: 3 }',ST)
TR='''
&self|k: &str ; self.map.get(k) : Option<&T>
&self|k: &str ; self.map.contains_key(k) : bool
&self ; self.map.keys().cloned().collect() : Vec<String>
&self ; self.map.values().collect() : Vec<&T>
&self ; self.map.iter().map(|(k, _)| k.len()).sum::<usize>() : usize
&mut self|k: String,x: T ; self.map.insert(k, x) : Option<T>
&mut self|k: &str ; self.map.remove(k) : Option<T>
&mut self|k: &str,x: T ; { if let Some(y) = self.map.get_mut(k) { *y = x; true } else { false } } : bool
&mut self|k: String,x: T ; self.map.entry(k).or_insert(x) : &mut T
&mut self|x: T ; { self.last = Some(Box::new(x)); }
&mut self ; self.last.take().map(|b| *b) : Option<T>
&self ; self.last.as_deref() : Option<&T>
&self ; self.last.is_some() : bool
[Clone] &self|k: &str ; self.map.get(k).cloned().or_else(|| self.last.as_ref().map(|b| (**b).clone())) : Option<T>
[Clone] &mut self|k: &str ; { let x = self.map.get(k).cloned(); if let Some(x) = &x { self.map.insert("copy".to_string(), x.clone()); } x.is_some() } : bool
[Default] &mut self|k: String ; { self.map.entry(k).or_default(); }
self ; self.map.into_values().collect() : Vec<T>
self ; self.map.into_iter().map(|(k, x)| (x, k)).collect() : Vec<(T, String)>
'''
meth('Table<T>','impl<T$> Table<T>','Table { map: BTreeMap::from([("a".to_string(), {0}), ("b".to_string(), {1})]), last: Some(Box::new({2})) }',TR,L[:1]+L[1:3]+L[4:5])
OB='''
&self ; &self.0 : &T
self ; self.0 : T
&mut self|x: T ; self.0 = x;
&mut self|x: T ; std::mem::swap(&mut self.0, &mut { x });
new|x: T ; Only(x) : Self
self|x: T ; (self.0, x) : (T, T)
self ; Some(self.0) : Option<T>
self ; Only(Only(self.0)) : Only<Only<T>>
[Clone] &self ; Only(self.0.clone()) : Only<T>
[PartialOrd] &self|x: &T ; self.0 < *x : bool
[PartialEq] &self|x: &T ; &self.0 == x : bool
[fmt::Debug] &self ; format!("<{:?}>", self.0) : String
'''
meth('Only<T>','impl<T$> Only<T>','Only({0})',OB)
# An `impl` for one kind only, and in another module than the type.
for k,t,a,b in(('i32','i32','self.0 + o.0','self.0 > 0'),('String','String','self.0 + &o.0','self.0.len() > 1'),('Own','Own','Own::new(self.0.n + o.0.n, "sum")','self.0.n > 1')):
    e=dict((x[0],x[2]) for x in L)[k]
    put(f'impl Only<{t}>','Only::join',f'pub fn join(self, o: Only<{t}>) -> Only<{t}> {{ Only({a}) }}',[(k,'',f'Only({e[0]}).join(Only({e[1]}))',[])])
    put(f'impl Only<{t}>','Only::big',f'pub fn big(&self) -> bool {{ {b} }}',[(k,'',f'Only({e[0]}).big()',[])])
    put(f'impl far::Far<{t}>','far::Far::meet',f'pub fn meet<K: Fnk>(self, o: far::Far<{t}>, k: &K) -> Result<far::Far<{t}>, String> {{ if k.stop() {{ return Err("stop".to_string()); }} let (a, b) = (Only(self.at), Only(o.at)); Ok(far::Far {{ at: a.join(b).0, on: self.on && o.on }}) }}',[(k,'',f'far::Far {{ at: {e[0]}, on: true }}.meet(far::Far {{ at: {e[1]}, on: true }}, &Nix)',[])])
put('impl<T: std::ops::Neg<Output = T>> std::ops::Neg for far::Far<T>','far::Far::neg','type Output = Self; fn neg(self) -> Self { Self { at: -self.at, on: self.on } }',[(k,'',f'-far::Far {{ at: {e}, on: true }}',[]) for k,e in(('i32','3'),('f64','1.5'),('Add2','Add2(4)'))])
put('impl<A, B> far::Far<(A, B)>','far::Far::pair','pub fn pair(self) -> (far::Far<A>, far::Far<B>) { (far::Far { at: self.at.0, on: self.on }, far::Far { at: self.at.1, on: self.on }) }',[(k,'',f'far::Far {{ at: {e}, on: true }}.pair()',[]) for k,e in(('nums','(1, 2u8)'),('mixed','(Own::new(1, "o"), "s".to_string())'),('val','(Val::Nil, vec![Val::Num(1)])'))])
put('impl<X: Into<Val>> From<Only<X>> for Val','Val::from','fn from(x: Only<X>) -> Val { Val::List(vec![x.0.into()]) }',[(k,f'let v: Val = Only({e}).into();','&v',[]) for k,e in(('i32','3'),('str','"a"'),('Val','Val::Nil'),('opt','Some(1)'))])
put('','from_all','pub fn from_all<X: Into<Val>>(l: Vec<X>) -> Vec<Val> { l.into_iter().map(Into::into).collect() }',[(k,'',f'from_all({e})',[]) for k,e in(('i32','vec![1, 2]'),('str','vec!["a"]'),('Val','vec![Val::Nil]'))])
put('','into_val','pub fn into_val<X: Into<Val>>(l: Vec<X>) -> Val { l.into_iter().collect() }',[(k,'',f'into_val({e})',[]) for k,e in(('i32','vec![1, 2]'),('str','vec!["a"]'),('Val','vec![Val::Nil]'))])
put('','two','pub fn two<A: fmt::Display, B: fmt::Debug + Clone>(a: A, b: &B) -> (String, B) { (format!("{a}{b:?}"), b.clone()) }',[(k,'',f'two({e})',[]) for k,e in(('a','1, &"x"'),('b','"y", &Own::new(1, "o")'),('c','Own::new(2, "p"), &vec![1u8]'))])
put('','biggest','pub fn biggest<T: PartialOrd + Copy>(l: &[T]) -> Option<T> { let mut m = *l.first()?; for &x in l { if x > m { m = x; } } Some(m) }',[(k,'',f'biggest(&{e})',[]) for k,e in(('i32','[1, 3, 2]'),('f64','[0.5, 2.5]'),('char',"['a', 'z']"),('Pair','[Pair(1, 2), Pair(1, 1)]'),('str','["b", "a"]'))])
put('','counts','pub fn counts<K: Ord + Clone>(l: &[K]) -> BTreeMap<K, usize> { let mut m = BTreeMap::new(); for k in l { *m.entry(k.clone()).or_insert(0) += 1; } m }',[(k,'',f'counts(&{e})',[]) for k,e in(('i32','[1, 3, 1]'),('String','["a".to_string(), "b".to_string()]'),('Own','[Own::new(1, "a"), Own::new(1, "a")]'),('Odd','[Odd(1), Odd(-1)]'))])
put('','grid','pub fn grid<T: Copy, const W: usize>(g: &[[T; W]; 2], r: usize, c: usize) -> Option<T> { if c < W { Some(g[r][c]) } else { None } }',[(k,'',f'grid(&{e}, 1, 1)',[]) for k,e in(('i32','[[1, 2], [3, 4]]'),('u8','[[1u8], [2]]'),('Pair','[[Pair(1, 1), Pair(2, 2)], [Pair(3, 3), Pair(4, 4)]]'))])
put('','lend',"pub fn lend<'a, T>(l: &'a [T], f: usize) -> impl Iterator<Item = &'a T> + 'a { l.iter().skip(f) }",[(k,'',f'lend(&{e}, 1).collect::<Vec<_>>()',[]) for k,e in(('i32','[1, 3, 2]'),('Own','[Own::new(1, "a"), Own::new(2, "b")]'))])
put('','hashed','pub fn hashed<K: std::hash::Hash + Eq + Clone>(l: &[K]) -> usize { let mut s = HashSet::new(); l.iter().filter(|k| s.insert((*k).clone())).count() }',[(k,'',f'hashed(&{e})',[]) for k,e in(('i32','[1, 3, 1]'),('String','["a".to_string(), "b".to_string()]'),('Own','[Own::new(1, "a"), Own::new(1, "a")]'),('Odd','[Odd(1), Odd(-1)]'))])

DECL='''
pub struct Upper(pub String);
impl fmt::Write for Upper { fn write_str(&mut self, s: &str) -> fmt::Result { self.0.push_str(&s.to_uppercase()); Ok(()) } }
pub struct Has<X> { pub x: X, pub n: i32 }
#[derive(Debug, Clone, PartialEq, PartialOrd)] pub struct Stack<T> { pub items: Vec<T>, pub top: usize }
#[derive(Debug, Clone)] pub struct Table<T> { pub map: BTreeMap<String, T>, pub last: Option<Box<T>> }
#[derive(Debug, Clone, PartialEq)] pub struct Only<T>(pub T);
pub mod far { #[derive(Debug, Clone, Copy)] pub struct Far<T> { pub at: T, pub on: bool } }
pub trait Fnk { fn stop(&self) -> bool; } pub struct Nix; impl Fnk for Nix { fn stop(&self) -> bool { false } }
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)] pub struct Add2(pub i32);
impl std::ops::Add for Add2 { type Output = Add2; fn add(self, o: Add2) -> Add2 { Add2(self.0 + o.0 + 100) } }
impl std::ops::Neg for Add2 { type Output = Add2; fn neg(self) -> Add2 { Add2(1000 - self.0) } }
#[derive(Debug, Clone, PartialEq)] pub enum Val { Nil, Yes(bool), Num(i64), Text(String), List(Vec<Val>) }
impl Val { pub fn size(&self) -> usize { match self { Val::List(l) => l.len(), Val::Text(s) => s.len(), _ => 1 } } }
macro_rules! nums { ($($t:ty)*) => { $(impl From<$t> for Val { fn from(n: $t) -> Val { Val::Num(n as i64) } })* } }
nums!(i32 u8 i64);
impl From<bool> for Val { fn from(b: bool) -> Val { Val::Yes(b) } }
impl From<&str> for Val { fn from(s: &str) -> Val { Val::Text(s.to_string()) } }
impl From<String> for Val { fn from(s: String) -> Val { Val::Text(s) } }
impl From<Own> for Val { fn from(o: Own) -> Val { Val::List(vec![o.n.into(), o.s.into()]) } }
impl<X: Into<Val>> From<Option<X>> for Val { fn from(x: Option<X>) -> Val { x.map_or(Val::Nil, Into::into) } }
impl<X: Into<Val>> From<Vec<X>> for Val { fn from(l: Vec<X>) -> Val { l.into_iter().collect() } }
impl<X: Into<Val>> FromIterator<X> for Val { fn from_iter<I: IntoIterator<Item = X>>(i: I) -> Val { Val::List(i.into_iter().map(Into::into).collect()) } }
pub trait Area { fn area(&self) -> i64; fn name(&self) -> String; fn twice(&self) -> i64 { self.area() * 2 } }
impl Area for Own { fn area(&self) -> i64 { self.n } fn name(&self) -> String { self.s.clone() } }
impl Area for Pair { fn area(&self) -> i64 { self.0 as i64 * self.1 as i64 } fn name(&self) -> String { "pair".to_string() } fn twice(&self) -> i64 { -1 } }
impl Area for i32 { fn area(&self) -> i64 { *self as i64 } fn name(&self) -> String { "int".to_string() } }
impl Area for String { fn area(&self) -> i64 { self.len() as i64 } fn name(&self) -> String { self.to_uppercase() } }
impl<A: Area + ?Sized> Area for &A { fn area(&self) -> i64 { (**self).area() } fn name(&self) -> String { format!("&{}", (**self).name()) } }
impl<A: Area + ?Sized> Area for Box<A> { fn area(&self) -> i64 { (**self).area() } fn name(&self) -> String { format!("box {}", (**self).name()) } }
impl<A: Area> Area for Vec<A> { fn area(&self) -> i64 { self.iter().map(|a| a.area()).sum() } fn name(&self) -> String { "many".to_string() } }
pub trait Loud { fn loud(&self) -> String; }
impl<T: fmt::Display> Loud for T { fn loud(&self) -> String { format!("{self}!") } }
'''
s='//! Written by `open.py`: functions with type parameters.\n#![allow(warnings)]\nuse crate::kinds::*; use std::fmt::Write as _; use std::borrow::Borrow as _;\n'.replace(' use std::fmt::Write as _; use std::borrow::Borrow as _;',' use std::io::{Read as _, BufRead as _};')
s+=DECL
for tag in('fw','iw','ir','br'): s+=decl(tag,'')
drop=set(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'open.txt')).read().split()) if os.path.exists(os.path.join(os.path.dirname(os.path.abspath(__file__)),'open.txt')) else set()
kept=[(o,nm,c,l) for i,(o,nm,c,l) in enumerate(items) if i%EVERY==AT or nm in('Only::join','from_all')]
traits={}; body=''; group={}
for o,nm,c,l in kept:
    if nm in drop: continue
    m=re.match(r"impl<'a, W: .*> (S\w+)<'a> for ",o)
    if m: traits.setdefault(m[1],[]).append(re.sub(r'\{.*','',c,count=1).strip()+';'); group.setdefault(o,[]).append(c)
    elif o.startswith('impl') and ' for ' in o: body+=f'{o} {{ {c} }}\n'
    elif o: body+=f'{o} {{ {c} }}\n'
    else: body+=c+'\n'
for t,l in traits.items(): s+=f"pub trait {t}<'a>: Sized {{ {' '.join(l)} }}\n"
for o,l in group.items(): s+=o+' {\n    '+'\n    '.join(l)+'\n}\n'
s+=body+'pub fn run(t: &mut Told) {\n'
tot=0
for o,nm,c,l in kept:
    if nm in drop: continue
    for k,pre,call,after in l:
        if f'{nm}[{k}]' in drop: continue
        tot+=1
        s+=f'    t.one("g0::{nm} [{k}]", || {{ {pre} let r = format!("{{:?}}", {call}); r{show(after)} }});\n'
s+='}\n'
open(f'{D}/src/g0.rs','w').write(s)
print(len(kept),'functions,',tot,'calls')
