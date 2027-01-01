# ---- one thing in another ----
def nest(kind,ty,mk): NEST[kind]=(ty,mk)
NEST={}
for k,p,m in (('arcvec','Arc','Arc::new'),('rcvec','Rc','Rc::new'),('boxvec','Box','Box::new')): nest(k,p+'<Vec<{T}>>',m+'(vec![{0}, {1}, {2}])')
nest('cellvec','RefCell<Vec<{T}>>','RefCell::new(vec![{0}, {1}, {2}])'); nest('mutexvec','Mutex<Vec<{T}>>','Mutex::new(vec![{0}, {1}, {2}])'); nest('rcellvec','Rc<RefCell<Vec<{T}>>>','Rc::new(RefCell::new(vec![{0}, {1}, {2}]))')
nest('arcmutexvec','Arc<Mutex<Vec<{T}>>>','Arc::new(Mutex::new(vec![{0}, {1}]))'); nest('optvec','Option<Vec<{T}>>','Some(vec![{0}, {1}, {2}])'); nest('okvec','Result<Vec<{T}>, String>','Ok(vec![{0}, {1}, {2}])')
nest('mapvec','BTreeMap<String, Vec<{T}>>','BTreeMap::from([("a".to_string(), vec![{0}, {1}]), ("b".to_string(), vec![])])'); nest('mapopt','BTreeMap<i32, Option<{T}>>','BTreeMap::from([(1, Some({0})), (2, None)])')
nest('vectup','Vec<(String, {T})>','vec![("x".to_string(), {0}), ("y".to_string(), {1}), ("x".to_string(), {2})]'); nest('vecarc','Vec<Arc<{T}>>','vec![Arc::new({0}), Arc::new({1})]'); nest('vecbox','Vec<Box<{T}>>','vec![Box::new({0}), Box::new({1})]')
nest('holdvec','Holder<Vec<{T}>>','Holder { id: 1, x: vec![{0}, {1}, {2}], name: "n".to_string() }'); nest('vechold','Vec<Holder<{T}>>','vec![Holder { id: 1, x: {0}, name: "n".to_string() }, Holder { id: 2, x: {1}, name: "m".to_string() }]')
nest('arcmap','Arc<BTreeMap<i32, {T}>>','Arc::new(BTreeMap::from([(1, {0}), (2, {1})]))'); nest('tupvec','(Vec<{T}>, usize)','(vec![{0}, {1}, {2}], 3)'); nest('optopt','Option<Option<{T}>>','Some(Some({0}))'); nest('optref','Option<Holder<Option<{T}>>>','Some(Holder { id: 1, x: Some({0}), name: "n".to_string() })')
nest('boxhold','Box<Holder<{T}>>','Box::new(Holder { id: 1, x: {0}, name: "n".to_string() })'); nest('rchold','Rc<Holder<Vec<{T}>>>','Rc::new(Holder { id: 1, x: vec![{0}, {1}], name: "n".to_string() })'); nest('cellmap','RefCell<HashMap<String, {T}>>','RefCell::new(HashMap::from([("a".to_string(), {0})]))'); nest('cellopt','RefCell<Option<{T}>>','RefCell::new(Some({0}))')
nest('rwvec','std::sync::RwLock<Vec<{T}>>','std::sync::RwLock::new(vec![{0}, {1}])'); nest('cowvec',"Cow<'static, [{T}]>",'Cow::Owned(vec![{0}, {1}])')
was=globals().get('was',container)
def container(kind,e):
    if kind in NEST: ty,mk=NEST[kind]; return fill(ty,e),fill(mk,e)
    return was(kind,e)
seq='''
a.len() : usize
a.iter().map(|x| {k}).sum::<i64>() : i64
&a[1] : &{T}
a.first() : Option<&{T}>
a.last().is_some() : bool
a.iter().rev().map(|x| {k}).collect::<Vec<_>>() : Vec<i64>
a[..2].iter().map(|x| {k}).collect::<Vec<_>>() : Vec<i64>
{ let mut n = 0; for x in a.iter() { n = n * 2 + {k}; } n } : i64
[clone] a.to_vec() : Vec<{T}>
[clone] a.iter().cloned().collect::<VecDeque<_>>() : VecDeque<{T}>
[eq] a.contains(&{2}) : bool
[ord] a.iter().max() : Option<&{T}>
'''
for k in('arcvec','rcvec','boxvec'): add(k,seq,'r',2)
own='''
[clone] { let mut b = (**a).clone(); b.reverse(); (b, a.len()) } : (Vec<{T}>, usize)
[clone] { let mut b = (**a).clone(); b.push({1}); b.swap(0, 2); (b, a.len()) } : (Vec<{T}>, usize)
[clone] { let mut b = a.as_ref().clone(); b.clear(); (b, a.len()) } : (Vec<{T}>, usize)
[clone] { let mut b = a.to_vec(); b.truncate(1); (b, a.len()) } : (Vec<{T}>, usize)
{ let b = &**a; b.len() } : usize
format!("{a:?}") : String
'''
for k in('arcvec','rcvec','boxvec'): add(k,own,'r',3)
add('arcvec','[clone] Arc::make_mut(a).push({1});\nArc::get_mut(a).map(|v| v.pop()).flatten() : Option<{T}>\n*a = Arc::new(vec![{1}]);','m',3); add('rcvec','[clone] Rc::make_mut(a).reverse();\n[clone] { let b = a.clone(); Rc::make_mut(a).push({0}); b.len() } : usize','m',3)
add('boxvec','a.push({1});\na.reverse();\na.pop() : Option<{T}>\na[0] = {2};\na.iter_mut().for_each(|x| *x = {1});\n**a = vec![{2}];\nstd::mem::take(&mut **a) : Vec<{T}>','m',3); add('boxvec','*a : Vec<{T}>\na.into_iter().collect::<Vec<_>>() : Vec<{T}>','o',3)
add('arcvec','Arc::try_unwrap(a).unwrap() : Vec<{T}>\n[clone] Arc::try_unwrap(a).unwrap_or_else(|a| (*a).clone()) : Vec<{T}>\n[clone] Arc::unwrap_or_clone(a) : Vec<{T}>','o',3)
for k,g,m in(('cellvec','a.borrow()','a.borrow_mut()'),('mutexvec','a.lock().unwrap()','a.lock().unwrap()'),('rcellvec','a.borrow()','a.borrow_mut()'),('arcmutexvec','a.lock().unwrap()','a.lock().unwrap()'),('rwvec','a.read().unwrap()','a.write().unwrap()')):
    add(k,f'''
{g}.len() : usize
{g}.iter().map(|x| {{k}}).sum::<i64>() : i64
[clone] {g}[1].clone() : {{T}}
[clone] {g}.clone() : Vec<{{T}}>
[clone] {g}.iter().cloned().collect::<Vec<_>>() : Vec<{{T}}>
[clone] {g}.first().cloned() : Option<{{T}}>
{m}.push({{1}});
{m}.pop() : Option<{{T}}>
{m}[0] = {{1}};
{m}.clear();
{m}.retain(|x| {{p}});
{m}.extend([{{0}}, {{1}}]);
{m}.insert(0, {{2}});
{m}.drain(..).count() : usize
{m}.sort_by_key(|x| {{k}});
if let Some(x) = {m}.first_mut() {{ *x = {{1}}; }}
for x in {m}.iter_mut() {{ *x = {{2}}; }}
{{ let g = {g}; let mut n = 0; for x in g.iter() {{ n += {{k}}; }} n }} : i64
{{ let mut g = {m}; g.push({{1}}); g.reverse(); g.len() }} : usize
{{ {{ let mut g = {m}; g.push({{1}}); }} let n = {g}.len(); n }} : usize
std::mem::take(&mut *{m}) : Vec<{{T}}>
std::mem::replace(&mut *{m}, vec![{{1}}]).len() : usize
*{m} = vec![{{2}}];
[ord] {m}.sort();
'''.replace('{{','{').replace('}}','}'),'r',2)
add('rcellvec','{ let b = Rc::clone(a); b.borrow_mut().push({1}); let n = a.borrow().len(); n } : usize\nRc::strong_count(a) : usize','r',3); add('arcmutexvec','{ let b = Arc::clone(a); let h = move || b.lock().unwrap().push({1}); h(); let n = a.lock().unwrap().len(); n } : usize','r',3)
add('optvec','a.as_ref().map(|v| v.len()) : Option<usize>\na.as_ref().map_or(0, Vec::len) : usize\na.as_deref().map(|v| v.len()) : Option<usize>\na.iter().flatten().map(|x| {k}).sum::<i64>() : i64\na.as_ref().and_then(|v| v.first()) : Option<&{T}>\nif let Some(v) = a { v.iter().map(|x| {k}).sum() } else { 0 } : i64\nmatch a { Some(v) if v.is_empty() => 0, Some(v) => v.len(), None => 9 } : usize\n[clone] a.clone().unwrap_or_default() : Vec<{T}>','r',3)
add('optvec','if let Some(v) = a { v.push({1}); }\na.as_mut().unwrap().push({2});\na.get_or_insert_with(Vec::new).push({1});\nif let Some(v) = a.as_mut() { v.retain(|x| {p}); }\nif let Some(x) = a.as_mut().and_then(|v| v.last_mut()) { *x = {1}; }\na.take().map(|v| v.len()) : Option<usize>\na.as_mut().map(|v| std::mem::take(v)) : Option<Vec<{T}>>\na.as_mut().map(|v| v.remove(0)) : Option<{T}>\nmatch a { Some(v) => v.clear(), None => {} }','m',3)
add('optvec','a.unwrap_or_default() : Vec<{T}>\na.into_iter().flatten().collect::<Vec<_>>() : Vec<{T}>\na.map(|v| v.into_iter().rev().collect::<Vec<_>>()) : Option<Vec<{T}>>\na.and_then(|v| v.into_iter().next()) : Option<{T}>\na.unwrap().pop() : Option<{T}>'.replace('a.unwrap().pop()','{ let mut v = a.unwrap(); v.pop() }'),'o',3)
add('okvec','a.as_ref().map(|v| v.len()).unwrap_or(0) : usize\na.iter().flatten().count() : usize\nmatch a { Ok(v) => v.len(), Err(e) => e.len() } : usize','r',3); add('okvec','if let Ok(v) = a { v.push({1}); }\na.as_mut().map(|v| v.pop()).is_ok() : bool','m',3); add('okvec','a.map(|mut v| { v.push({1}); v }) : Result<Vec<{T}>, String>\n{ let mut v = a?; v.reverse(); Ok(v) } : Result<Vec<{T}>, String>\na.unwrap().into_iter().last() : Option<{T}>','o',3)
add('mapvec','a["a"].len() : usize\na.get("a").map(|v| v.len()) : Option<usize>\na.get("a").and_then(|v| v.first()) : Option<&{T}>\na.values().flatten().count() : usize\na.values().map(|v| v.len()).max() : Option<usize>\na.iter().map(|(k, v)| format!("{k}{}", v.len())).collect::<Vec<_>>().join(",") : String\na.values().flat_map(|v| v.iter()).map(|x| {k}).sum::<i64>() : i64\n{ let mut n = 0; for (k, v) in a { for x in v { n += k.len() as i64 * {k}; } } n } : i64\na.iter().find(|(_, v)| v.is_empty()).map(|(k, _)| k.clone()) : Option<String>','r',3)
add('mapvec','a.entry("a".to_string()).or_default().push({1});\na.entry("c".to_string()).or_insert_with(Vec::new).push({1});\na.entry("b".into()).or_insert(vec![]).extend([{0}, {1}]);\na.get_mut("a").unwrap().push({2});\nif let Some(v) = a.get_mut("a") { v.clear(); }\nfor v in a.values_mut() { v.push({0}); }\nfor (_, v) in a.iter_mut() { v.reverse(); }\na.retain(|_, v| !v.is_empty());\na.remove("a").map(|v| v.len()) : Option<usize>\na.insert("a".to_string(), vec![{2}]) : Option<Vec<{T}>>\na.get_mut("a").and_then(|v| v.pop()) : Option<{T}>','m',3)
add('mapvec','a.into_values().flatten().collect::<Vec<_>>() : Vec<{T}>\na.into_iter().map(|(k, v)| (v.len(), k)).collect::<Vec<_>>() : Vec<(usize, String)>','o',3)
add('mapopt','a.values().flatten().count() : usize\na.get(&1).map(|x| x.is_some()) : Option<bool>\na.get(&2).unwrap().is_none() : bool\na.iter().filter(|(_, x)| x.is_none()).map(|(k, _)| *k).collect::<Vec<_>>() : Vec<i32>\nif let Some(Some(x)) = a.get(&1) { {k} } else { 0 } : i64\n[clone] a.get(&1).cloned().flatten() : Option<{T}>','r',3); add('mapopt','a.get_mut(&1).unwrap().take() : Option<{T}>\na.insert(2, Some({1})).is_some() : bool\nif let Some(x) = a.get_mut(&2) { *x = Some({2}); }\na.retain(|_, x| x.is_some());','m',3)
add('vectup','a.iter().map(|(_, x)| {k}).sum::<i64>() : i64\na.iter().map(|(s, _)| s.as_str()).collect::<Vec<_>>() : Vec<&str>\na.iter().find(|(s, _)| s == "y").map(|(_, x)| {k}) : Option<i64>\na.iter().find(|p| p.0 == "y").map(|p| &p.1) : Option<&{T}>\na.iter().filter(|(s, _)| s == "x").count() : usize\na[1].0.len() : usize\n&a[1].1 : &{T}\na.iter().position(|p| p.0.starts_with(\'y\')) : Option<usize>\na.iter().map(|p| p.0.clone()).collect::<BTreeSet<_>>().len() : usize\na.iter().max_by_key(|(_, x)| {let x = x; {k}}).map(|(s, _)| s.clone()) : Option<String>\n{ let mut m: BTreeMap<&str, Vec<&{T}>> = BTreeMap::new(); for (s, x) in a { m.entry(s).or_default().push(x); } m.len() } : usize\n{ let mut n = 0; for (i, (s, x)) in a.iter().enumerate() { n += i as i64 + s.len() as i64 + {k}; } n } : i64\n[clone] a.iter().cloned().unzip::<String, {T}, Vec<_>, Vec<_>>() : (Vec<String>, Vec<{T}>)','r',2)
add('vectup','a.sort_by(|x, y| y.0.cmp(&x.0));\na.push(("z".to_string(), {1}));\na[0].1 = {2};\na[0].0.push(\'!\');\nfor (s, x) in a.iter_mut() { s.push(\'-\'); *x = {1}; }\nif let Some((s, x)) = a.last_mut() { s.clear(); *x = {0}; }\na.retain(|(s, _)| s != "x");\na.iter_mut().find(|p| p.0 == "y").map(|p| p.1 = {0}).is_some() : bool\na.dedup_by(|x, y| x.0 == y.0);\na.swap_remove(0).0 : String\na.pop().map(|(s, _)| s) : Option<String>','m',3)
add('vectup','a.into_iter().map(|(s, x)| (x, s)).collect::<Vec<_>>() : Vec<({T}, String)>\na.into_iter().collect::<BTreeMap<_, _>>() : BTreeMap<String, {T}>\na.into_iter().unzip::<_, _, Vec<_>, Vec<_>>() : (Vec<String>, Vec<{T}>)\na.into_iter().filter(|p| p.0 == "x").map(|p| p.1).collect::<Vec<_>>() : Vec<{T}>','o',3)
for k in('vecarc','vecbox'): add(k,'a.iter().map(|x| {let x = &**x; {k}}).sum::<i64>() : i64\na[0].as_ref() : &{T}\na.iter().any(|x| {let x = &**x; {p}}) : bool\n&*a[1] : &{T}\na.first().map(|x| {let x = &**x; {k}}) : Option<i64>\n[clone] a.iter().map(|x| (**x).clone()).collect::<Vec<_>>() : Vec<{T}>\n[clone] (*a[0]).clone() : {T}\n[eq] *a[0] == {0} : bool\n{ let mut n = 0; for x in a { let x = &**x; n += {k}; } n } : i64','r',3)
add('vecarc','a.push(Arc::new({1}));\na[0] = Arc::new({2});\na.push(Arc::clone(&a[0]));\na.retain(|x| {let x = &**x; {p}});\na.pop().map(|x| Arc::strong_count(&x)) : Option<usize>','m',3); add('vecbox','*a[0] = {1};\na.push(Box::new({1}));\na.pop().map(|x| *x) : Option<{T}>\nfor x in a.iter_mut() { **x = {1}; }\na.swap(0, 1);\na.reverse();','m',3); add('vecbox','a.into_iter().map(|x| *x).collect::<Vec<_>>() : Vec<{T}>','o',4)
add('holdvec','a.x.len() : usize\na.x.iter().map(|x| {k}).sum::<i64>() + a.id as i64 : i64\na.x.first() : Option<&{T}>\n&a.x[1..] : &[{T}]\n{ let Holder { x: l, id, .. } = a; l.len() + *id as usize } : usize\n[clone] a.x.clone() : Vec<{T}>','r',3)
add('holdvec','a.x.push({1});\na.x[0] = {2};\nstd::mem::take(&mut a.x) : Vec<{T}>\na.x = vec![];\n{ let l = &mut a.x; l.push({1}); a.id += 1; }\na.x.pop().map(|x| { a.id += 9; x }) : Option<{T}>\nfor x in &mut a.x { *x = {0}; }\nfor x in a.x.iter_mut() { *x = {0}; a.id += 1; }\na.x.sort_by_key(|x| {k});\na.x.drain(..1).for_each(|_| a.id += 1);\n{ let Holder { x, name, .. } = a; x.clear(); name.push(\'!\'); }\nif a.x.len() > 2 { a.x.truncate(1); a.name.clear(); }','m',3); add('holdvec','a.x : Vec<{T}>\n(a.name, a.x.len()) : (String, usize)\na.x.into_iter().last() : Option<{T}>\n{ let Holder { x, .. } = a; x } : Vec<{T}>\nHolder { id: 5, ..a } : Holder<Vec<{T}>>','o',3)
add('vechold','a.iter().map(|h| h.id).sum::<u32>() : u32\na.iter().map(|h| {let x = &h.x; {k}}).sum::<i64>() : i64\na.iter().find(|h| h.name == "m").map(|h| &h.x) : Option<&{T}>\na[1].name.as_str() : &str\n&a[0].x : &{T}\na.iter().map(|h| h.name.clone()).collect::<Vec<_>>().join("+") : String\na.iter().max_by_key(|h| h.id).map(|h| h.name.as_str()) : Option<&str>\na.iter().position(|h| h.id == 2) : Option<usize>\na.iter().map(|h| (h.name.as_str(), &h.x)).collect::<BTreeMap<_, _>>().len() : usize','r',3)
add('vechold','a[0].x = {2};\na[0].id += 1;\nfor h in a.iter_mut() { h.id *= 2; }\nfor h in a.iter_mut() { h.x = {1}; h.name.push(\'!\'); }\nif let Some(h) = a.iter_mut().find(|h| h.id == 2) { h.x = {2}; }\na.last_mut().unwrap().name.clear();\na.sort_by(|x, y| y.id.cmp(&x.id));\na.retain(|h| h.id > 1);\na.push(Holder { id: 3, x: {2}, name: String::new() });\na.remove(0).x : {T}\n{ let h = &mut a[1]; h.id = 7; h.x = {0}; h.id }  : u32\na.iter_mut().for_each(|h| h.id += 1);\nstd::mem::replace(&mut a[0].x, {1}) : {T}','m',3); add('vechold','a.into_iter().map(|h| h.x).collect::<Vec<_>>() : Vec<{T}>\na.into_iter().map(|h| (h.id, h.name)).collect::<BTreeMap<_, _>>() : BTreeMap<u32, String>\na.into_iter().filter(|h| h.id == 2).next().map(|h| h.name) : Option<String>','o',3)
add('arcmap','a.get(&1) : Option<&{T}>\na.len() : usize\na.values().map(|x| {k}).sum::<i64>() : i64\na.contains_key(&3) : bool\n&a[&2] : &{T}\n[clone] { let mut b = (**a).clone(); b.insert(9, {2}); (b.len(), a.len()) } : (usize, usize)\n[clone] { let mut b = BTreeMap::clone(a); b.clear(); a.len() } : usize','r',3); add('arcmap','[clone] Arc::make_mut(a).insert(5, {1}).is_none() : bool','m',4)
add('tupvec','a.0.len() + a.1 : usize\na.0.iter().map(|x| {k}).sum::<i64>() : i64\n{ let (l, n) = a; l.len() + n } : usize\na.0.first() : Option<&{T}>','r',3); add('tupvec','a.0.push({1});\na.1 += 1;\n{ let (l, n) = a; l.clear(); *n = 0; }\na.0[0] = {2};\nstd::mem::take(&mut a.0) : Vec<{T}>','m',3); add('tupvec','a.0 : Vec<{T}>\n{ let (l, _) = a; l } : Vec<{T}>','o',4)
add('optopt','a.is_some() : bool\nmatches!(a, Some(Some(_))) : bool\na.as_ref().and_then(|x| x.as_ref()).is_some() : bool\nmatch a { Some(Some(x)) => {k}, Some(None) => -1, None => -2 } : i64','r',3); add('optopt','a.flatten() : Option<{T}>\na.unwrap().unwrap() : {T}\na.map(|x| x.is_some()) : Option<bool>','o',3); add('optopt','*a = Some(None);\nif let Some(x) = a { x.take(); }\nif let Some(Some(x)) = a { *x = {1}; }\na.as_mut().unwrap().replace({1}) : Option<{T}>','m',3)
add('optref','a.as_ref().and_then(|h| h.x.as_ref()).map(|x| {k}) : Option<i64>\na.as_ref().map(|h| h.name.len()) : Option<usize>\nif let Some(Holder { x: Some(x), id, .. }) = a { {k} + *id as i64 } else { 0 } : i64\na.as_ref().map(|h| h.id).unwrap_or(0) : u32','r',3); add('optref','if let Some(h) = a { h.x = None; }\nif let Some(h) = a.as_mut() { h.x.take(); h.id += 1; }\nif let Some(Holder { x: Some(x), .. }) = a { *x = {1}; }\na.as_mut().and_then(|h| h.x.take()) : Option<{T}>\na.as_mut().map(|h| h.name.push(\'!\')).is_some() : bool\na.take().map(|h| h.name) : Option<String>','m',3)
add('boxhold','a.id : u32\na.name.len() : usize\n&a.x : &{T}\n{ let h = &**a; h.id } : u32\nformat!("{a:?}") : String','r',3); add('boxhold','a.id += 1;\na.x = {1};\na.name.push(\'!\');\n{ let h = &mut **a; h.x = {2}; h.id = 0; }\nstd::mem::replace(&mut a.x, {1}) : {T}\n*a = Box::new(Holder { id: 9, x: {1}, name: String::new() });','m',3); add('boxhold','a.x : {T}\n{ let h = *a; (h.x, h.name) } : ({T}, String)\n(*a).name : String','o',3)
add('rchold','a.x.len() : usize\na.x.iter().map(|x| {k}).sum::<i64>() : i64\na.name.as_str() : &str\n{ let b = Rc::clone(a); b.id + a.id } : u32\na.x.first() : Option<&{T}>\nRc::ptr_eq(a, &Rc::clone(a)) : bool','r',3)
add('cellmap','a.borrow().len() : usize\na.borrow().contains_key("a") : bool\na.borrow().get("a").map(|x| {k}) : Option<i64>\n[clone] a.borrow().get("a").cloned() : Option<{T}>\n[clone] a.borrow()["a"].clone() : {T}\na.borrow_mut().insert("b".to_string(), {1}) : Option<{T}>\na.borrow_mut().remove("a") : Option<{T}>\na.borrow_mut().entry("c".into()).or_insert({1});\n{ let mut m = a.borrow_mut(); if !m.contains_key("z") { m.insert("z".into(), {2}); } m.len() } : usize\nif let Some(x) = a.borrow_mut().get_mut("a") { *x = {1}; }\na.borrow_mut().clear();\na.borrow_mut().values_mut().for_each(|x| *x = {1});','r',3)
add('cellopt','a.borrow().is_some() : bool\na.borrow().as_ref().map(|x| {k}) : Option<i64>\n[clone] a.borrow().clone() : Option<{T}>\na.borrow_mut().take() : Option<{T}>\n*a.borrow_mut() = Some({1});\na.replace(None) : Option<{T}>\na.borrow_mut().replace({1}) : Option<{T}>\nif let Some(x) = a.borrow_mut().as_mut() { *x = {1}; }\nif let Some(x) = &mut *a.borrow_mut() { *x = {1}; }\nif let Some(x) = a.borrow().as_ref() { {k} } else { 0 } : i64\nmatch &*a.borrow() { Some(x) => {k}, None => 0 } : i64\na.borrow_mut().get_or_insert({1});\na.take() : Option<{T}>','r',3)
