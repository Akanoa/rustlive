# Writes src/c*.rs: what every kind of number gives at its edges, for each operator and method. What is too much
# has to panic, with the words of this version of Rust. See std.sh.
import os,re
D=os.path.dirname(os.path.abspath(__file__))
KINDS='i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize'.split()
TWO='wrapping_add wrapping_sub wrapping_mul wrapping_div wrapping_rem checked_add checked_sub checked_mul checked_div checked_rem saturating_add saturating_sub saturating_mul saturating_div overflowing_add overflowing_sub overflowing_mul rem_euclid div_euclid checked_rem_euclid checked_div_euclid abs_diff min max cmp partial_cmp'.split()
ONE='count_ones count_zeros leading_zeros trailing_zeros leading_ones trailing_ones swap_bytes reverse_bits to_be to_le wrapping_neg checked_neg overflowing_neg to_string isqrt'.split()
BY='wrapping_shl wrapping_shr checked_shl checked_shr rotate_left rotate_right overflowing_shl checked_pow wrapping_pow saturating_pow overflowing_pow pow'.split()
SIGNED='abs wrapping_abs checked_abs unsigned_abs signum is_negative is_positive overflowing_abs saturating_neg saturating_abs'.split()
UNSIGNED='is_power_of_two next_power_of_two checked_next_power_of_two checked_ilog2'.split()
out=[]
def f(name,params,body,given): out.append((name,params,body,given))
for t in KINDS:
    signed=t[0]=='i'; v=[f'{t}::MIN',f'{t}::MAX','0','1','3',f'{t}::MAX / 2 + 1',f'{t}::MIN + 1']+(['-1','-7'] if signed else ['200'])
    one=[(x,) for x in v]; two=[(x,y) for x in v for y in v]; by=[(x,str(y)) for x in v for y in (0,1,3,7,8,63,127,128,200,1<<31)]; some=[x for x in by if int(x[1])<1000]
    for m in TWO: f(f'{t}_{m}',f'a: {t}, b: {t}',f'a.{m}({"&b" if "cmp" in m else "b"})',two)
    for i,o in enumerate('+ - * / % & | ^ < == >='.split()): f(f'{t}_op{i}',f'a: {t}, b: {t}',f'a {o} b',two)
    for m in ONE+(SIGNED if signed else UNSIGNED): f(f'{t}_{m}',f'a: {t}',f'a.{m}()',one)
    for m in BY: f(f'{t}_{m}',f'a: {t}, b: u32',f'a.{m}(b)',some if 'pow' in m else by)
    f(f'{t}_shl',f'a: {t}, b: u32','a << b',by); f(f'{t}_shr',f'a: {t}, b: u32','a >> b',by); f(f'{t}_far',f'a: {t}, b: u64','(a << (b >> 3)) ^ (a >> (b & 1))',[(x,y) for x in v for y in ('1','8','1 << 35','u64::MAX')])
    f(f'{t}_not',f'a: {t}','!a',one)
    if signed: f(f'{t}_neg',f'a: {t}','-a',one)
    f(f'{t}_as',f'a: {t}','('+', '.join(f'a as {x}' for x in KINDS)+')',one); f(f'{t}_as_other',f'a: {t}','(a as f64, a as f32, a as u8 as char)',one)
    f(f'{t}_try_from',f'a: {t}','('+', '.join(f'{x}::try_from(a).ok()' for x in KINDS)+')',one)
    f(f'{t}_text',f'a: {t}','format!("{a} {a:?} {a:x} {a:#X} {a:b} {a:#o} {a:>9} {a:+} {a:08} {a:<5}|")',one)
    f(f'{t}_sets',f'a: {t}, b: {t}','{ let mut x = a; x ^= b; x |= 1; x &= b; x }',two); f(f'{t}_sets_more',f'a: {t}, b: {t}','{ let mut x = a; x /= b; x += 1; x -= b; x *= 2; x %= 5; x <<= 1; x >>= 2; x }',two)
    f(f'{t}_bytes',f'a: {t}','(a.to_be_bytes(), a.to_le_bytes())',one); f(f'{t}_clamp',f'a: {t}','(a.clamp(1, 5), a.max(2).min(9))',one)
    f(f'{t}_from',f'a: f64',f'a as {t}',[(x,) for x in ('f64::NAN','-1.5','1e10','1e40','f64::INFINITY','-1e39','255.9')])
    f(f'{t}_parse','a: &str',f'a.parse::<{t}>().map_err(|e| e.to_string())',[(f'"{x}"',) for x in ('0','-1','+5','128','-129','99999999999999999999','340282366920938463463374607431768211456','','-','x1',' 1','1_0')])
for x in os.listdir(D+'/src'):
    if re.fullmatch(r'[cg]\d+\.rs',x): os.remove(D+'/src/'+x)
files=[out[i:i+100] for i in range(0,len(out),100)]
for i,l in enumerate(files):
    s='#![allow(warnings)]\nuse crate::kinds::*;\n'+''.join(f'pub fn {n}({p}) -> String {{ format!("{{:?}}", {b}) }}\n' for n,p,b,_ in l)+'pub fn run(t: &mut Told) {\n'
    for n,p,_,given in l:
        ty=[x.split(': ')[1] for x in p.split(', ')]; names=['a','b'][:len(ty)]
        s+=f'    t.one("c{i}::{n}", || {{ let l: &[({", ".join(ty)},)] = &[{", ".join("("+", ".join(g)+",)" for g in given)}]; l.iter().map(|&({", ".join(names)},)| said(|| {n}({", ".join(names)}))).collect::<Vec<_>>().join("; ") }});\n'
    open(f'{D}/src/c{i}.rs','w').write(s+'}\n')
open(D+'/src/lib.rs','w').write('pub mod kinds;\n'+''.join(f'pub mod c{i};\n' for i in range(len(files)))+'pub fn all(t: &mut kinds::Told) { '+' '.join(f'c{i}::run(t);' for i in range(len(files)))+' }\n')
print(len(out),'functions,',sum(len(g) for *_,g in out),'calls')
