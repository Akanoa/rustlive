# Every way to get a `&mut` to something, for values of seven kinds, and what one can do with it. What is
# written there has to be there afterwards: in a list of the one who called, and in one made right here.
import os, re
D = os.path.dirname(os.path.abspath(__file__))
# The type, two values of it, and what to do with a `r: &mut T` that is the first one.
KINDS = {
    'n': ('i32', '5', '1', {
        'up': '*r += 1;',
        'set': '*r = 6;',
        'ren': 'let o = std::mem::replace(r, 6); assert_eq!(o, 5);',
        'swp': 'let mut o = 6; std::mem::swap(r, &mut o); assert_eq!(o, 5);',
    }),
    's': ('String', '"5".to_string()', '"1".to_string()', {
        'up': "r.push('x');",
        'set': '*r = "5x".to_string();',
        'ins': "r.insert(1, 'x');",
        'clr': 'r.clear(); r.push_str("5x");',
        'pop': "r.push('x'); r.push('y'); r.pop();",
        'ret': 'r.push_str("yx"); r.retain(|c| c != \'y\');',
        'tak': 'let o = std::mem::take(r); *r = o + "x";',
        'rep': 'let o = std::mem::replace(r, "5x".to_string()); assert_eq!(o, "5");',
        'swp': 'let mut o = "5x".to_string(); std::mem::swap(r, &mut o); assert_eq!(o, "5");',
        'add': '*r += "x";',
        'ext': "r.extend(['x']);",
        'two': 'let o = r.clone(); *r = "5x".to_string(); assert_eq!(o, "5");',
    }),
    'd': ('Dot', 'Dot { x: 5, y: 1 }', 'Dot { x: 1, y: 1 }', {
        'up': 'r.x += 1;',
        'set': '*r = Dot { x: 6, y: 1 };',
        'rep': 'let o = std::mem::replace(r, Dot { x: 6, y: 1 }); assert_eq!(o.x, 5);',
        'swp': 'let mut o = Dot { x: 6, y: 1 }; std::mem::swap(r, &mut o); assert_eq!(o.x, 5);',
        'tak': 'let o = std::mem::take(r); assert_eq!(r.x, 0); *r = o; r.x = 6;',
        'two': 'let o = *r; r.x = 6; assert_eq!(o.x, 5);',
    }),
    'a': ('[i32; 2]', '[5, 1]', '[1, 1]', {
        'up': 'r[0] += 1;',
        'set': '*r = [6, 1];',
        'swp': 'let mut o = [6, 1]; std::mem::swap(r, &mut o); assert_eq!(o[0], 5);',
        'rot': '*r = [1, 6]; r.reverse();',
        'fil': 'r.fill(6); r[1] = 1;',
        'two': 'let o = *r; r[0] = 6; assert_eq!(o[0], 5);',
        'itm': 'for x in r.iter_mut().take(1) { *x += 1; }',
    }),
    'o': ('Option<i32>', 'Some(5)', 'None', {
        'up': 'if let Some(n) = r { *n += 1; }',
        'set': '*r = Some(6);',
        'tak': 'let o = r.take(); *r = o.map(|n| n + 1);',
        'rep': 'let o = r.replace(6); assert_eq!(o, Some(5));',
        'ins': '*r.insert(5) += 1;',
        'asm': '*r.as_mut().unwrap() += 1;',
        'two': 'let o = *r; *r = Some(6); assert_eq!(o, Some(5));',
        'swp': 'let mut o = Some(6); std::mem::swap(r, &mut o); assert_eq!(o, Some(5));',
    }),
    't': ('(i32, bool)', '(5, true)', '(1, false)', {
        'up': 'r.0 += 1;',
        'set': '*r = (6, true);',
        'pat': 'let (a, _) = r; *a += 1;',
        'two': 'let o = *r; r.0 = 6; assert_eq!(o.0, 5);',
        'rep': 'let o = std::mem::replace(r, (6, true)); assert_eq!(o.0, 5);',
    }),
    'b': ('bool', 'false', 'true', {
        'up': '*r = !*r;',
        'set': '*r = true;',
        'rep': 'let o = std::mem::replace(r, true); assert!(!o);',
        'or': '*r |= true;',
    }),
}
# What has a `T`, how to make one out of `A` and `B`, and how to get at the `A` in `c`, which is a `&mut` to it.
WAYS = {
    'idx': ('Vec<T>', 'vec![A, B]', '&mut c[0]'),
    'first': ('Vec<T>', 'vec![A, B]', 'c.first_mut().unwrap()'),
    'last': ('Vec<T>', 'vec![B, A]', 'c.last_mut().unwrap()'),
    'get': ('Vec<T>', 'vec![A, B]', 'c.get_mut(0).unwrap()'),
    'iter': ('Vec<T>', 'vec![A, B]', 'c.iter_mut().next().unwrap()'),
    'ifirst': ('Vec<T>', 'vec![A, B]', '{ let mut f = None; for x in c.iter_mut() { if f.is_none() { f = Some(x); } } f.unwrap() }'),
    'for': ('Vec<T>', 'vec![A, B]', '{ let mut f = None; for (i, x) in c.iter_mut().enumerate() { if i == 0 { f = Some(x); } } f.unwrap() }'),
    'nth': ('Vec<T>', 'vec![B, A]', 'c.iter_mut().nth(1).unwrap()'),
    'ilast': ('Vec<T>', 'vec![B, A]', 'c.iter_mut().last().unwrap()'),
    'back': ('Vec<T>', 'vec![B, A]', 'c.iter_mut().next_back().unwrap()'),
    'rev': ('Vec<T>', 'vec![B, A]', 'c.iter_mut().rev().next().unwrap()'),
    'skip': ('Vec<T>', 'vec![B, A]', 'c.iter_mut().skip(1).next().unwrap()'),
    'step': ('Vec<T>', 'vec![A, B]', 'c.iter_mut().step_by(2).next().unwrap()'),
    'find': ('Vec<T>', 'vec![A, B]', 'c.iter_mut().find(|x| **x == (A)).unwrap()'),
    'filter': ('Vec<T>', 'vec![B, A]', 'c.iter_mut().filter(|x| **x == (A)).next().unwrap()'),
    'map': ('Vec<T>', 'vec![A, B]', 'c.iter_mut().map(|x| x).next().unwrap()'),
    'fmap': ('Vec<T>', 'vec![A, B]', 'c.iter_mut().filter_map(|x| if *x == (A) { Some(x) } else { None }).next().unwrap()'),
    'collect': ('Vec<T>', 'vec![A, B]', '{ let mut v: Vec<&mut T> = c.iter_mut().collect(); v.remove(0) }'),
    'pairs': ('Vec<T>', 'vec![A, B]', '{ let mut v: Vec<(usize, &mut T)> = c.iter_mut().enumerate().collect(); v.remove(0).1 }'),
    'chain': ('Vec<T>', 'vec![A, B]', '{ let (a, b) = c.split_at_mut(1); b[..0].iter_mut().chain(a).next().unwrap() }'),
    'zip': ('Vec<T>', 'vec![A, B]', 'c.iter_mut().zip(0..9).next().unwrap().0'),
    'peek': ('Vec<T>', 'vec![A, B]', 'c.iter_mut().peekable().next().unwrap()'),
    'maxk': ('Vec<T>', 'vec![A, B]', '{ let mut n = 0; c.iter_mut().max_by_key(|_| { n -= 1; n }).unwrap() }'),
    'fold': ('Vec<T>', 'vec![A, B]', 'c.iter_mut().fold(None, |a, x| if a.is_none() { Some(x) } else { a }).unwrap()'),
    'reduce': ('Vec<T>', 'vec![A, B]', 'c.iter_mut().reduce(|a, _| a).unwrap()'),
    'split': ('Vec<T>', 'vec![A, B]', '&mut c.split_at_mut(1).0[0]'),
    'sfirst': ('Vec<T>', 'vec![A, B]', 'c.split_first_mut().unwrap().0'),
    'slast': ('Vec<T>', 'vec![B, A]', 'c.split_last_mut().unwrap().0'),
    'chunk': ('Vec<T>', 'vec![A, B]', '&mut c.chunks_mut(1).next().unwrap()[0]'),
    'chunkx': ('Vec<T>', 'vec![A, B]', '&mut c.chunks_exact_mut(2).next().unwrap()[0]'),
    'range': ('Vec<T>', 'vec![B, A]', '&mut c[1..][0]'),
    'slice': ('Vec<T>', 'vec![A, B]', '&mut c.as_mut_slice()[0]'),
    'pat': ('Vec<T>', 'vec![A, B]', 'match &mut c[..] { [a, ..] => a, _ => unreachable!() }'),
    'patr': ('Vec<T>', 'vec![B, A]', 'match &mut c[..] { [.., a] => a, _ => unreachable!() }'),
    'into': ('Vec<T>', 'vec![A, B]', '(&mut *c).into_iter().next().unwrap()'),
    'arr': ('[T; 2]', '[A, B]', '&mut c[0]'),
    'arri': ('[T; 2]', '[A, B]', 'c.iter_mut().next().unwrap()'),
    'arrp': ('[T; 2]', '[A, B]', '{ let [a, _] = c; a }'),
    'arre': ('[T; 2]', '[A, B]', 'c.each_mut().into_iter().next().unwrap()'),
    'arrf': ('[[T; 2]; 2]', '[[B, A], [B, B]]', '&mut c[0][1]'),
    'arrr': ('[[T; 2]; 2]', '[[B, A], [B, B]]', 'c.iter_mut().flatten().nth(1).unwrap()'),
    'vv': ('Vec<Vec<T>>', 'vec![vec![B], vec![B, A]]', 'c.iter_mut().flat_map(|v| v.iter_mut()).nth(2).unwrap()'),
    'vvi': ('Vec<Vec<T>>', 'vec![vec![B], vec![B, A]]', 'c[1].last_mut().unwrap()'),
    'dq': ('VecDeque<T>', 'VecDeque::from([A, B])', 'c.front_mut().unwrap()'),
    'dqb': ('VecDeque<T>', 'VecDeque::from([B, A])', 'c.back_mut().unwrap()'),
    'dqi': ('VecDeque<T>', 'VecDeque::from([A, B])', '&mut c[0]'),
    'dqm': ('VecDeque<T>', 'VecDeque::from([A, B])', 'c.iter_mut().next().unwrap()'),
    'dqg': ('VecDeque<T>', 'VecDeque::from([A, B])', 'c.get_mut(0).unwrap()'),
    'hm': ('HashMap<u8, T>', 'HashMap::from([(1, A), (2, B)])', 'c.get_mut(&1).unwrap()'),
    'hmv': ('HashMap<u8, T>', 'HashMap::from([(1, A)])', 'c.values_mut().next().unwrap()'),
    'hmi': ('HashMap<u8, T>', 'HashMap::from([(1, A)])', 'c.iter_mut().next().unwrap().1'),
    'hme': ('HashMap<u8, T>', 'HashMap::from([(1, A)])', 'c.entry(1).or_insert(B)'),
    'hmn': ('HashMap<u8, T>', 'HashMap::new()', 'c.entry(1).or_insert_with(|| A)'),
    'hmf': ('HashMap<u8, T>', 'HashMap::from([(1, A)])', '{ let mut f = None; for (_, v) in c.iter_mut() { f = Some(v); } f.unwrap() }'),
    'hmm': ('HashMap<u8, T>', 'HashMap::from([(1, A)])', 'match c.entry(1) { hash_map::Entry::Occupied(e) => e.into_mut(), hash_map::Entry::Vacant(e) => e.insert(B) }'),
    'bm': ('BTreeMap<u8, T>', 'BTreeMap::from([(1, A), (2, B)])', 'c.get_mut(&1).unwrap()'),
    'bmv': ('BTreeMap<u8, T>', 'BTreeMap::from([(1, A), (2, B)])', 'c.values_mut().next().unwrap()'),
    'bmr': ('BTreeMap<u8, T>', 'BTreeMap::from([(1, B), (2, A)])', 'c.range_mut(2..).next().unwrap().1'),
    'bmd': ('BTreeMap<u8, Vec<T>>', 'BTreeMap::from([(1, vec![A])])', '&mut c.entry(1).or_default()[0]'),
    'opt': ('Option<T>', 'Some(A)', 'c.as_mut().unwrap()'),
    'optp': ('Option<T>', 'Some(A)', 'match c { Some(x) => x, None => unreachable!() }'),
    'optr': ('Option<T>', 'Some(A)', 'match *c { Some(ref mut x) => x, None => unreachable!() }'),
    'optg': ('Option<T>', 'None', 'c.get_or_insert(A)'),
    'optw': ('Option<T>', 'None', 'c.get_or_insert_with(|| A)'),
    'opti': ('Option<T>', 'None', 'c.insert(A)'),
    'optb': ('Option<Box<T>>', 'Some(Box::new(A))', 'c.as_deref_mut().unwrap()'),
    'optit': ('Option<T>', 'Some(A)', 'c.iter_mut().next().unwrap()'),
    'res': ('Result<T, u8>', 'Ok(A)', 'c.as_mut().unwrap()'),
    'optm': ('Option<T>', 'Some(A)', 'c.as_mut().map(|x| x).filter(|_| true).ok_or(0).unwrap()'),
    'box': ('Box<T>', 'Box::new(A)', '&mut **c'),
    'boxa': ('Box<T>', 'Box::new(A)', 'c.as_mut()'),
    'rc': ('Rc<T>', 'Rc::new(A)', 'Rc::get_mut(c).unwrap()'),
    'rcm': ('Rc<T>', 'Rc::new(A)', 'Rc::make_mut(c)'),
    'cell': ('RefCell<T>', 'RefCell::new(A)', 'c.get_mut()'),
    'tup': ('(T, T)', '(A, B)', '&mut c.0'),
    'tupp': ('(T, T)', '(B, A)', '{ let (_, b) = c; b }'),
    'st': ('Two<T>', 'Two { a: A, b: B }', '&mut c.a'),
    'stp': ('Two<T>', 'Two { a: A, b: B }', '{ let Two { a, .. } = c; a }'),
    'stm': ('Two<T>', 'Two { a: B, b: A }', 'c.second()'),
    'std': ('Vec<Two<T>>', 'vec![Two { a: B, b: A }]', 'c[0].second()'),
    'stf': ('Vec<Two<T>>', 'vec![Two { a: B, b: A }]', 'c.iter_mut().map(|t| &mut t.b).next().unwrap()'),
    'sti': ('Vec<Two<T>>', 'vec![Two { a: B, b: A }]', 'c.iter_mut().map(Two::second).next().unwrap()'),
    'en': ('One<T>', 'One::It(A)', 'match c { One::It(x) => x, One::No => unreachable!() }'),
    'mutx': ('Mutex<T>', 'Mutex::new(A)', 'c.get_mut().unwrap()'),
}
TYPES = '''#![allow(warnings)]
use crate::kinds::Told;
use std::{cell::RefCell, collections::*, rc::Rc, sync::Mutex};
#[derive(Clone, Copy, Debug, PartialEq, Default)] pub struct Dot { pub x: i32, pub y: i32 }
#[derive(Debug, PartialEq)] pub struct Two<T> { pub a: T, pub b: T }
impl<T> Two<T> { pub fn second(&mut self) -> &mut T { &mut self.b } }
#[derive(Debug, PartialEq)] pub enum One<T> { It(T), No }
'''
n = 0; mods = []
for i, (k, (ty, a, b, ops)) in enumerate(KINDS.items()):
    fill = lambda s: re.sub(r'\bT\b', ty, re.sub(r'\bA\b', lambda m: a, re.sub(r'\bB\b', lambda m: b, s)))
    fns = ''; run = ''
    for w, (of, make, get) in WAYS.items():
        of, make, get = fill(of), fill(make), fill(get)
        # A `HashMap` has another order each time.
        show = 'let mut l: Vec<_> = c.iter().collect(); l.sort_by_key(|x| *x.0); format!("{l:?}")' if of.startswith('HashMap') else 'format!("{c:?}")'
        for o, do in ops.items():
            n += 2
            fns += f'pub fn {w}_{o}(c: &mut {of}) {{ let r = {get}; {do} }}\npub fn {w}_{o}_own() -> {of} {{ let mut all: {of} = {make}; let c = &mut all; let r = {get}; {do} all }}\n'
            run += f'    t.one("c{i}::{w}_{o}", || {{ let mut c: {of} = {make}; {w}_{o}(&mut c); {show} }});\n    t.one("c{i}::{w}_{o}_own", || {{ let c = {w}_{o}_own(); {show} }});\n'
    open(f'{D}/src/c{i}.rs', 'w').write(TYPES + fns + 'pub fn run(t: &mut Told) {\n' + run + '}\n'); mods.append(f'c{i}')
open(D + '/src/lib.rs', 'w').write('pub mod kinds;\n' + ''.join(f'pub mod {m};\n' for m in mods) + 'pub fn all(t: &mut kinds::Told) { ' + ' '.join(f'{m}::run(t);' for m in mods) + ' }\n')
print(n, 'functions in', len(mods), 'files')
