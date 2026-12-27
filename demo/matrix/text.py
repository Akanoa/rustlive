S1='" Hello, wörld: a=1; b = 22 "'; S2='"line one\\nline two\\r\\n\\nlast"'
def lines(s): return [l.strip() for l in s.strip().split('\n') if l.strip()]
def split(l): return (l.rsplit(' : ',1)+[''])[:2] if ' : ' in l else (l,'')
strr='''
a.len() : usize
a.is_empty() : bool
a.trim() : &str
a.trim_start() : &str
a.trim_end() : &str
a.trim_matches(' ') : &str
a.trim_start_matches(" H") : &str
a.trim_end_matches(char::is_whitespace) : &str
a.trim_matches(|c: char| !c.is_alphanumeric()) : &str
a.to_uppercase() : String
a.to_lowercase() : String
a.to_ascii_uppercase() : String
a.eq_ignore_ascii_case("x") : bool
a.contains("lo") : bool
a.contains('w') : bool
a.contains(char::is_numeric) : bool
a.contains(['x', '1']) : bool
a.contains(&['x', '1'][..]) : bool
a.contains(|c: char| c == 'z') : bool
a.contains(&"lo".to_string()) : bool
a.starts_with(" H") : bool
a.starts_with(' ') : bool
a.starts_with(|c: char| c.is_ascii_digit()) : bool
a.ends_with(' ') : bool
a.ends_with("22 ") : bool
a.find("l") : Option<usize>
a.find('ö') : Option<usize>
a.find(|c: char| c.is_ascii_digit()) : Option<usize>
a.find(&[',', ';'][..]) : Option<usize>
a.rfind('l') : Option<usize>
a.rfind("zz") : Option<usize>
a.replace("l", "L") : String
a.replace('l', "") : String
a.replacen("l", "_", 2) : String
a.split(' ').collect::<Vec<_>>() : Vec<&str>
a.split(", ").map(|s| s.len()).collect::<Vec<_>>() : Vec<usize>
a.split(|c: char| !c.is_alphanumeric()).filter(|s| !s.is_empty()).collect::<Vec<_>>() : Vec<&str>
a.split([',', ';']).count() : usize
a.split(&[',', ';'][..]).last() : Option<&str>
a.split(char::is_whitespace).map(str::to_string).collect::<Vec<String>>() : Vec<String>
a.splitn(2, ':').collect::<Vec<_>>() : Vec<&str>
a.rsplitn(2, ' ').nth(1) : Option<&str>
a.rsplit(' ').next() : Option<&str>
a.split_terminator(' ').count() : usize
a.split_inclusive(' ').collect::<Vec<_>>() : Vec<&str>
a.split_whitespace().collect::<Vec<_>>() : Vec<&str>
a.split_whitespace().rev().collect::<Vec<_>>().join(" ") : String
a.split_ascii_whitespace().count() : usize
a.split_whitespace().map(|s| s.to_string()).collect::<Vec<String>>() : Vec<String>
a.split_whitespace().last() : Option<&str>
a.split_once(':') : Option<(&str, &str)>
a.split_once(": ").map(|(x, y)| (y.trim(), x.len())) : Option<(&str, usize)>
a.rsplit_once(' ').is_some() : bool
a.split_at(3) : (&str, &str)
a.lines().count() : usize
a.lines().map(|l| l.trim().len()).max() : Option<usize>
a.lines().enumerate().map(|(i, l)| format!("{i}:{l}")).collect::<Vec<_>>().join("|") : String
a.chars().count() : usize
a.chars().rev().collect::<String>() : String
a.chars().filter(|c| c.is_alphabetic()).collect::<String>() : String
a.chars().map(|c| if c == ' ' { '_' } else { c }).collect::<String>() : String
a.chars().next() : Option<char>
a.chars().nth(3) : Option<char>
a.chars().last() : Option<char>
a.chars().next_back() : Option<char>
a.chars().all(|c| c.is_ascii()) : bool
a.chars().any(char::is_uppercase) : bool
a.chars().skip(2).step_by(2).collect::<String>() : String
a.chars().flat_map(|c| c.to_uppercase()).collect::<String>() : String
a.chars().map(|c| c.to_ascii_uppercase()).take(5).collect::<String>() : String
a.chars().position(|c| c == 'w') : Option<usize>
a.chars().filter_map(|c| c.to_digit(10)).sum::<u32>() : u32
a.chars().collect::<Vec<char>>() : Vec<char>
a.chars().collect::<Vec<_>>().len() : usize
a.chars().collect::<BTreeSet<_>>().len() : usize
a.chars().zip(a.chars().skip(1)).filter(|(x, y)| x == y).count() : usize
a.chars().fold(HashMap::new(), |mut m, c| { *m.entry(c).or_insert(0) += 1; m }).len() : usize
a.chars().skip_while(|c| c.is_whitespace()).take_while(|c| !c.is_whitespace()).collect::<String>() : String
a.char_indices().filter(|(_, c)| *c == 'l').map(|(i, _)| i).collect::<Vec<_>>() : Vec<usize>
a.char_indices().rev().next() : Option<(usize, char)>
a.char_indices().find(|(_, c)| c.is_ascii_digit()).map(|(i, _)| &a[i..]) : Option<&str>
a.bytes().map(|b| b as u32).sum::<u32>() : u32
a.bytes().rev().next() : Option<u8>
a.bytes().filter(|b| b.is_ascii_digit()).count() : usize
a.as_bytes().len() : usize
a.as_bytes()[1] : u8
a.as_bytes().iter().filter(|b| **b == b'l').count() : usize
&a.as_bytes()[..3] : &[u8]
a.as_bytes().to_vec() : Vec<u8>
a.as_bytes().first().copied() : Option<u8>
&a[1..4] : &str
&a[7..] : &str
&a[..2] : &str
&a[..=2] : &str
a.get(1..3) : Option<&str>
a.get(8..9) : Option<&str>
a.get(100..).is_none() : bool
a.is_char_boundary(9) : bool
a.strip_prefix(" ") : Option<&str>
a.strip_prefix(' ').unwrap_or(a) : &str
a.strip_suffix("22 ") : Option<&str>
a.matches("l").count() : usize
a.matches(char::is_numeric).collect::<Vec<_>>() : Vec<&str>
a.match_indices("l").map(|(i, _)| i).collect::<Vec<_>>() : Vec<usize>
a.repeat(2) : String
a.parse::<i32>().is_err() : bool
a.parse::<i32>().map_err(|e| e.to_string()) : Result<i32, String>
a.parse::<f64>().ok() : Option<f64>
a.to_string() : String
a.to_owned() : String
String::from(&a[..]) : String
a.is_ascii() : bool
a.escape_debug().to_string() : String
a.char_indices().map(|(i, c)| i + c.len_utf8()).last() : Option<usize>
a.cmp("zz") : Ordering
&a[..] < "b" : bool
&a[..] == "x" : bool
"x" != &a[..] : bool
a.as_bytes().iter().rev().map(|b| *b as char).collect::<String>() : String
a.as_bytes().windows(2).filter(|w| w[0] == w[1]).count() : usize
a.as_bytes().chunks(4).map(|c| c.len()).collect::<Vec<_>>() : Vec<usize>
a.bytes().enumerate().map(|(i, b)| i as u32 * b as u32).fold(0u32, |x, y| x.wrapping_mul(31).wrapping_add(y)) : u32
format!("[{a}]") : String
format!("{:?}", a) : String
format!("{a:>40}|{a:.5}|{a:<8.3}|{:-^40}", a.trim()) : String
Some(a.len()).filter(|n| *n > 3) : Option<usize>
{ let mut o = String::new(); for c in a.chars() { if c.is_alphanumeric() { o.push(c); } else if !o.ends_with('-') { o.push('-'); } } o } : String
{ let mut it = a.chars().peekable(); let mut o = vec![]; while let Some(c) = it.next() { if c.is_ascii_digit() { let mut n = c.to_digit(10).unwrap(); while let Some(d) = it.peek().and_then(|c| c.to_digit(10)) { n = n * 10 + d; it.next(); } o.push(n); } } o } : Vec<u32>
{ let mut it = a.char_indices(); it.next(); it.next(); it.as_str().len() } : usize
{ let b = a.as_bytes(); let mut i = 0; while i < b.len() && b[i] == b' ' { i += 1; } i } : usize
match a.trim() { "x" => 1, s if s.len() > 20 => 2, _ => 3 } : i32
match a.chars().next() { Some('a'..='z') => 1, Some(' ' | '\\t') => 2, Some(_) => 3, None => 4 } : i32
Cow::from(&a[..]).len() : usize
{ let c: Cow<str> = if a.contains(' ') { Cow::Owned(a.replace(' ', "")) } else { Cow::Borrowed(&a[..]) }; c.into_owned() } : String
Path::new(&a[..]).components().count() : usize
'''.replace("'\\\\t'","'\\t'")
for i,l in enumerate(lines(strr)):
    b,r=split(l)
    for j,(t,nob) in enumerate((('&str',''),('&String','&'),('&mut String','&mut '))):
        if j==2 and (i%4 or '&' in r): continue
        lit=(S1 if (i+j)%5 else S2) if not re.search(r'\[1\.\.4\]|\[7\.\.|get\(8|split_at',b) else S1
        case(f'str{j}_{nice(b)}',[('a',t)],r,b,[(nob if j else '',lit if j==0 else lit+'.to_string()')])
    if '&' not in r: case(f'str3_{nice(b)}',[('_n','i32')],r,f'let a = String::from({S1}); let a = &a; {b}',[('','1')]); 
    if i%3==0: case(f'str4_{nice(b)}',[('h','&Holder<String>')],r,b_field(b,'&') if '&a[' not in b else 'let a = &h.x; '+b,[('&',f'Holder {{ id: 7, x: {S1}.to_string(), name: "h".to_string() }}')])
strm='''
a.push('x');
a.push_str("xyz");
a.push_str(&2.to_string());
a.insert(0, '>');
a.insert_str(1, ">>");
a.pop() : Option<char>
a.remove(0) : char
a.truncate(4);
a.clear();
a.retain(|c| c != 'l');
a.drain(..3).collect::<String>() : String
a.replace_range(0..1, "__");
a.extend(['a', 'b']);
a.extend(vec!["cc", "dd"]);
a.split_off(3) : String
a.make_ascii_uppercase();
a.reserve(3);
*a += "tail";
*a = a.trim().to_string();
*a = String::new();
*a = format!("{a}{a}");
std::mem::take(&mut *a) : String
std::mem::replace(&mut *a, "new".into()) : String
{ use std::fmt::Write; write!(a, "{}-{:02}", 1, 2).unwrap(); }
{ use std::fmt::Write; writeln!(a, "{:?}", "q").is_ok() } : bool
{ use std::fmt::Write; a.write_str("ws").is_ok() } : bool
while a.ends_with(' ') { a.pop(); }
if !a.is_empty() { a.push(','); }
for i in 0..3 { a.push_str(&i.to_string()); a.push(' '); }
{ let n = a.len(); a.push('!'); n } : usize
'''
for l in lines(strm):
    b,r=split(l); case('strm_'+nice(b),[('a','&mut String')],r,b,[('&mut ',S1+'.to_string()')]); case('strm_'+nice(b)+'_here',[('_n','i32')],f'({r or "()"}, String)',f'let mut s = {S1}.to_string(); let a = &mut s; let r = {{ {b} }}; (r, s)',[('','1')]); case('strm_'+nice(b)+'_in',[('h','&mut Holder<String>')],r,'let a = &mut h.x; '+b,[('&mut ',f'Holder {{ id: 7, x: {S1}.to_string(), name: "h".to_string() }}')])
for l in lines('''
a + "x" : String
a + &"x".repeat(2) : String
a.into_bytes() : Vec<u8>
a.into_boxed_str() : Box<str>
a.into_boxed_str().len() : usize
a.chars().rev().collect::<String>() + "!" : String
String::from_utf8(a.into_bytes()).unwrap() : String
String::from_utf8_lossy(a.as_bytes()).into_owned() : String
String::from_utf8_lossy(&[72, 255, 105]).to_string() : String
std::str::from_utf8(a.as_bytes()).map(|s| s.len()).unwrap() : usize
String::from_utf8(vec![255]).is_err() : bool
a.parse::<i32>().unwrap_or_default() : i32
a == "x" : bool
a > "x".to_string() : bool
Rc::<str>::from(a) : Rc<str>
Rc::<str>::from(&a[..]) : Rc<str>
Arc::<str>::from(a.as_str()) : Arc<str>
PathBuf::from(a) : PathBuf
Cow::<'static, str>::from(a) : Cow<'static, str>
Cow::<'static, str>::Owned(a) : Cow<'static, str>
Box::<dyn std::error::Error>::from(a).to_string() : String
[a, "x".to_string()].concat() : String
vec![a.clone(), a].join("+") : String
a.lines().map(String::from).collect::<Vec<String>>() : Vec<String>
a.bytes().collect::<Vec<u8>>() : Vec<u8>
{ let mut c = a.chars(); match c.next() { Some(f) => f.to_uppercase().collect::<String>() + c.as_str(), None => String::new() } } : String
Err::<i32, String>(a) : Result<i32, String>
a.leak() : &'static str
'''): b,r=split(l); case('stro_'+nice(b),[('a','String')],r,b,[('',S1+'.to_string()')])
for l in lines('''
a.parse::<i32>() == Ok(42) : bool
a.parse::<i64>().unwrap() : i64
a.parse::<u8>().ok() : Option<u8>
a.parse::<usize>().unwrap_or(0) : usize
a.parse::<f64>().unwrap() : f64
a.parse::<f32>().unwrap() : f32
a.parse::<bool>().is_err() : bool
a.parse::<char>().is_err() : bool
a.parse::<u128>().unwrap() : u128
a.parse::<String>().unwrap() : String
{ let n: u16 = a.parse().unwrap(); n } : u16
{ let n: i8 = a.parse().map_err(|_| "no".to_string())?; Ok(n) } : Result<i8, String>
a.parse() : Result<i32, std::num::ParseIntError>
Ok(a.parse::<i32>()?) : Result<i32, Box<dyn std::error::Error>>
i64::from_str_radix(a, 16).unwrap() : i64
u8::from_str_radix(a, 8).is_ok() : bool
a.chars().map(|c| c.to_digit(10).unwrap()).collect::<Vec<u32>>() : Vec<u32>
a.bytes().map(|b| b - b'0').collect::<Vec<u8>>() : Vec<u8>
a.chars().filter_map(|c| c.to_digit(10)).map(|d| d as u64).product::<u64>() : u64
'''): b,r=split(l); case('num_'+nice(b),[('a','&str')],r,b,[('','"42"')])
# ---- char ----
for l in lines('''
a.is_alphabetic() : bool
a.is_numeric() : bool
a.is_alphanumeric() : bool
a.is_whitespace() : bool
a.is_uppercase() : bool
a.is_lowercase() : bool
a.is_control() : bool
a.is_ascii() : bool
a.is_ascii_alphabetic() : bool
a.is_ascii_digit() : bool
a.is_ascii_hexdigit() : bool
a.is_ascii_alphanumeric() : bool
a.is_ascii_punctuation() : bool
a.is_ascii_uppercase() : bool
a.is_ascii_lowercase() : bool
a.is_ascii_whitespace() : bool
a.is_ascii_graphic() : bool
a.is_ascii_control() : bool
a.is_digit(16) : bool
a.to_digit(36) : Option<u32>
a.to_ascii_uppercase() : char
a.to_ascii_lowercase() : char
a.to_uppercase().next() : Option<char>
a.to_uppercase().collect::<String>() : String
a.to_lowercase().to_string() : String
a.len_utf8() : usize
a.eq_ignore_ascii_case(&'F') : bool
a as u32 : u32
a as u8 : u8
a as i32 - 'a' as i32 : i32
u32::from(a) : u32
a.to_string() : String
String::from(a) : String
(a as u8 + 1) as char : char
char::from(b'x') == a : bool
char::from_u32(a as u32 + 1) : Option<char>
char::from_digit(7, 10) : Option<char>
('a'..='f').contains(&a) : bool
a >= 'a' && a <= 'z' : bool
a.max('b') : char
matches!(a, 'a'..='c' | 'f') : bool
match a { 'a' | 'e' => 1, '0'..='9' => 2, c if c.is_uppercase() => 3, _ => 4 } : i32
a.escape_unicode().to_string() : String
a.encode_utf8(&mut [0; 4]).len() : usize
(a..='h').collect::<String>() : String
(a..'h').rev().count() : usize
format!("{a}{a:?}{a:>3}") : String
[a, 'x'].iter().collect::<String>() : String
u8::try_from(a).is_ok() : bool
"xfy".find(a) : Option<usize>
"xfy".split(a).count() : usize
'''): 
    b,r=split(l); case('char_'+nice(b),[('a','char')],r,b,[('',"'f'")]); case('charr_'+nice(b),[('s','&[char]')],r,'let a = s[1]; '+b,[('',"&['x', 'A']")])
# ---- whole numbers ----
INTS=['i32','u8','usize','i64','u64','u32','i8','u16','i16','isize']; ti=0
for i,l in enumerate(lines('''
a + b : N
a - b : N
a * b : N
a / b : N
a % b : N
-(a as i64) : i64
!a : N
a & b : N
a | b : N
a ^ b : N
a << 2 : N
a >> 1 : N
a.pow(2) : N
a.abs_diff(b) : UN
a.min(b) : N
a.max(b) : N
a.clamp(2, 3) : N
a.checked_add(b) : Option<N>
a.checked_sub(b) : Option<N>
a.checked_mul(b) : Option<N>
a.checked_div(0) : Option<N>
a.checked_rem(b) : Option<N>
a.checked_pow(9) : Option<N>
a.saturating_add(N::MAX) : N
a.saturating_sub(N::MAX) : N
a.saturating_mul(b) : N
a.wrapping_add(N::MAX) : N
a.wrapping_sub(N::MAX) : N
a.wrapping_mul(N::MAX) : N
a.wrapping_neg() : N
a.wrapping_shl(3) : N
a.overflowing_add(N::MAX) : (N, bool)
a.overflowing_sub(b) : (N, bool)
a.overflowing_mul(N::MAX) : (N, bool)
a.rem_euclid(b) : N
a.div_euclid(b) : N
a.count_ones() : u32
a.count_zeros() : u32
a.leading_zeros() : u32
a.trailing_zeros() : u32
a.rotate_left(3) : N
a.rotate_right(3) : N
a.swap_bytes() : N
a.reverse_bits() : N
a.isqrt() : N
a.ilog2() : u32
a.to_be_bytes().len() : usize
a.to_le_bytes()[0] : u8
N::from_be_bytes(a.to_be_bytes()) == a : bool
a.to_string() : String
a.cmp(&b) : Ordering
a.partial_cmp(&b) : Option<Ordering>
a == b : bool
a < b : bool
a >= b : bool
N::MAX - a : N
N::MIN : N
N::BITS : u32
a as f64 / 2.0 : f64
a as u8 : u8
a as i8 : i8
a as u64 : u64
a as usize : usize
a as f32 : f32
(a as i64 - 300) as u8 : u8
a as i64 as u32 : u32
u8::try_from(a).is_ok() : bool
i8::try_from(a as i64 + 200).is_err() : bool
N::try_from(5i64).unwrap() : N
usize::try_from(a).unwrap() : usize
{ let n: Result<u16, _> = (a as i64 * 99999).try_into(); n.is_err() } : bool
i128::from(a as i64) + 1 : i128
u128::from(a as u64) * 2 : u128
(0..a).sum::<N>() : N
(0..a).map(|x| x * x).collect::<Vec<_>>() : Vec<N>
(1..=b).product::<N>() : N
(1..=a).rev().collect::<Vec<N>>() : Vec<N>
(0..a).step_by(2).count() : usize
(0..a).contains(&b) : bool
(b..=a).contains(&3) : bool
(0..a).filter(|x| x % 2 == 0).max() : Option<N>
(0..a).zip(0..b).last() : Option<(N, N)>
(0..b).flat_map(|x| (0..x).map(move |y| (x, y))).count() : usize
(0..a).any(|x| x == b) : bool
(0..).take(3).collect::<Vec<N>>() : Vec<N>
(0..a).chain(5..7).fold(0, |x, y| x + y) : N
(0..a).len_hint() : usize
{ let mut n = 0; for i in 0..a { if i == b { continue; } n += i; } n } : N
{ let mut n = a; let mut k = 0; while n > 1 { n /= 2; k += 1; } k } : i32
{ let mut n = 0; for i in (0..=a).rev() { n = i; } n } : N
{ let mut x = a; x += b; x -= 1; x *= 2; x /= 3; x %= 5; x } : N
{ let mut x = a; x <<= 1; x |= 1; x &= 7; x ^= 2; x >>= 1; x } : N
{ let (mut x, mut y) = (a, b); while y != 0 { let t = y; y = x % y; x = t; } x } : N
{ 'o: loop { for i in 0..a { if i * i > a { break 'o i; } } break a; } } : N
match a { 0 => "none", 1..=3 => "few", _ if a > 100 => "huge", _ => "many" }.to_string() : String
if a > b { a } else if a == b { 0 } else { b } : N
[a, b].iter().sum::<N>() : N
[a, b].iter().copied().max() : Option<N>
[a; 3] : [N; 3]
[1, 2, 3, 4, 5, 6, 7][a as usize] : N
vec![a; b as usize] : Vec<N>
format!("{a:04}|{a:>5}|{a:<5}|{a:^5}|{a:+}") : String
format!("{a:x}|{a:X}|{a:#x}|{a:b}|{a:#010b}|{a:o}") : String
format!("{:width$}|{:>1$}|{2:?}", a, 5, b, width = 6) : String
a.is_power_of_two_() : bool
std::cmp::max(a, b) : N
Some(a).map_or(0, |x| x + b) : N
(a, b) < (b, a) : bool
{ let f = |x: N| x + b; f(a) } : N
{ let mut c = 0; let mut f = || { c += 1; c }; f(); f(); c } : i32
a.is_positive_() : bool
std::num::NonZeroU32::new(a as u32).map(|n| n.get()) : Option<u32>
Duration::from_secs(a as u64).as_millis() : u128
std::iter::successors(Some(a), |x| if *x > 1 { Some(x / 2) } else { None }).collect::<Vec<_>>() : Vec<N>
std::iter::repeat(a).take(2).sum::<N>() : N
{ let mut i = 0; std::iter::from_fn(|| { i += 1; if i < 4 { Some(i) } else { None } }).sum::<i32>() } : i32
'''.replace('(0..a).len_hint() : usize\n','').replace('a.is_power_of_two_() : bool\n','').replace('a.is_positive_() : bool\n',''))):
    b,r=split(l)
    for j in range(3):
        t=INTS[(i*3+j)%10]; 
        if t in('u8','i8') and ('5]' in b): t='i32'
        if t[0]=='u' and 'try_from(a)' in b and 0: continue
        u='u'+t[1:]
        f=lambda s: re.sub(r'\bUN\b',u,re.sub(r'\bN\b',t,s))
        case(f'int_{t}_{nice(b)}',[('a',t),('b',t)],f(r),f(b),[('','5'),('','2')])
        if j==0: case(f'intr_{t}_{nice(b)}',[('p',f'&({t}, {t})')],f(r),'let (a, b) = *p; '+f(b),[('&','(5, 2)')])
for l in lines('a.abs() : N\na.signum() : N\na.is_negative() : bool\na.is_positive() : bool\na.unsigned_abs() : UN\n-a : N\na.checked_neg() : Option<N>\na.wrapping_abs() : N\na >> 1 : N\na / 2 : N\na % 3 : N\na.rem_euclid(3) : N\na as UN : UN\na as u8 : u8\na as f64 : f64\na.checked_abs() : Option<N>'):
    b,r=split(l)
    for t in('i32','i64','i8','i16'): f=lambda s: re.sub(r'\bUN\b','u'+t[1:],re.sub(r'\bN\b',t,s)); case(f'sint_{t}_{nice(b)}',[('a',t)],f(r),f(b),[('','-7')])
for l in lines('a.is_power_of_two() : bool\na.next_power_of_two() : N\na.is_multiple_of(4) : bool\na.div_ceil(3) : N\na.checked_next_power_of_two() : Option<N>'):
    b,r=split(l)
    for t in('u32','u8','usize','u64'): f=lambda s: re.sub(r'\bN\b',t,s); case(f'uint_{t}_{nice(b)}',[('a',t)],f(r),f(b),[('','12')])
for t in('i32','u8','u64','usize','i64'):
    for l in lines('*a += 2;\n*a -= 1;\n*a = *a * 3;\n*a = a.wrapping_add(250 as N);\n{ *a += 1; *a } : N\nstd::mem::swap(a, &mut 9);\nif *a > 3 { *a = 0; }\n{ let b = &mut *a; *b += 1; *b *= 2; }\n*a <<= 1;\n*a = (*a).max(9);\nfor _ in 0..3 { *a += 1; }'): b,r=split(l); f=lambda s: re.sub(r'\bN\b',t,s); case(f'intm_{t}_{nice(b)}',[('a','&mut '+t)],f(r),f(b),[('&mut ','5')])
# ---- 128 bits ----
for l in lines('a + 1 : N\na * a : N\na % 7 : N\na / 3 : N\na > 5 : bool\na.to_string() : String\na as u64 : u64\nformat!("{a:x}") : String\nu64::try_from(a).is_ok() : bool\na == 5 : bool\n(a >> 3) as u32 : u32\na as f64 : f64\n{ let mut x = a; x += 2; x } : N\na.pow(2) : N\nvec![a, a].iter().sum::<N>() : N\na.min(3) : N\nSome(a) : Option<N>'):
    b,r=split(l)
    for t in('u128','i128'): f=lambda s: re.sub(r'\bN\b',t,s); case(f'big_{t}_{nice(b)}',[('a',t)],f(r),f(b),[('','123456789012')])
# ---- floating point ----
for l in lines('''
a + b : N
a - b : N
a * b : N
a / b : N
a % b : N
-a : N
a.abs() : N
a.sqrt() : N
a.cbrt() : N
a.powi(3) : N
a.powf(b) : N
a.exp() : N
a.ln() : N
a.log10() : N
a.log2() : N
a.log(3.0) : N
a.sin() : N
a.cos() : N
a.tan() : N
a.atan2(b) : N
a.sin_cos().0 : N
a.tanh() : N
a.floor() : N
a.ceil() : N
a.round() : N
a.trunc() : N
a.fract() : N
a.signum() : N
a.hypot(b) : N
a.recip() : N
a.mul_add(b, 1.0) : N
a.to_degrees() : N
a.to_radians() : N
a.min(b) : N
a.max(b) : N
a.clamp(0.0, 1.0) : N
a.copysign(-1.0) : N
a.rem_euclid(b) : N
a.is_nan() : bool
a.is_finite() : bool
a.is_infinite() : bool
a.is_sign_negative() : bool
a.total_cmp(&b) : Ordering
a.partial_cmp(&b) : Option<Ordering>
a.to_bits() : BITS
a.to_string() : String
a as i32 : i32
a as u8 : u8
a as usize : usize
a as i64 as N : N
a as f32 : f32
a as f64 : f64
a < b : bool
a == b : bool
(a / 0.0).is_infinite() : bool
(0.0 as N / 0.0).is_nan() : bool
N::MAX > a : bool
N::EPSILON : N
N::NAN.max(a) : N
N::from(2u8) + a : N
std::f64::consts::PI as N * a : N
(a * 100.0).round() / 100.0 : N
format!("{a}|{a:.2}|{a:8.3}|{a:<8}|{a:+.1}|{a:e}|{a:?}") : String
format!("{:.1$}|{:>w$.p$}", a, 2, w = 9, p = 1) : String
[a, b].iter().cloned().fold(N::NEG_INFINITY, N::max) : N
[a, b, 1.0].iter().sum::<N>() / 3.0 : N
[a, b].iter().map(|x| x * x).sum::<N>().sqrt() : N
[a, b].iter().copied().fold(0.0, |x, y| x + y) : N
{ let mut v = vec![a, b, 1.0]; v.sort_by(|x, y| x.partial_cmp(y).unwrap()); v } : Vec<N>
{ let mut v = vec![a, b, 1.0]; v.sort_by(|x, y| y.total_cmp(x)); v } : Vec<N>
{ let mut x = a; x += b; x *= 2.0; x -= 1.0; x /= 3.0; x } : N
if a > 1.0 && b < 9.0 { 1.0 } else { 0.0 } : N
(a, b) : (N, N)
(0..3).map(|i| i as N * a).collect::<Vec<N>>() : Vec<N>
'''):
    b,r=split(l)
    for t in('f64','f32'): f=lambda s: re.sub(r'\bN\b',t,s).replace('BITS','u'+t[1:]); case(f'float_{t}_{nice(b)}',[('a',t),('b',t)],f(r),f(b),[('','2.75'),('','0.5')])
# ---- time and paths ----
for l in lines('a + Duration::from_secs(1) : Duration\na - Duration::from_millis(1) : Duration\na * 3 : Duration\na / 2 : Duration\na.as_secs() : u64\na.as_millis() : u128\na.as_secs_f64() : f64\na.subsec_millis() : u32\na.checked_sub(Duration::from_secs(99)) : Option<Duration>\na.saturating_sub(Duration::from_secs(99)) : Duration\na > Duration::ZERO : bool\na.is_zero() : bool\na.max(Duration::from_secs(1)) : Duration\nformat!("{a:?}") : String\na.mul_f64(1.5) : Duration\n[a, a].iter().sum::<Duration>() : Duration\na.as_nanos() as u64 : u64\n{ let mut b = a; b += a; b } : Duration'): b,r=split(l); case('dur_'+nice(b),[('a','Duration')],r,b,[('','Duration::from_millis(1500)')])
for l in lines('a.join("x") : PathBuf\na.parent() : Option<&Path>\na.file_name().map(|n| n.to_string_lossy().into_owned()) : Option<String>\na.file_name().and_then(|n| n.to_str()) : Option<&str>\na.file_stem().is_some() : bool\na.extension().map(|e| e == "rs").unwrap_or(false) : bool\na.extension().and_then(|e| e.to_str()) : Option<&str>\na.with_extension("txt") : PathBuf\na.with_file_name("y") : PathBuf\na.to_path_buf() : PathBuf\na.display().to_string() : String\na.to_str() : Option<&str>\na.to_string_lossy().len() : usize\na.starts_with("/a") : bool\na.ends_with("c.rs") : bool\na.strip_prefix("/a").ok() : Option<&Path>\na.is_absolute() : bool\na.is_relative() : bool\na.exists() : bool\na.components().count() : usize\na.components().map(|c| c.as_os_str().to_string_lossy().to_string()).collect::<Vec<_>>() : Vec<String>\na.ancestors().count() : usize\na.iter().count() : usize\nformat!("{}", a.display()) : String\na == Path::new("/a") : bool'):
    b,r=split(l); case('path_'+nice(b),[('a','&Path')],r,b,[('','Path::new("/a/b/c.rs")')]); case('pathb_'+nice(b),[('a','&PathBuf')],r,b if '==' not in b else 'a.as_path() == Path::new("/a") ',[('&','PathBuf::from("/a/b/c.rs")')])
for l in lines('a.push("x");\na.pop() : bool\na.set_extension("md") : bool\na.set_file_name("z");\n*a = a.join("q");'): b,r=split(l); case('pathm_'+nice(b),[('a','&mut PathBuf')],r,b,[('&mut ','PathBuf::from("/a/b/c.rs")')])
# ---- own types ----
OWNM=[('s','&Own','&','Own::new(3, "abc")','''
s.n : i64
s.s.len() : usize
s.len() : usize
s.twice() + s.n : i64
s.clone() : Own
Own { n: 9, ..s.clone() } : Own
Own { n: s.n + 1, s: s.s.clone() } : Own
s.s.as_str() : &str
&s.s : &String
&s.s[1..] : &str
(s.n, s.s.clone()) : (i64, String)
{ let Own { n, s } = s; *n + s.len() as i64 } : i64
{ let Own { n, .. } = *s; n } : i64
match s { Own { n: 3, s } => s.len(), Own { n, .. } if *n > 9 => 1, _ => 0 } : usize
*s == Own::new(3, "abc") : bool
s < &Own::new(4, "") : bool
s.to_string() : String
format!("{s} {s:?} {}", s.n) : String
Some(s).map(|o| o.n) : Option<i64>
Box::new(s.clone()) : Box<Own>
{ let l = vec![s, s]; l.iter().map(|o| o.n).sum() } : i64
{ let f = |o: &Own| o.n * 2; f(s) } : i64
{ let f = Own::twice; f(s) } : i64
[s.clone()].iter().map(Own::twice).sum::<i64>() : i64
'''),('s','&mut Own','&mut ','Own::new(3, "abc")','''
s.n += 1;
s.n = s.twice();
s.s.push('d');
s.s = String::new();
*s = Own::new(1, "z");
s.s.clear();
{ let n = &mut s.n; *n *= 2; }
{ let Own { n, s } = s; *n = s.len() as i64; s.push('!'); }
std::mem::take(&mut s.s) : String
std::mem::take(&mut *s) : Own
std::mem::replace(&mut *s, Own::new(0, "")) : Own
{ let old = s.clone(); s.n = -1; old } : Own
if s.n > 2 { s.s = s.s.to_uppercase(); }
s.s += "x";
{ s.n += 1; s.n } : i64
{ let t = &mut *s; t.n = 5; t.s.push_str("t"); t.len() } : usize
for i in 0..3 { s.n += i; }
'''),('s','Own','','Own::new(3, "abc")','''
s.s : String
s.n : i64
{ let Own { n, s } = s; (s, n) } : (String, i64)
{ let mut s = s; s.n = 0; s } : Own
Own { n: 1, ..s } : Own
(s.s, s.n + 1) : (String, i64)
Rc::new(s) : Rc<Own>
{ let r = Rc::new(RefCell::new(s)); r.borrow_mut().n += 1; let n = r.borrow().n; n } : i64
{ let r = Rc::new(s); let q = Rc::clone(&r); q.n + r.n } : i64
vec![s].into_iter().map(|o| o.s).collect::<Vec<_>>() : Vec<String>
Ok::<_, String>(s).map(|o| o.n) : Result<i64, String>
'''),('k','&Kind','&','Kind::Named { a: 2, b: "bb".to_string() }','''
match k { Kind::One => 0, Kind::Two(n) => *n, Kind::Named { a, b } => *a as i32 + b.len() as i32 } : i32
matches!(k, Kind::Named { a: 2, .. }) : bool
if let Kind::Named { b, .. } = k { b.as_str() } else { "" } : &str
if let Kind::Two(n) = k { Some(*n) } else { None } : Option<i32>
k.size() : i64
k.clone() : Kind
*k == Kind::One : bool
matches!(k, Kind::One | Kind::Two(_)) : bool
match *k { Kind::Two(n) if n > 1 => n, Kind::Two(_) => 1, _ => 2 } : i32
match (k, 1) { (Kind::Named { a, .. }, 1) => *a, _ => 0 } : u8
format!("{k:?}") : String
{ use Kind::*; match k { One => 1, Two(..) => 2, Named { .. } => 3 } } : i32
[Kind::One, k.clone()].iter().filter(|x| matches!(x, Kind::Named { .. })).count() : usize
{ let mut l = vec![k.clone(), Kind::Two(1), Kind::One]; l.sort(); l } : Vec<Kind>
'''),('k','&mut Kind','&mut ','Kind::Two(4)','''
*k = Kind::One;
if let Kind::Two(n) = k { *n += 1; }
match k { Kind::Two(n) => *n *= 2, Kind::Named { b, .. } => b.clear(), _ => {} }
std::mem::replace(&mut *k, Kind::One) : Kind
*k = match k { Kind::Two(n) => Kind::Named { a: *n as u8, b: "x".into() }, _ => Kind::One };
match std::mem::take(&mut *k) { Kind::Two(n) => { *k = Kind::Two(n + 1); n } _ => 0 } : i32
'''),('k','Kind','','Kind::Named { a: 2, b: "bb".to_string() }','''
match k { Kind::Named { b, .. } => b, _ => String::new() } : String
match k { Kind::Named { a, b } if a > 1 => Some((a, b)), _ => None } : Option<(u8, String)>
if let Kind::Named { b, .. } = k { b + "x" } else { "".into() } : String
{ let Kind::Named { b, .. } = k else { return String::new() }; b } : String
vec![k, Kind::One].into_iter().map(|x| x.size()).sum::<i64>() : i64
''')]
for p,t,nob,mk,ls in OWNM:
    for l in lines(ls): b,r=split(l); case('own_'+nice(b),[(p,t)],r,b,[(nob,mk)])
for l in lines('''
h.id + 1 : u32
h.x.n : i64
h.x.s.len() : usize
h.x.len() + h.name.len() : usize
&h.x : &Own
&h.x.s : &String
h.x.clone() : Own
&h.name[..] : &str
{ let Holder { id, x, name } = h; (*id, x.n, name.len()) } : (u32, i64, usize)
'''): b,r=split(l); case('hold_'+nice(b),[('h','&Holder<Own>')],r,b,[('&','Holder { id: 1, x: Own::new(3, "abc"), name: "nm".to_string() }')])
for l in lines('''
h.id += 1;
h.x.n += h.id as i64;
h.x.s.push_str(&h.name);
h.x = Own::new(0, "");
std::mem::swap(&mut h.x.s, &mut h.name);
{ let x = &mut h.x; x.n = 1; h.name.push('x'); }
{ h.x.n = 5; let y = h.x.clone(); h.id = 2; y } : Own
{ let Holder { id, x, .. } = h; *id += 1; x.n -= 1; }
std::mem::take(&mut h.name) : String
'''): b,r=split(l); case('holdm_'+nice(b),[('h','&mut Holder<Own>')],r,b,[('&mut ','Holder { id: 1, x: Own::new(3, "abc"), name: "nm".to_string() }')])
# ---- functions that take functions ----
for b,ps,r,a in [
 ('l.iter().map(|x| f(*x)).collect()',[('l','&[i32]'),('f','impl Fn(i32) -> i32')],'Vec<i32>',[('','&[1, 2, 3]'),('','|x| x * 2')]),
 ('l.iter().map(f).collect()',[('l','&[Own]'),('f','impl Fn(&Own) -> i64')],'Vec<i64>',[('','&[Own::new(1, "a"), Own::new(2, "b")]'),('','|x| x.n * 2')]),
 ('f(a)',[('a','i32'),('f','fn(i32) -> i32')],'i32',[('','3'),('','|x| x * 2')]),
 ('f(&a) + 1',[('a','i32'),('f','&dyn Fn(&i32) -> i32')],'i32',[('','3'),('','&|x| x * 2')]),
 ('f(a); f(a + 1);',[('a','i32'),('mut f','impl FnMut(i32)')],'',[('','3'),('','|x| { let _ = x; }')]),
 ('f(Own::new(1, "x"))',[('f','impl FnOnce(Own) -> String')],'String',[('','|o| o.s')]),
 ('f.map(|f| f(2)).unwrap_or(0)',[('f','Option<fn(i32) -> i32>')],'i32',[('','Some(|x| x + 1)')]),
 ('l.into_iter().collect()',[('l','impl Iterator<Item = i32>')],'Vec<i32>',[('','1..4')]),
 ('l.into_iter().map(|s| s.as_ref().len()).sum()',[('l','impl IntoIterator<Item = impl AsRef<str>>')],'usize',[('','["a", "bcd"]')]),
 ('s.into().len()',[('s','impl Into<String>')],'usize',[('','"abc"')]),
 ('s.as_ref().to_uppercase()',[('s','impl AsRef<str>')],'String',[('','"abc"')]),
 ('format!("{a}-{b:?}")',[('a','impl fmt::Display'),('b','impl fmt::Debug')],'String',[('','3'),('','"q"')]),
 ('a.to_string()',[('a','&dyn fmt::Display')],'String',[('','&3.5')]),
 ('l.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")',[('l','&[Box<dyn fmt::Display>]')],'String',[('','&[Box::new(1), Box::new("b")]')]),
 ('Box::new(move |x| x + n)',[('n','i32')],'Box<dyn Fn(i32) -> i32>',None),
 ('(0..n).map(|x| x * 2)',[('n','i32')],'impl Iterator<Item = i32>',None),
 ('move |x| x + n',[('n','i32')],'impl Fn(i32) -> i32',None),
 ('Box::new((0..n).filter(|x| x % 2 == 0))',[('n','i32')],'Box<dyn Iterator<Item = i32>>',None),
]:
    if a is None:
        w={'Box<dyn Fn(i32) -> i32>':'let g = %s; g(1)','impl Fn(i32) -> i32':'let g = %s; g(1)'}.get(r,'%s.collect::<Vec<_>>()')
        n+=1; nm=f'fun_{nice(b)}_{n}'; out.append((nm,ps,r,b,[('','WRAP'+w)])); continue
    case('fun_'+nice(b),ps,r,b,a)
exec(open(os.path.join(D,'nested.py')).read())
