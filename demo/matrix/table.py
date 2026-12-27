# ---- slices, for everything that is one ----
look='''
a.len() : usize
a.is_empty() : bool
a.first() : Option<&{T}>
a.last() : Option<&{T}>
a.get(1) : Option<&{T}>
a.get(9).is_none() : bool
a.get(1..3).map(|x| x.len()) : Option<usize>
&a[1] : &{T}
&a[1..3] : &[{T}]
&a[..2] : &[{T}]
&a[1..] : &[{T}]
&a[..=1] : &[{T}]
&a[..] : &[{T}]
a.split_first().map(|(x, r)| (x, r.len())) : Option<(&{T}, usize)>
a.split_last().map(|(x, r)| (r.len(), x)) : Option<(usize, &{T})>
a.split_at(1).1 : &[{T}]
a.iter().count() : usize
a.iter().position(|x| {p}) : Option<usize>
a.iter().rposition(|x| {p}) : Option<usize>
a.iter().any(|x| {p}) : bool
a.iter().all(|x| {p}) : bool
a.iter().find(|x| {let x = *x; {p}}) : Option<&{T}>
a.iter().filter(|x| {let x = *x; {p}}).count() : usize
a.iter().map(|x| {k}).collect::<Vec<_>>() : Vec<i64>
a.iter().map(|x| {k}).sum::<i64>() : i64
a.iter().map(|x| {k}).max() : Option<i64>
a.iter().map(|x| {k}).min() : Option<i64>
a.iter().map(|x| {k}).product::<i64>() : i64
a.iter().rev().map(|x| {k}).collect::<Vec<i64>>() : Vec<i64>
a.iter().enumerate().map(|(i, x)| i as i64 * ({k})).collect::<Vec<_>>() : Vec<i64>
a.iter().skip(1).step_by(2).map(|x| {k}).collect::<Vec<_>>() : Vec<i64>
a.iter().take(2).collect::<Vec<_>>() : Vec<&{T}>
a.iter().take_while(|x| {let x = *x; {p}}).count() : usize
a.iter().skip_while(|x| {let x = *x; {p}}).count() : usize
a.iter().map_while(|x| if {p} { Some({k}) } else { None }).collect::<Vec<_>>() : Vec<i64>
a.iter().filter_map(|x| if {p} { Some({k}) } else { None }).collect::<Vec<_>>() : Vec<i64>
a.iter().flat_map(|x| vec![{k}; 2]).collect::<Vec<_>>() : Vec<i64>
a.iter().zip(a.iter().skip(1)).map(|(x, y)| ({k}) - { let x = y; {k} }).collect::<Vec<_>>() : Vec<i64>
a.iter().chain(a.iter()).count() : usize
a.iter().fold(0i64, |n, x| n * 3 + {k}) : i64
a.iter().try_fold(0i64, |n, x| if {p} { Some(n + {k}) } else { None }) : Option<i64>
a.iter().scan(0i64, |n, x| { *n += {k}; Some(*n) }).collect::<Vec<_>>() : Vec<i64>
a.iter().partition::<Vec<&{T}>, _>(|x| {let x = *x; {p}}) : (Vec<&{T}>, Vec<&{T}>)
a.iter().min_by_key(|x| {let x = *x; {k}}) : Option<&{T}>
a.iter().max_by_key(|x| {let x = *x; {k}}) : Option<&{T}>
a.iter().last() : Option<&{T}>
a.iter().nth(2) : Option<&{T}>
a.iter().next() : Option<&{T}>
a.iter().next_back() : Option<&{T}>
a.iter().inspect(|_| ()).count() : usize
a.iter().peekable().peek().map(|x| {let x = *x; {k}}) : Option<i64>
a.iter().cycle().take(6).map(|x| {k}).collect::<Vec<_>>() : Vec<i64>
a.windows(2).map(|w| {let x = &w[1]; {k}}).collect::<Vec<_>>() : Vec<i64>
a.chunks(3).map(|c| c.len()).collect::<Vec<_>>() : Vec<usize>
a.chunks_exact(2).map(|c| {let x = &c[0]; {k}}).collect::<Vec<_>>() : Vec<i64>
a.rchunks(3).map(|c| c.len()).collect::<Vec<_>>() : Vec<usize>
a.split(|x| {p}).map(|c| c.len()).collect::<Vec<_>>() : Vec<usize>
a.binary_search_by(|x| ({k}).cmp(&2)).is_ok() : bool
a.binary_search_by_key(&2, |x| {k}).is_ok() : bool
a.partition_point(|x| {p}) : usize
a.is_sorted_by_key(|x| {k}) : bool
[clone] a.to_vec() : Vec<{T}>
[clone] a.first().cloned() : Option<{T}>
[clone] a.last().cloned().unwrap() : {T}
[clone] a[2].clone() : {T}
[clone] a.iter().cloned().collect::<Vec<_>>() : Vec<{T}>
[clone] a.iter().cloned().rev().collect::<VecDeque<_>>() : VecDeque<{T}>
[clone] a[1..].to_vec() : Vec<{T}>
[clone] a.iter().max_by_key(|x| {let x = *x; {k}}).cloned() : Option<{T}>
[clone] a.concat_all() : usize
[copy] a[0] : {T}
[copy] a.iter().copied().collect::<Vec<_>>() : Vec<{T}>
[copy] a.first().copied() : Option<{T}>
[copy] a.iter().copied().last().unwrap() : {T}
[eq] a.contains(&{2}) : bool
[eq] a.starts_with(&[{0}]) : bool
[eq] a.ends_with(&[{0}, {1}]) : bool
[eq] a.iter().position(|x| *x == {2}) : Option<usize>
[eq] a.iter().filter(|x| **x != {1}).count() : usize
[eq] a[1] == a[3] : bool
[eq] a[..2] == a[2..] : bool
[eq] a.iter().eq(a.iter()) : bool
[ord] a.iter().max() : Option<&{T}>
[ord] a.iter().min() : Option<&{T}>
[ord] a.iter().is_sorted() : bool
[ord] a[0] < a[1] : bool
[ord] a[0].cmp(&a[2]) : Ordering
[ord] a.iter().max_by(|x, y| x.cmp(y)) : Option<&{T}>
[ord] a.iter().cmp(a.iter().rev()) : Ordering
[ord] a.iter().map(|x| Reverse(x)).max().map(|x| x.0) : Option<&{T}>
[ord] a.iter().collect::<BTreeSet<_>>().len() : usize
[pord] a.iter().max_by(|x, y| x.partial_cmp(y).unwrap()) : Option<&{T}>
[pord] a[0].partial_cmp(&a[1]) : Option<Ordering>
[pord] a[0] >= a[2] : bool
[hash] a.iter().collect::<HashSet<_>>().len() : usize
[hash] a.iter().fold(HashMap::new(), |mut m: HashMap<&{T}, i32>, x| { *m.entry(x).or_insert(0) += 1; m }).len() : usize
[num] a.iter().sum::<{T}>() : {T}
[num] a.iter().copied().sum::<{T}>() : {T}
[num] a.iter().product::<{T}>() : {T}
[show] a.iter().map(|x| x.to_string()).collect::<Vec<_>>().join("-") : String
[show] a.iter().map(|x| format!("{x:>4}")).collect::<String>() : String
[text] a.join("/") : String
[text] a.concat() : String
format!("{:?}", a) : String
format!("{:?}", a.iter().map(|x| {k}).collect::<Vec<_>>()) : String
{ let mut n = 0; for x in a.iter() { n = n * 2 + {k}; } n } : i64
{ let mut n = 0; for (i, x) in a.iter().enumerate() { if i == 1 { continue; } if i == 3 { break; } n += {k}; } n } : i64
{ let mut i = 0; let mut n = 0; while i < a.len() { let x = &a[i]; n += {k}; i += 1; } n } : i64
match &a[..] { [x, .., _] => {k}, [] => -1, _ => -2 } : i64
if let [x, y, rest @ ..] = &a[..] { ({k}) + rest.len() as i64 } else { 0 } : i64
'''
look=look.replace('[clone] a.concat_all() : usize\n','')
add('vec',look,'r',3)
add('array','\n'.join(l for i,l in enumerate(look.strip().split('\n')) if i%2==0),'r',2)
def slices(lines,mut,k=2):
    for i,line in enumerate(l.strip() for l in lines.strip().split('\n')):
        tg=''
        if line.startswith('['): tg,line=line[1:].split(']',1)
        body,ret=(line.strip().rsplit(' : ',1)+[''])[:2] if ' : ' in line else (line.strip(),'')
        for e in pick(tg.split(),None,k):
            t=E[e]; q='&mut ' if mut else '&'
            case(f'slice_{e}_{nice(body)}',[('a',f'{q}[{t.ty}]')],fill(ret,e),fill(body,e),[('',f'{q}[{", ".join(t.l)}]' if not mut else f'{q}[{", ".join(t.l)}]')])
slices(look,False,2)
turnabout='''
a.reverse();
a.swap(0, 2);
a.rotate_left(1);
a.rotate_right(1);
a[1] = {0};
a[0..2].reverse();
a.first_mut().map(|x| *x = {2}).is_some() : bool
if let Some(x) = a.last_mut() { *x = {0}; }
if let Some(x) = a.get_mut(1) { *x = {0}; }
for x in a.iter_mut() { *x = {1}; }
for (i, x) in a.iter_mut().enumerate() { if i % 2 == 0 { *x = {2}; } }
a.iter_mut().rev().take(1).for_each(|x| *x = {0});
a.iter_mut().filter(|x| {let x = &**x; {p}}).count() : usize
a.sort_by(|x, y| ({k}).cmp(&{ let x = y; {k} }));
a.sort_by_key(|x| {k});
a.sort_by_key(|x| Reverse({k}));
a.sort_by_cached_key(|x| {k});
a.sort_unstable_by_key(|x| {k});
a.sort_unstable_by(|x, y| { let n = {k}; let x = y; n.cmp(&({k})) });
{ let (l, r) = a.split_at_mut(2); std::mem::swap(&mut l[0], &mut r[1]); }
std::mem::replace(&mut a[0], {1}) : {T}
a.chunks_mut(2).for_each(|c| c.reverse());
a.split_first_mut().map(|(x, r)| { *x = {2}; r.len() }) : Option<usize>
[ord] a.sort();
[ord] a.sort_unstable();
[ord] a.sort_by(|x, y| y.cmp(x));
[ord] { a.sort(); a.binary_search(&{2}) } : Result<usize, usize>
[pord] a.sort_by(|x, y| x.partial_cmp(y).unwrap());
[clone] a.fill({2});
[clone] a.clone_from_slice(&[{1}, {1}, {0}, {0}]);
[copy] a.copy_from_slice(&[{1}, {1}, {0}, {0}]);
[copy] a.copy_within(0..2, 2);
[default] std::mem::take(&mut a[0]) : {T}
[num] a[0] += {0};
[num] for x in a.iter_mut() { *x *= {2}; }
[num] a.iter_mut().for_each(|x| *x = *x + {1});
[eq] if a[0] != a[1] { a.swap(0, 1); }
[default] a.fill_with(Default::default);
'''
add('vec',turnabout,'m',3); slices(turnabout,True,2)
add('array','\n'.join(turnabout.strip().split('\n')[::3]),'m',2)
growing='''
a.push({2});
a.pop() : Option<{T}>
a.insert(1, {2});
a.remove(1) : {T}
a.swap_remove(0) : {T}
a.truncate(2);
a.clear();
a.retain(|x| {p});
a.retain_mut(|x| {let x = &*x; {p}});
a.drain(..).count() : usize
a.drain(1..3).collect::<Vec<_>>() : Vec<{T}>
a.drain(..2).rev().collect::<Vec<_>>() : Vec<{T}>
a.extend(vec![{1}, {2}]);
a.extend([{1}]);
a.extend(std::iter::once({0}));
a.append(&mut vec![{1}]);
a.split_off(2) : Vec<{T}>
a.dedup_by_key(|x| {k});
a.resize_with(6, || {1});
a.reserve(10);
a.shrink_to_fit();
a.splice(1..2, [{0}, {0}]).collect::<Vec<_>>() : Vec<{T}>
while let Some(x) = a.pop() { let x = &x; if {p} { break; } }
std::mem::take(a).len() : usize
std::mem::replace(a, vec![{0}]) : Vec<{T}>
*a = vec![{1}];
a.iter().position(|x| {p}).map(|i| a.remove(i)) : Option<{T}>
{ let mut b = vec![{0}]; std::mem::swap(a, &mut b); b } : Vec<{T}>
[clone] a.extend_from_slice(&[{0}, {1}]);
[clone] a.resize(6, {2});
[clone] a.extend(a.clone().into_iter().take(1));
[clone] a.extend_from_within(..2);
[clone] a.push(a[0].clone());
[eq] a.dedup();
[eq] a.retain(|x| *x != {1});
[ord] { a.sort(); a.dedup(); }
[copy] a.extend(&[{0}, {1}]);
if a.capacity() >= 4 { a.push({1}); }
'''
add('vec',growing.replace('take(a)','take(&mut *a)').replace('replace(a,','replace(&mut *a,').replace('swap(a,','swap(&mut *a,').replace('    ',''),'m',3)
taking='''
a.into_iter().map(|x| {let x = &x; {k}}).sum::<i64>() : i64
a.into_iter().rev().collect::<Vec<_>>() : Vec<{T}>
a.into_iter().next() : Option<{T}>
a.into_iter().last() : Option<{T}>
a.into_iter().nth(1) : Option<{T}>
a.into_iter().enumerate().collect::<Vec<_>>() : Vec<(usize, {T})>
a.into_iter().filter(|x| {p}).collect::<Vec<_>>() : Vec<{T}>
a.into_iter().skip(1).take(2).collect::<Vec<_>>() : Vec<{T}>
a.into_iter().partition::<Vec<_>, _>(|x| {p}) : (Vec<{T}>, Vec<{T}>)
a.into_iter().zip(1..).collect::<Vec<_>>() : Vec<({T}, i32)>
a.into_iter().map(|x| (1, x)).unzip::<i32, {T}, Vec<_>, Vec<_>>() : (Vec<i32>, Vec<{T}>)
a.into_iter().chain([{0}]).collect::<VecDeque<_>>() : VecDeque<{T}>
a.into_iter().find(|x| {p}) : Option<{T}>
a.into_iter().map(Some).collect::<Vec<Option<{T}>>>() : Vec<Option<{T}>>
a.into_iter().map(|x| Some(x)).collect::<Option<Vec<{T}>>>() : Option<Vec<{T}>>
a.into_iter().map(|x| if {let x = &x; {p}} { Ok(x) } else { Err("no") }).collect::<Result<Vec<{T}>, &str>>().map_err(|e| e.len()) : Result<Vec<{T}>, usize>
a.into_iter().max_by_key(|x| {k}) : Option<{T}>
a.into_iter().reduce(|x, y| if { let x = &x; {p} } { x } else { y }) : Option<{T}>
a.into_iter().map(Box::new).collect::<Vec<_>>() : Vec<Box<{T}>>
a.into_iter().map(|x| Rc::new(x)).collect::<Vec<Rc<{T}>>>() : Vec<Rc<{T}>>
a.into_boxed_slice() : Box<[{T}]>
Rc::<[{T}]>::from(a).len() : usize
VecDeque::from(a) : VecDeque<{T}>
{ let mut n = 0; for x in a { let x = &x; n += {k}; } n } : i64
{ let mut l = Vec::with_capacity(a.len()); for x in a { l.insert(0, x); } l } : Vec<{T}>
{ let mut it = a.into_iter(); let x = it.next(); let y = it.next_back(); (x, y, it.len()) } : (Option<{T}>, Option<{T}>, usize)
{ let mut it = a.into_iter().peekable(); let mut n = 0; while let Some(x) = it.next() { if it.peek().is_some() { n += 1; } } n } : i32
[ord] a.into_iter().max() : Option<{T}>
[ord] a.into_iter().min() : Option<{T}>
[ord] a.into_iter().collect::<BTreeSet<_>>() : BTreeSet<{T}>
[ord] a.into_iter().zip(0..).collect::<BTreeMap<_, _>>() : BTreeMap<{T}, i32>
[ord] a.into_iter().collect::<BinaryHeap<_>>().into_sorted_vec() : Vec<{T}>
[ord] { let mut h = BinaryHeap::new(); for x in a { h.push(Reverse(x)); } h.pop().map(|x| x.0) } : Option<{T}>
[hash] a.into_iter().collect::<HashSet<_>>().len() : usize
[hash] a.into_iter().zip(0..).collect::<HashMap<_, i32>>().len() : usize
[num] a.into_iter().sum::<{T}>() : {T}
[text] a.into_iter().collect::<String>() : String
[text] a.into_iter().map(|x| x.to_uppercase()).collect::<Vec<_>>().join(", ") : String
[eq] a == vec![{0}, {1}, {2}, {3}] : bool
[eq] a != [{0}, {1}, {2}, {3}] : bool
[ord] a < vec![{1}] : bool
a : Vec<{T}>
Some(a) : Option<Vec<{T}>>
(a, 1) : (Vec<{T}>, i32)
Holder { id: 1, x: a, name: String::new() } : Holder<Vec<{T}>>
'''
add('vec',taking,'o',3)
add('array','''
a.iter().map(|x| {k}).sum::<i64>() : i64
a.into_iter().rev().collect::<Vec<_>>() : Vec<{T}>
a.map(|x| {let x = &x; {k}}) : [i64; 4]
{ let [x, y, ..] = a; (y, x) } : ({T}, {T})
{ let mut n = 0; for x in a { let x = &x; n = n * 2 + {k}; } n } : i64
a.len() : usize
Vec::from(a) : Vec<{T}>
[clone] a.to_vec() : Vec<{T}>
[eq] a == [{0}, {1}, {2}, {3}] : bool
[ord] a < [{1}, {1}, {1}, {1}] : bool
a : [{T}; 4]
''','o',4)
# ---- VecDeque ----
add('deque','''
a.len() : usize
a.front() : Option<&{T}>
a.back() : Option<&{T}>
a.get(2) : Option<&{T}>
&a[1] : &{T}
a.iter().map(|x| {k}).collect::<Vec<_>>() : Vec<i64>
a.iter().rev().next() : Option<&{T}>
a.is_empty() : bool
a.range(1..3).count() : usize
[eq] a.contains(&{2}) : bool
[clone] a.clone() : VecDeque<{T}>
[clone] a.iter().cloned().collect::<Vec<_>>() : Vec<{T}>
{ let mut n = 0; for x in a { n = n * 2 + {k}; } n } : i64
''','r',4)
add('deque','''
a.push_back({2});
a.push_front({2});
a.pop_front() : Option<{T}>
a.pop_back() : Option<{T}>
a.insert(1, {0});
a.remove(1) : Option<{T}>
a.clear();
a.truncate(1);
a.retain(|x| {p});
a.rotate_left(1);
a.swap(0, 3);
a[0] = {2};
a.extend([{0}, {1}]);
a.drain(..2).collect::<Vec<_>>() : Vec<{T}>
a.append(&mut VecDeque::from([{0}]));
a.make_contiguous().reverse();
if let Some(x) = a.front_mut() { *x = {2}; }
if let Some(x) = a.back_mut() { *x = {2}; }
for x in a.iter_mut() { *x = {1}; }
while let Some(x) = a.pop_front() { let x = &x; if !({p}) { break; } }
std::mem::take(&mut *a) : VecDeque<{T}>
a.split_off(1) : VecDeque<{T}>
''','m',3)
add('deque','''
a.into_iter().collect::<Vec<_>>() : Vec<{T}>
Vec::from(a) : Vec<{T}>
a.into_iter().next_back() : Option<{T}>
{ let mut l = vec![]; for x in a { l.push(x); } l } : Vec<{T}>
''','o',4)
# ---- Option ----
optr='''
a.is_some() : bool
a.is_none() : bool
a.as_ref().map(|x| {k}) : Option<i64>
a.as_ref().map_or(-1, |x| {k}) : i64
a.as_ref().map_or_else(|| -1, |x| {k}) : i64
a.as_ref() : Option<&{T}>
a.iter().map(|x| {k}).sum::<i64>() : i64
a.as_ref().is_some_and(|x| {p}) : bool
a.as_ref().filter(|x| {let x = *x; {p}}).is_some() : bool
a.as_ref().ok_or("none").is_ok() : bool
a.as_ref().and_then(|x| if {p} { Some({k}) } else { None }) : Option<i64>
match a { Some(x) => {k}, None => -1 } : i64
if let Some(x) = a { {k} } else { -1 } : i64
a.as_ref().zip(Some(1)).is_some() : bool
a.as_ref().unwrap_or(&{1}).clone_len() : i64
matches!(a, Some(x) if {p}) : bool
{ let Some(x) = a else { return -1 }; {k} } : i64
format!("{a:?}") : String
[clone] a.clone() : Option<{T}>
[clone] a.clone().unwrap_or({1}) : {T}
[clone] a.as_ref().cloned().unwrap_or_else(|| {1}) : {T}
[clone default] a.clone().unwrap_or_default() : {T}
[copy] a.unwrap_or({1}) : {T}
[copy] a.map(|x| x) : Option<{T}>
[eq] *a == Some({0}) : bool
[eq] a.as_ref() == Some(&{1}) : bool
[ord] a.cmp(&Some({2})) : Ordering
[ord] *a > None : bool
'''.replace('a.as_ref().unwrap_or(&{1}).clone_len() : i64\n','')
add('opt',optr,'r',3); add('none',optr,'r',1)
optm='''
a.take() : Option<{T}>
a.replace({1}) : Option<{T}>
a.insert({2});
a.get_or_insert({1});
a.get_or_insert_with(|| {1});
*a = None;
*a = Some({1});
if let Some(x) = a { *x = {2}; }
if let Some(x) = a.as_mut() { *x = {2}; }
if let Some(x) = &mut *a { *x = {2}; }
a.as_mut().map(|x| std::mem::replace(x, {1})) : Option<{T}>
a.iter_mut().for_each(|x| *x = {1});
match a { Some(x) => *x = {1}, None => *a = Some({2}) }
a.take().map(|x| {let x = &x; {k}}).unwrap_or(0) : i64
a.take_if(|x| {let x = &*x; {p}}).is_some() : bool
std::mem::replace(&mut *a, None) : Option<{T}>
if a.is_none() { *a = Some({1}); }
'''
add('opt',optm,'m',3); add('none',optm,'m',1)
opto='''
a.unwrap_or({1}) : {T}
a.unwrap_or_else(|| {1}) : {T}
a.map(|x| (x, 1)) : Option<({T}, i32)>
a.map(|x| {let x = &x; {k}}) : Option<i64>
a.and_then(|x| if {let x = &x; {p}} { Some(x) } else { None }) : Option<{T}>
a.filter(|x| {p}) : Option<{T}>
a.or(Some({1})) : Option<{T}>
a.or_else(|| Some({1})) : Option<{T}>
a.and(Some(5)) : Option<i32>
a.xor(None) : Option<{T}>
a.ok_or("none".to_string()) : Result<{T}, String>
a.ok_or_else(|| 5) : Result<{T}, i32>
a.zip(Some({1})) : Option<({T}, {T})>
a.into_iter().collect::<Vec<_>>() : Vec<{T}>
a.is_some_and(|x| {let x = &x; {p}}) : bool
a.is_none_or(|x| {let x = &x; {p}}) : bool
a.map_or(-1, |x| {let x = &x; {k}}) : i64
Some(a?) : Option<{T}>
match a { Some(x) if {let x = &x; {p}} => Some(x), _ => None } : Option<{T}>
{ if let Some(x) = a { return Some(Box::new(x)); } None } : Option<Box<{T}>>
Some(a).flatten() : Option<{T}>
a.inspect(|x| { let _ = {k}; }) : Option<{T}>
[default] a.unwrap_or_default() : {T}
[eq] a == None : bool
a : Option<{T}>
'''
add('opt',opto,'o',3); add('none',opto,'o',1)
add('opt','a.unwrap() : {T}\na.expect("one") : {T}','o',6)
# ---- Result ----
resr='''
a.is_ok() : bool
a.is_err() : bool
a.as_ref().map(|x| {k}).unwrap_or(-1) : i64
a.as_ref().ok().map(|x| {k}) : Option<i64>
a.as_ref().err().map(|e| e.len()) : Option<usize>
a.iter().count() : usize
a.as_ref().is_ok_and(|x| {p}) : bool
match a { Ok(x) => {k}, Err(e) => e.len() as i64 } : i64
if let Err(e) = a { e.len() } else { 0 } : usize
format!("{a:?}") : String
[clone] a.clone() : Result<{T}, String>
[eq] *a == Ok({0}) : bool
'''
reso='''
a.ok() : Option<{T}>
a.err() : Option<String>
a.map(|x| (x, 1)) : Result<({T}, i32), String>
a.map_err(|e| e.len()) : Result<{T}, usize>
a.and_then(|x| if {let x = &x; {p}} { Ok(x) } else { Err("small".to_string()) }) : Result<{T}, String>
a.or_else(|e| if e.len() > 9 { Err(e) } else { Ok({1}) }) : Result<{T}, String>
a.unwrap_or({1}) : {T}
a.unwrap_or_else(|_| {1}) : {T}
a.map_or(0, |x| {let x = &x; {k}}) : i64
a.map_or_else(|e| e.len() as i64, |x| {let x = &x; {k}}) : i64
a.into_iter().collect::<Vec<_>>() : Vec<{T}>
Ok(a?) : Result<{T}, String>
Ok(a?) : Result<{T}, Box<dyn std::error::Error>>
{ let x = a?; Ok((x, 1)) } : Result<({T}, i32), String>
{ let x = a.map_err(|e| e + "!")?; Ok(x) } : Result<{T}, String>
Some(a.ok()?) : Option<{T}>
a.or(Ok({1})) : Result<{T}, String>
a.inspect_err(|e| { let _ = e.len(); }) : Result<{T}, String>
[default] a.unwrap_or_default() : {T}
a : Result<{T}, String>
'''
for c in('ok','err'): add(c,resr,'r',2); add(c,reso,'o',2)
add('ok','a.unwrap() : {T}\na.expect("one") : {T}','o',4); add('err','a.unwrap_err() : String\na.expect_err("one") : String','o',2)
add('ok','if let Ok(x) = a { *x = {1}; }\n*a = Err("x".into());\na.as_mut().map(|x| *x = {2}).is_ok() : bool\nif let Err(e) = a { e.push(\'!\'); }','m',4)
# ---- maps ----
mapr='''
a.len() : usize
a.is_empty() : bool
a.get(K1) : Option<&{T}>
a.get(K9).is_none() : bool
a.contains_key(K1) : bool
&a[K1] : &{T}
a.get(K1).map(|x| {k}).unwrap_or(0) : i64
a.values().map(|x| {k}).sum::<i64>() : i64
a.keys().count() : usize
a.iter().map(|(_, x)| {k}).max() : Option<i64>
a.iter().filter(|(_, x)| {let x = *x; {p}}).count() : usize
a.values().any(|x| {p}) : bool
a.get_key_value(K1).is_some() : bool
a.iter().max_by_key(|(_, x)| {let x = *x; {k}}).is_some() : bool
{ let mut l: Vec<_> = a.keys().cloned().collect(); l.sort(); l.len() } : usize
{ let mut l: Vec<_> = a.iter().collect(); l.sort_by(|x, y| x.0.cmp(y.0)); l.len() } : usize
{ let mut n = 0; for (_, x) in a { n += {k}; } n } : i64
{ let mut n = 0; for x in a.values() { n += {k}; } n } : i64
if let Some(x) = a.get(K1) { {k} } else { 0 } : i64
[clone] a.clone() : MAP
[clone] a.get(K1).cloned() : Option<{T}>
[clone] a.values().cloned().collect::<Vec<_>>().len() : usize
[eq] a.get(K1) == Some(&{1}) : bool
[eq clone] *a == a.clone() : bool
[eq] a.values().filter(|x| **x == {1}).count() : usize
'''
mapm='''
a.insert(NK, {2}) : Option<{T}>
a.insert(OK, {2}) : Option<{T}>
a.remove(K1) : Option<{T}>
a.remove(K9).is_none() : bool
a.clear();
a.retain(|_, x| {let x = &*x; {p}});
a.entry(NK).or_insert({1});
a.entry(OK).or_insert({2});
a.entry(NK).or_insert_with(|| {1});
*a.entry(OK).or_insert({1}) = {0};
a.entry(OK).and_modify(|x| *x = {0}).or_insert({1});
if let Some(x) = a.get_mut(K1) { *x = {0}; }
for x in a.values_mut() { *x = {1}; }
for (_, x) in a.iter_mut() { *x = {1}; }
a.extend([(NK, {1})]);
a.remove_entry(K1).is_some() : bool
std::mem::take(&mut *a).len() : usize
match a.entry(NK) { ENT::Entry::Occupied(e) => { e.remove(); } ENT::Entry::Vacant(e) => { e.insert({1}); } }
if !a.contains_key(K9) { a.insert(NK, {0}); }
[default] a.entry(NK).or_default();
[num] *a.entry(OK).or_insert({1}) += {2};
[num default] *a.entry(NK).or_default() += {2};
'''
mapo='''
a.into_iter().map(|(_, x)| {let x = &x; {k}}).sum::<i64>() : i64
a.into_values().map(|x| {let x = &x; {k}}).sum::<i64>() : i64
a.into_keys().count() : usize
{ let mut n = 0; for (_, x) in a { let x = &x; n += {k}; } n } : i64
a.into_iter().filter(|(_, x)| {p}).collect::<MAP>() : MAP
a : MAP
'''
def maps(kind,s,keys,ent,mode,k):
    for l in s.strip().split('\n'):
        for a,b in zip(('K1','K9','NK','OK'),keys): l=re.sub(r'\b'+a+r'\b',lambda m:b,l)
        ty=re.sub(r'<.*','',container(kind,'i32')[0]); l=l.replace('MAP',('HashMap<String, {T}>' if kind=='hmap' else 'BTreeMap<i32, {T}>')).replace('ENT',ent)
        add(kind,l,mode,k)
hk=('"b"','"z"','"new".to_string()','"b".to_string()'); bk=('&1','&9','7','1')
for kind,ks,en in(('hmap',hk,'hash_map'),('bmap',bk,'btree_map')): maps(kind,mapr,ks,en,'r',3); maps(kind,mapm,ks,en,'m',3); maps(kind,mapo,ks,en,'o',2)
add('bmap','''
a.first_key_value().map(|(k, x)| *k as i64 * ({k})) : Option<i64>
a.last_key_value().map(|(k, _)| *k) : Option<i32>
a.range(2..).map(|(_, x)| {k}).collect::<Vec<_>>() : Vec<i64>
a.range(..=3).next_back().map(|(k, _)| *k) : Option<i32>
a.iter().map(|(k, x)| *k as i64 + {k}).collect::<Vec<_>>() : Vec<i64>
a.iter().rev().next().map(|(k, _)| *k) : Option<i32>
a.keys().copied().collect::<Vec<_>>() : Vec<i32>
a.values().collect::<Vec<_>>() : Vec<&{T}>
''','r',3)
add('bmap','a.pop_first() : Option<(i32, {T})>\na.pop_last() : Option<(i32, {T})>\na.split_off(&3) : BTreeMap<i32, {T}>\na.first_entry().map(|e| *e.key()) : Option<i32>\na.append(&mut BTreeMap::from([(9, {0})]));','m',3)
add('bmap','a.into_iter().collect::<Vec<_>>() : Vec<(i32, {T})>\na.into_values().collect::<Vec<_>>() : Vec<{T}>\na.into_iter().next() : Option<(i32, {T})>','o',4)
for kind,tag in(('kmap','hash'),('kbmap','ord')):
    m='HashMap' if kind=='kmap' else 'BTreeMap'
    add(kind,'a.get(&{2}) : Option<&i32>\na.contains_key(&{1}) : bool\na[&{0}] : i32\na.iter().map(|(x, n)| ({k}) * *n as i64).sum::<i64>() : i64\na.keys().filter(|x| {let x = *x; {p}}).count() : usize\na.values().sum::<i32>() : i32\n[eq] a.keys().any(|x| *x == {2}) : bool\na.len() : usize','r','all' if 0 else 9,tag+' eq')
    add(kind,'a.insert({2}, 9) : Option<i32>\na.remove(&{2}) : Option<i32>\n*a.entry({2}).or_insert(0) += 5;\n*a.entry({0}).or_default() += 5;\na.retain(|x, n| {p} && *n >= 0);\nif let Some(n) = a.get_mut(&{0}) { *n *= 2; }','m',9,tag+' eq')
    add(kind,'a.into_iter().map(|(x, n)| {let x = &x; {k}} + n as i64).sum::<i64>() : i64\na.into_keys().count() : usize','o',6,tag+' eq')
add('kbmap','a.keys().next() : Option<&{T}>\na.iter().map(|(x, _)| {k}).collect::<Vec<_>>() : Vec<i64>\na.last_key_value().map(|x| *x.1) : Option<i32>\na.range({1}..).count() : usize','r',9,'ord')
for kind,tag in(('hset','hash'),('bset','ord')):
    ty='HashSet<{T}>' if kind=='hset' else 'BTreeSet<{T}>'; o=container
    other=('HashSet' if kind=='hset' else 'BTreeSet')+'::from([{0}, {2}])'
    add(kind,f'''a.contains(&{{2}}) : bool
a.len() : usize
a.iter().map(|x| {{k}}).sum::<i64>() : i64
a.iter().any(|x| {{p}}) : bool
a.get(&{{0}}) : Option<&{{T}}>
a.is_subset(&{other}) : bool
a.is_disjoint(&{other}) : bool
a.intersection(&{other}).count() : usize
a.union(&{other}).count() : usize
a.difference(&{other}).count() : usize
[clone] a.intersection(&{other}).cloned().collect::<{ty}>() : {ty}
[clone] a & &{other} : {ty}
[clone] a.clone() : {ty}
{{ let mut n = 0; for x in a {{ n += {{k}}; }} n }} : i64''','r',5,tag+' eq')
    add(kind,f'a.insert({{2}}) : bool\na.insert({{0}}) : bool\na.remove(&{{2}}) : bool\na.take(&{{2}}) : Option<{{T}}>\na.retain(|x| {{p}});\na.extend([{{0}}, {{2}}]);\na.replace({{2}}) : Option<{{T}}>\na.clear();\nif a.insert({{1}}) {{ a.clear(); }}','m',5,tag+' eq')
    add(kind,'a.into_iter().map(|x| {let x = &x; {k}}).sum::<i64>() : i64\na.into_iter().filter(|x| {p}).count() : usize\n[eq] a == '+other+' : bool','o',5,tag+' eq')
add('bset','a.first() : Option<&{T}>\na.last() : Option<&{T}>\na.iter().collect::<Vec<_>>() : Vec<&{T}>\na.range({1}..).next() : Option<&{T}>\na.iter().next_back() : Option<&{T}>','r',9,'ord')
add('bset','a.pop_first() : Option<{T}>\na.pop_last() : Option<{T}>','m',9,'ord'); add('bset','a.into_iter().collect::<Vec<_>>() : Vec<{T}>','o',9,'ord')
# ---- pointers and cells ----
for kind,new in(('box','Box'),('rc','Rc'),('arc','Arc')):
    add(kind,'{ let x = &**a; {k} } : i64\n&**a : &{T}\na.as_ref() : &{T}\n[eq] **a == {0} : bool\n[clone] (**a).clone() : {T}\n[clone] a.clone() : '+new+'<{T}>\n[show] format!("{a}") : String\nformat!("{a:?}") : String\n[ord] a.cmp(&'+new+'::new({1})) : Ordering\n[copy] **a : {T}','r',4)
    add(kind,'a : '+new+'<{T}>\n{ let x = &*a; {k} } : i64\nvec![a] : Vec<'+new+'<{T}>>\nSome(a) : Option<'+new+'<{T}>>','o',4)
add('box','*a : {T}\n{ let x = *a; Some(x) } : Option<{T}>','o',6); add('box','**a = {1};\nstd::mem::replace(&mut **a, {1}) : {T}\n*a = Box::new({2});','m',4)
add('rc','Rc::strong_count(a) : usize\nRc::ptr_eq(a, &a.clone()) : bool\nRc::downgrade(a).upgrade().is_some() : bool','r',3); add('rc','Rc::try_unwrap(a).is_ok() : bool\nRc::into_inner(a) : Option<{T}>','o',3)
add('rc','*Rc::get_mut(a).unwrap() = {1};\n[clone] *Rc::make_mut(a) = {1};','m',4); add('arc','Arc::strong_count(a) : usize\nArc::ptr_eq(a, &Arc::clone(a)) : bool','r',3); add('arc','[clone] *Arc::make_mut(a) = {1};\n*Arc::get_mut(a).unwrap() = {2};','m',3); add('arc','Arc::try_unwrap(a).ok() : Option<{T}>','o',4)
for kind,g,m in(('cell','a.borrow()','a.borrow_mut()'),('rcell','a.borrow()','a.borrow_mut()'),('mutex','a.lock().unwrap()','a.lock().unwrap()')):
    add(kind,f'{{ let x = &*{g}; {{k}} }} : i64\n*{m} = {{1}};\nstd::mem::replace(&mut *{m}, {{1}}) : {{T}}\n[clone] {g}.clone() : {{T}}\n[eq] *{g} == {{0}} : bool\n[default] std::mem::take(&mut *{m}) : {{T}}\n{{ {{ let mut g = {m}; *g = {{2}}; }} let g = {g}; let x = &*g; {{k}} }} : i64\n[num] *{m} += {{2}};','r',4)
add('cell','a.replace({1}) : {T}\na.try_borrow().is_ok() : bool\n[default] a.take() : {T}\na.swap(&RefCell::new({2}));','r',3); add('cell','a.into_inner() : {T}','o',4); add('cell','*a.get_mut() = {1};','m',3); add('mutex','a.into_inner().unwrap() : {T}','o',4); add('mutex','a.try_lock().is_ok() : bool','r',2)
add('optbox','a.as_ref().map(|x| {let x = &**x; {k}}) : Option<i64>\na.as_deref().map(|x| {k}) : Option<i64>\na.as_deref() : Option<&{T}>\nif let Some(x) = a { let x = &**x; {k} } else { 0 } : i64\nmatch a { Some(b) => { let x = b.as_ref(); {k} } None => 0 } : i64','r',4)
add('optbox','a.take().map(|x| *x) : Option<{T}>\nif let Some(x) = a.as_mut() { **x = {1}; }\nif let Some(x) = a { **x = {1}; }\nif let Some(x) = a.as_deref_mut() { *x = {1}; }\n*a = Some(Box::new({1}));\n*a = None;','m',4); add('optbox','a.map(|x| *x) : Option<{T}>\n*a.unwrap() : {T}','o',4)
add('vecopt','a.iter().flatten().count() : usize\na.iter().flatten().map(|x| {k}).sum::<i64>() : i64\na.iter().filter(|x| x.is_none()).count() : usize\na[0].is_some() : bool\na[2].as_ref() : Option<&{T}>\nmatch &a[1] { Some(x) => {k}, None => -1 } : i64\n[clone] a.iter().cloned().collect::<Option<Vec<{T}>>>().is_none() : bool\n[clone] a[0].clone() : Option<{T}>','r',4)
add('vecopt','a[0].take() : Option<{T}>\na[1] = Some({2});\na[0] = None;\nif let Some(x) = &mut a[0] { *x = {1}; }\nif let Some(Some(x)) = a.get_mut(2) { *x = {0}; }\nfor x in a.iter_mut().flatten() { *x = {1}; }\na[2].as_mut().map(|x| *x = {0}).is_some() : bool\na.iter_mut().find(|x| x.is_none()).map(|x| *x = Some({1})).is_some() : bool','m',4)
add('vecopt','a.into_iter().flatten().collect::<Vec<_>>() : Vec<{T}>\na.into_iter().collect::<Option<Vec<_>>>() : Option<Vec<{T}>>\na.into_iter().filter_map(|x| x).last() : Option<{T}>','o',4)
add('vecvec','a.iter().map(|r| r.len()).collect::<Vec<_>>() : Vec<usize>\na.iter().flatten().map(|x| {k}).sum::<i64>() : i64\n&a[0][1] : &{T}\na[2].first() : Option<&{T}>\na.iter().flat_map(|r| r.iter()).count() : usize\na.iter().any(|r| r.is_empty()) : bool\n[clone] a.concat() : Vec<{T}>\n[clone] a[0].clone() : Vec<{T}>\n[eq] a[0].contains(&{1}) : bool\n{ let mut n = 0; for r in a { for x in r { n = n * 2 + {k}; } } n } : i64','r',4)
add('vecvec','a[0].push({2});\na[0][1] = {0};\na[1].extend([{0}, {1}]);\nfor r in a.iter_mut() { r.push({1}); }\nfor r in a.iter_mut() { for x in r.iter_mut() { *x = {1}; } }\na[0].swap(0, 1);\na.swap(0, 2);\na[0].pop() : Option<{T}>\na.push(vec![{0}]);\na.last_mut().unwrap().push({1});\na.remove(0) : Vec<{T}>\na.iter_mut().for_each(|r| r.clear());\nstd::mem::take(&mut a[0]) : Vec<{T}>\n{ let r = &mut a[0]; r.reverse(); r.push({0}); r.len() } : usize','m',3)
add('vecvec','a.into_iter().flatten().collect::<Vec<_>>() : Vec<{T}>\na.into_iter().map(|r| r.len()).sum::<usize>() : usize\na.into_iter().next().unwrap() : Vec<{T}>','o',4)
# ---- a value alone ----
add('one','{k} : i64\n{p_} : bool\n[clone] a.clone() : {T}\n[eq] *a == {0} : bool\n[eq] a.eq(&{1}) : bool\n[eq] *a != {2} : bool\n[ord] a.cmp(&{2}) : Ordering\n[pord] *a < {2} : bool\n[pord] a.partial_cmp(&{1}) : Option<Ordering>\n[show] a.to_string() : String\n[show] format!("{a:>6}|{a:<6}|{a:^6}|") : String\nformat!("{a:?} {a:#?}") : String\n[copy] *a : {T}\n[copy] (*a, *a) : ({T}, {T})\n[clone] vec![a.clone(), a.clone()] : Vec<{T}>\n[clone] vec![a.clone(); 3] : Vec<{T}>\nSome(a) : Option<&{T}>\n(1, a).1 : &{T}'.replace('{k} : i64','{ let x = a; {k} } : i64').replace('{p_}','{ let x = a; {p} }'),'r',21)
add('one','*a = {1};\nstd::mem::replace(a, {1}) : {T}\nstd::mem::swap(a, &mut {2});\n[default] std::mem::take(a) : {T}\n[num] *a += {2};\n[num] *a = *a * {2} - {1};\n[clone] a.clone_from(&{2});'.replace('replace(a,','replace(&mut *a,').replace('swap(a,','swap(&mut *a,').replace('take(a)','take(&mut *a)'),'m',21)
add('one','a : {T}\nSome(a) : Option<{T}>\n(a, 1) : ({T}, i32)\nvec![a] : Vec<{T}>\nBox::new(a) : Box<{T}>\n[a, {1}] : [{T}; 2]\nOk(a) : Result<{T}, String>\nHolder { id: 1, x: a, name: String::new() } : Holder<{T}>\n{ let f = move || a; f() } : {T}\n{ let b = a; b } : {T}\n[ord] a.max({1}) : {T}\n[ord] std::cmp::min(a, {2}) : {T}\n[ord] a.clamp({1}, {0}).eq(&{1}) : bool\nif 1 > 2 { a } else { {1} } : {T}\nmatch 3 { 1 => {1}, _ => a } : {T}\nstd::iter::once(a).collect::<Vec<_>>() : Vec<{T}>\n[clone] std::iter::repeat(a).take(2).collect::<Vec<_>>() : Vec<{T}>\n{ let mut l = Vec::new(); l.push(a); l } : Vec<{T}>\n{ let mut m = HashMap::new(); m.insert(1, a); m.remove(&1) } : Option<{T}>\n[default] { let _ = a; Default::default() } : {T}\n[default] { let _ = a; <{T}>::default() } : {T}'.replace('[ord] a.clamp({1}, {0}).eq(&{1}) : bool\n',''),'o',21)
exec(open(os.path.join(D,'text.py')).read())
