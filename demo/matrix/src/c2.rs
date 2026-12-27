#![allow(warnings)]
use crate::kinds::*;
pub fn one_dur_a_max_1_8091(a: Duration) -> Duration { a.max(Duration::from_millis(1)) }
pub fn one_bool_a_max_1_8101(a: bool) -> bool { a.max(false) }
pub fn one_tup_std_cmp_min_a_2_8111(a: (i32, String)) -> (i32, String) { std::cmp::min(a, (2, "b".to_string())) }
pub fn one_arr_std_cmp_min_a_2_8121(a: [u8; 2]) -> [u8; 2] { std::cmp::min(a, [2, 9]) }
pub fn one_u64_std_cmp_min_a_2_8131(a: u64) -> u64 { std::cmp::min(a, 2) }
pub fn one_f64_if_1_2_a_else_1_8141(a: f64) -> f64 { if 1 > 2 { a } else { 1.0 } }
pub fn one_i32_if_1_2_a_else_1_8151(a: i32) -> i32 { if 1 > 2 { a } else { 1 } }
pub fn one_pair_match_3_1_1___a_here_8161(_n: i32) -> Pair { #[allow(unused_mut)] let mut a: Pair = Pair(3, 1); match 3 { 1 => Pair(1, 2), _ => a } }
pub fn one_string_match_3_1_1___a_here_8171(_n: i32) -> String { #[allow(unused_mut)] let mut a: String = "cc".to_string(); match 3 { 1 => "a".to_string(), _ => a } }
pub fn one_opt_std_iter_once_a_collect_vec_here_8181(_n: i32) -> Vec<Option<String>> { #[allow(unused_mut)] let mut a: Option<String> = Some("c".to_string()); std::iter::once(a).collect::<Vec<_>>() }
pub fn one_kind_std_iter_once_a_collect_vec_8191(a: Kind) -> Vec<Kind> { std::iter::once(a).collect::<Vec<_>>() }
pub fn one_char_std_iter_repeat_a_take_2_col_here_8201(_n: i32) -> Vec<char> { #[allow(unused_mut)] let mut a: char = 'c'; std::iter::repeat(a).take(2).collect::<Vec<_>>() }
pub fn one_odd_std_iter_repeat_a_take_2_col_8211(a: Odd) -> Vec<Odd> { std::iter::repeat(a).take(2).collect::<Vec<_>>() }
pub fn one_rc_std_iter_repeat_a_take_2_col_8221(a: Rc<Own>) -> Vec<Rc<Own>> { std::iter::repeat(a).take(2).collect::<Vec<_>>() }
pub fn one_pair_let_mut_l_vec_new_l_push_a_l_8231(a: Pair) -> Vec<Pair> { { let mut l = Vec::new(); l.push(a); l } }
pub fn one_string_let_mut_l_vec_new_l_push_a_l_here_8241(_n: i32) -> Vec<String> { #[allow(unused_mut)] let mut a: String = "cc".to_string(); { let mut l = Vec::new(); l.push(a); l } }
pub fn one_opt_let_mut_m_hashmap_new_m_inse_8251(a: Option<String>) -> Option<Option<String>> { { let mut m = HashMap::new(); m.insert(1, a); m.remove(&1) } }
pub fn one_kind_let_mut_m_hashmap_new_m_inse_8261(a: Kind) -> Option<Kind> { { let mut m = HashMap::new(); m.insert(1, a); m.remove(&1) } }
pub fn one_usize_let___a_default_default_here_8271(_n: i32) -> usize { #[allow(unused_mut)] let mut a: usize = 3; { let _ = a; Default::default() } }
pub fn one_string_let___a_default_default_here_8281(_n: i32) -> String { #[allow(unused_mut)] let mut a: String = "cc".to_string(); { let _ = a; Default::default() } }
pub fn one_tup_let___a_default_default_8291(a: (i32, String)) -> (i32, String) { { let _ = a; Default::default() } }
pub fn one_arr_let___a_default_default_8301(a: [u8; 2]) -> [u8; 2] { { let _ = a; Default::default() } }
pub fn one_f64_let___a_t_default_here_8311(_n: i32) -> f64 { #[allow(unused_mut)] let mut a: f64 = 3.5; { let _ = a; <f64>::default() } }
pub fn one_pair_let___a_t_default_8321(a: Pair) -> Pair { { let _ = a; <Pair>::default() } }
pub fn one_list_let___a_t_default_8331(a: Vec<i32>) -> Vec<i32> { { let _ = a; <Vec<i32>>::default() } }
pub fn one_i32_let___a_t_default_8341(a: i32) -> i32 { { let _ = a; <i32>::default() } }
pub fn str0_a_trim_8351<'a>(a: &'a str) -> &'a str { a.trim() }
pub fn str1_a_trim_start_matches_h_8361<'a>(a: &'a String) -> &'a str { a.trim_start_matches(" H") }
pub fn str0_a_to_lowercase_8371(a: &str) -> String { a.to_lowercase() }
pub fn str4_a_eq_ignore_ascii_case_x_8381(h: &Holder<String>) -> bool { h.x.eq_ignore_ascii_case("x") }
pub fn str4_a_contains_char_is_numeric_8391(h: &Holder<String>) -> bool { h.x.contains(char::is_numeric) }
pub fn str3_a_contains_c_char_c_z_8401(_n: i32) -> bool { let a = String::from(" Hello, wörld: a=1; b = 22 "); let a = &a; a.contains(|c: char| c == 'z') }
pub fn str1_a_starts_with_8411(a: &String) -> bool { a.starts_with(' ') }
pub fn str1_a_ends_with_22_8421(a: &String) -> bool { a.ends_with("22 ") }
pub fn str0_a_find_c_char_c_is_ascii_dig_8431(a: &str) -> Option<usize> { a.find(|c: char| c.is_ascii_digit()) }
pub fn str3_a_rfind_l_8441(_n: i32) -> Option<usize> { let a = String::from(" Hello, wörld: a=1; b = 22 "); let a = &a; a.rfind('l') }
pub fn str2_a_replace_l_8451(a: &mut String) -> String { a.replace('l', "") }
pub fn str3_a_split_map_s_s_len_collect__8461(_n: i32) -> Vec<usize> { let a = String::from(" Hello, wörld: a=1; b = 22 "); let a = &a; a.split(", ").map(|s| s.len()).collect::<Vec<_>>() }
pub fn str1_a_split_char_is_whitespace_m_8471(a: &String) -> Vec<String> { a.split(char::is_whitespace).map(str::to_string).collect::<Vec<String>>() }
pub fn str0_a_split_terminator_count_8481(a: &str) -> usize { a.split_terminator(' ').count() }
pub fn str3_a_split_whitespace_rev_colle_8491(_n: i32) -> String { let a = String::from(" Hello, wörld: a=1; b = 22 "); let a = &a; a.split_whitespace().rev().collect::<Vec<_>>().join(" ") }
pub fn str1_a_split_whitespace_last_8501<'a>(a: &'a String) -> Option<&'a str> { a.split_whitespace().last() }
pub fn str0_a_split_at_3_8511<'a>(a: &'a str) -> (&'a str, &'a str) { a.split_at(3) }
pub fn str1_a_lines_enumerate_map_i_l_fo_8521(a: &String) -> String { a.lines().enumerate().map(|(i, l)| format!("{i}:{l}")).collect::<Vec<_>>().join("|") }
pub fn str0_a_chars_filter_c_c_is_alphab_8531(a: &str) -> String { a.chars().filter(|c| c.is_alphabetic()).collect::<String>() }
pub fn str3_a_chars_next_8541(_n: i32) -> Option<char> { let a = String::from(" Hello, wörld: a=1; b = 22 "); let a = &a; a.chars().next() }
pub fn str2_a_chars_next_back_8551(a: &mut String) -> Option<char> { a.chars().next_back() }
pub fn str1_a_chars_skip_2_step_by_2_col_8561(a: &String) -> String { a.chars().skip(2).step_by(2).collect::<String>() }
pub fn str0_a_chars_position_c_c_w_8571(a: &str) -> Option<usize> { a.chars().position(|c| c == 'w') }
pub fn str4_a_chars_collect_vec_char_8581(h: &Holder<String>) -> Vec<char> { h.x.chars().collect::<Vec<char>>() }
pub fn str4_a_chars_zip_a_chars_skip_1_f_8591(h: &Holder<String>) -> usize { h.x.chars().zip(h.x.chars().skip(1)).filter(|(x, y)| x == y).count() }
pub fn str3_a_char_indices_filter___c_c__8601(_n: i32) -> Vec<usize> { let a = String::from(" Hello, wörld: a=1; b = 22 "); let a = &a; a.char_indices().filter(|(_, c)| *c == 'l').map(|(i, _)| i).collect::<Vec<_>>() }
pub fn str4_a_bytes_map_b_b_as_u32_sum_u_8611(h: &Holder<String>) -> u32 { h.x.bytes().map(|b| b as u32).sum::<u32>() }
pub fn str3_a_as_bytes_len_8621(_n: i32) -> usize { let a = String::from(" Hello, wörld: a=1; b = 22 "); let a = &a; a.as_bytes().len() }
pub fn str4_a_as_bytes_3_8631<'a>(h: &'a Holder<String>) -> &'a [u8] { &h.x.as_bytes()[..3] }
pub fn str4_a_1_4_8641<'a>(h: &'a Holder<String>) -> &'a str { let a = &h.x; &a[1..4] }
pub fn str0_a_get_8_9_8651<'a>(a: &'a str) -> Option<&'a str> { a.get(8..9) }
pub fn str0_a_strip_prefix_8661<'a>(a: &'a str) -> Option<&'a str> { a.strip_prefix(" ") }
pub fn str0_a_matches_char_is_numeric_co_8671<'a>(a: &'a str) -> Vec<&'a str> { a.matches(char::is_numeric).collect::<Vec<_>>() }
pub fn str0_a_parse_i32_is_err_8681(a: &str) -> bool { a.parse::<i32>().is_err() }
pub fn str0_a_to_string_8691(a: &str) -> String { a.to_string() }
pub fn str1_a_is_ascii_8703(a: &String) -> bool { a.is_ascii() }
pub fn str0_a_cmp_zz_8713(a: &str) -> Ordering { a.cmp("zz") }
pub fn str3_x_a_8726(_n: i32) -> bool { let a = String::from(" Hello, wörld: a=1; b = 22 "); let a = &a; "x" != &a[..] }
pub fn str2_a_as_bytes_chunks_4_map_c_c__8736(a: &mut String) -> Vec<usize> { a.as_bytes().chunks(4).map(|c| c.len()).collect::<Vec<_>>() }
pub fn str1_format_a_8746(a: &String) -> String { format!("{:?}", a) }
pub fn str0_let_mut_o_string_new_for_c_i_8756(a: &str) -> String { { let mut o = String::new(); for c in a.chars() { if c.is_alphanumeric() { o.push(c); } else if !o.ends_with('-') { o.push('-'); } } o } }
pub fn str3_let_mut_it_a_char_indices_it_8766(_n: i32) -> usize { let a = String::from(" Hello, wörld: a=1; b = 22 "); let a = &a; { let mut it = a.char_indices(); it.next(); it.next(); it.as_str().len() } }
pub fn str3_match_a_chars_next_some_a_z__8776(_n: i32) -> i32 { let a = String::from(" Hello, wörld: a=1; b = 22 "); let a = &a; match a.chars().next() { Some('a'..='z') => 1, Some(' ' | '\t') => 2, Some(_) => 3, None => 4 } }
pub fn str1_path_new_a_components_count_8786(a: &String) -> usize { Path::new(&a[..]).components().count() }
pub fn strm_a_push_str_2_to_string_in_8796(h: &mut Holder<String>) { let a = &mut h.x; a.push_str(&2.to_string()); }
pub fn strm_a_remove_0_8806(a: &mut String) -> char { a.remove(0) }
pub fn strm_a_retain_c_c_l_here_8816(_n: i32) -> ((), String) { let mut s = " Hello, wörld: a=1; b = 22 ".to_string(); let a = &mut s; let r = { a.retain(|c| c != 'l'); }; (r, s) }
pub fn strm_a_extend_a_b_in_8826(h: &mut Holder<String>) { let a = &mut h.x; a.extend(['a', 'b']); }
pub fn strm_a_reserve_3_8836(a: &mut String) { a.reserve(3); }
pub fn strm_a_string_new_here_8846(_n: i32) -> ((), String) { let mut s = " Hello, wörld: a=1; b = 22 ".to_string(); let a = &mut s; let r = { *a = String::new(); }; (r, s) }
pub fn strm_use_std_fmt_write_write_a_02_8857(a: &mut String) { { use std::fmt::Write; write!(a, "{}-{:02}", 1, 2).unwrap(); } }
pub fn strm_while_a_ends_with_a_pop_here_8867(_n: i32) -> ((), String) { let mut s = " Hello, wörld: a=1; b = 22 ".to_string(); let a = &mut s; let r = { while a.ends_with(' ') { a.pop(); } }; (r, s) }
pub fn strm_let_n_a_len_a_push_n_in_8877(h: &mut Holder<String>) -> usize { let a = &mut h.x; { let n = a.len(); a.push('!'); n } }
pub fn stro_std_str_from_utf8_a_as_bytes_8887(a: String) -> usize { std::str::from_utf8(a.as_bytes()).map(|s| s.len()).unwrap() }
pub fn stro_cow_static_str_owned_a_8897(a: String) -> Cow<'static, str> { Cow::<'static, str>::Owned(a) }
pub fn num_a_parse_i64_unwrap_8907(a: &str) -> i64 { a.parse::<i64>().unwrap() }
pub fn num_let_n_i8_a_parse_map_err___n_8917(a: &str) -> Result<i8, String> { { let n: i8 = a.parse().map_err(|_| "no".to_string())?; Ok(n) } }
pub fn char_a_is_numeric_8927(a: char) -> bool { a.is_numeric() }
pub fn char_a_is_control_8937(a: char) -> bool { a.is_control() }
pub fn char_a_is_ascii_alphanumeric_8947(a: char) -> bool { a.is_ascii_alphanumeric() }
pub fn char_a_is_ascii_graphic_8957(a: char) -> bool { a.is_ascii_graphic() }
pub fn char_a_to_ascii_lowercase_8967(a: char) -> char { a.to_ascii_lowercase() }
pub fn char_a_eq_ignore_ascii_case_f_8977(a: char) -> bool { a.eq_ignore_ascii_case(&'F') }
pub fn char_a_to_string_8987(a: char) -> String { a.to_string() }
pub fn char_char_from_digit_7_10_8997(a: char) -> Option<char> { char::from_digit(7, 10) }
pub fn char_match_a_a_e_1_0_9_2_c_if_c_i_9007(a: char) -> i32 { match a { 'a' | 'e' => 1, '0'..='9' => 2, c if c.is_uppercase() => 3, _ => 4 } }
pub fn char_format_a_a_a_3_9017(a: char) -> String { format!("{a}{a:?}{a:>3}") }
pub fn int_i32_a_b_9027(a: i32, b: i32) -> i32 { a + b }
pub fn int_u16_a_b_9037(a: u16, b: u16) -> u16 { a * b }
pub fn int_u32_a_as_i64_9047(a: u32, b: u32) -> i64 { -(a as i64) }
pub fn int_usize_a_b_9057(a: usize, b: usize) -> usize { a & b }
pub fn int_i32_a_2_9067(a: i32, b: i32) -> i32 { a << 2 }
pub fn int_u16_a_pow_2_9077(a: u16, b: u16) -> u16 { a.pow(2) }
pub fn int_u32_a_max_b_9087(a: u32, b: u32) -> u32 { a.max(b) }
pub fn int_usize_a_checked_add_b_9097(a: usize, b: usize) -> Option<usize> { a.checked_add(b) }
pub fn int_i32_a_checked_div_0_9107(a: i32, b: i32) -> Option<i32> { a.checked_div(0) }
pub fn int_u16_a_checked_pow_9_9117(a: u16, b: u16) -> Option<u16> { a.checked_pow(9) }
pub fn int_u32_a_saturating_mul_b_9127(a: u32, b: u32) -> u32 { a.saturating_mul(b) }
pub fn int_usize_a_wrapping_sub_n_max_9137(a: usize, b: usize) -> usize { a.wrapping_sub(usize::MAX) }
pub fn int_i32_a_wrapping_shl_3_9147(a: i32, b: i32) -> i32 { a.wrapping_shl(3) }
pub fn int_u16_a_overflowing_sub_b_9157(a: u16, b: u16) -> (u16, bool) { a.overflowing_sub(b) }
pub fn int_u32_a_div_euclid_b_9167(a: u32, b: u32) -> u32 { a.div_euclid(b) }
pub fn int_usize_a_count_zeros_9177(a: usize, b: usize) -> u32 { a.count_zeros() }
pub fn int_i32_a_rotate_left_3_9187(a: i32, b: i32) -> i32 { a.rotate_left(3) }
pub fn int_u16_a_swap_bytes_9197(a: u16, b: u16) -> u16 { a.swap_bytes() }
pub fn int_u32_a_ilog2_9207(a: u32, b: u32) -> u32 { a.ilog2() }
pub fn int_usize_a_to_le_bytes_0_9217(a: usize, b: usize) -> u8 { a.to_le_bytes()[0] }
pub fn int_i32_a_cmp_b_9227(a: i32, b: i32) -> Ordering { a.cmp(&b) }
pub fn int_u16_a_b_9237(a: u16, b: u16) -> bool { a == b }
pub fn int_u32_n_max_a_9247(a: u32, b: u32) -> u32 { u32::MAX - a }
pub fn int_usize_n_bits_9257(a: usize, b: usize) -> u32 { usize::BITS }
pub fn int_i32_a_as_i8_9267(a: i32, b: i32) -> i8 { a as i8 }
pub fn int_u16_a_as_usize_9277(a: u16, b: u16) -> usize { a as usize }
pub fn int_u32_a_as_i64_as_u32_9287(a: u32, b: u32) -> u32 { a as i64 as u32 }
pub fn int_usize_i8_try_from_a_as_i64_200_is__9297(a: usize, b: usize) -> bool { i8::try_from(a as i64 + 200).is_err() }
pub fn int_i32_let_n_result_u16___a_as_i64__9307(a: i32, b: i32) -> bool { { let n: Result<u16, _> = (a as i64 * 99999).try_into(); n.is_err() } }
pub fn int_u16_u128_from_a_as_u64_2_9317(a: u16, b: u16) -> u128 { u128::from(a as u64) * 2 }
pub fn int_u32_1_b_product_n_9327(a: u32, b: u32) -> u32 { (1..=b).product::<u32>() }
pub fn int_usize_0_a_step_by_2_count_9337(a: usize, b: usize) -> usize { (0..a).step_by(2).count() }
pub fn int_i32_0_a_filter_x_x_2_0_max_9347(a: i32, b: i32) -> Option<i32> { (0..a).filter(|x| x % 2 == 0).max() }
pub fn int_u16_0_b_flat_map_x_0_x_map_move__9357(a: u16, b: u16) -> usize { (0..b).flat_map(|x| (0..x).map(move |y| (x, y))).count() }
pub fn int_u32_0_a_chain_5_7_fold_0_x_y_x_y_9367(a: u32, b: u32) -> u32 { (0..a).chain(5..7).fold(0, |x, y| x + y) }
pub fn int_usize_let_mut_n_a_let_mut_k_0_whil_9377(a: usize, b: usize) -> i32 { { let mut n = a; let mut k = 0; while n > 1 { n /= 2; k += 1; } k } }
pub fn int_i32_let_mut_x_a_x_1_x_1_x_7_x_2__9387(a: i32, b: i32) -> i32 { { let mut x = a; x <<= 1; x |= 1; x &= 7; x ^= 2; x >>= 1; x } }
pub fn int_u16_o_loop_for_i_in_0_a_if_i_i_a_9397(a: u16, b: u16) -> u16 { { 'o: loop { for i in 0..a { if i * i > a { break 'o i; } } break a; } } }
pub fn int_u32_a_b_iter_sum_n_9407(a: u32, b: u32) -> u32 { [a, b].iter().sum::<u32>() }
pub fn int_usize_a_3_9417(a: usize, b: usize) -> [usize; 3] { [a; 3] }
pub fn int_i32_format_a_04_a_5_a_5_a_5_a_9427(a: i32, b: i32) -> String { format!("{a:04}|{a:>5}|{a:<5}|{a:^5}|{a:+}") }
pub fn int_u16_format_width_1_2_a_5_b_width_9437(a: u16, b: u16) -> String { format!("{:width$}|{:>1$}|{2:?}", a, 5, b, width = 6) }
pub fn int_u32_a_b_b_a_9447(a: u32, b: u32) -> bool { (a, b) < (b, a) }
pub fn int_usize_let_mut_c_0_let_mut_f_c_1_c__9457(a: usize, b: usize) -> i32 { { let mut c = 0; let mut f = || { c += 1; c }; f(); f(); c } }
pub fn int_i32_std_iter_successors_some_a_x_9467(a: i32, b: i32) -> Vec<i32> { std::iter::successors(Some(a), |x| if *x > 1 { Some(x / 2) } else { None }).collect::<Vec<_>>() }
pub fn int_u16_let_mut_i_0_std_iter_from_fn_9477(a: u16, b: u16) -> i32 { { let mut i = 0; std::iter::from_fn(|| { i += 1; if i < 4 { Some(i) } else { None } }).sum::<i32>() } }
pub fn sint_i32_a_is_negative_9487(a: i32) -> bool { a.is_negative() }
pub fn sint_i8_a_unsigned_abs_9497(a: i8) -> u8 { a.unsigned_abs() }
pub fn sint_i32_a_wrapping_abs_9507(a: i32) -> i32 { a.wrapping_abs() }
pub fn sint_i8_a_2_9517(a: i8) -> i8 { a / 2 }
pub fn sint_i32_a_as_un_9527(a: i32) -> u32 { a as u32 }
pub fn sint_i16_a_as_f64_9538(a: i16) -> f64 { a as f64 }
pub fn uint_u8_a_next_power_of_two_9548(a: u8) -> u8 { a.next_power_of_two() }
pub fn uint_u64_a_div_ceil_3_9558(a: u64) -> u64 { a.div_ceil(3) }
pub fn intm_i32_if_a_3_a_0_9569(a: &mut i32) { if *a > 3 { *a = 0; } }
pub fn intm_u8_if_a_3_a_0_9580(a: &mut u8) { if *a > 3 { *a = 0; } }
pub fn intm_u64_std_mem_swap_a_mut_9_9590(a: &mut u64) { std::mem::swap(a, &mut 9); }
pub fn intm_usize_std_mem_swap_a_mut_9_9601(a: &mut usize) { std::mem::swap(a, &mut 9); }
pub fn intm_i64_a_1_a_9611(a: &mut i64) -> i64 { { *a += 1; *a } }
pub fn big_i128_a_a_9621(a: i128) -> i128 { a * a }
pub fn big_i128_a_as_u64_9631(a: i128) -> u64 { a as u64 }
pub fn big_i128_a_as_f64_9641(a: i128) -> f64 { a as f64 }
pub fn big_i128_some_a_9651(a: i128) -> Option<i128> { Some(a) }
pub fn float_f32_a_b_9661(a: f32, b: f32) -> f32 { a % b }
pub fn float_f32_a_powi_3_9671(a: f32, b: f32) -> f32 { a.powi(3) }
pub fn float_f32_a_log2_9681(a: f32, b: f32) -> f32 { a.log2() }
pub fn float_f32_a_atan2_b_9691(a: f32, b: f32) -> f32 { a.atan2(b) }
pub fn float_f32_a_round_9701(a: f32, b: f32) -> f32 { a.round() }
pub fn float_f32_a_recip_9711(a: f32, b: f32) -> f32 { a.recip() }
pub fn float_f32_a_max_b_9721(a: f32, b: f32) -> f32 { a.max(b) }
pub fn float_f32_a_is_finite_9731(a: f32, b: f32) -> bool { a.is_finite() }
pub fn float_f32_a_to_bits_9741(a: f32, b: f32) -> u32 { a.to_bits() }
pub fn float_f32_a_as_i64_as_n_9751(a: f32, b: f32) -> f32 { a as i64 as f32 }
pub fn float_f32_a_0_0_is_infinite_9761(a: f32, b: f32) -> bool { (a / 0.0).is_infinite() }
pub fn float_f32_n_from_2u8_a_9771(a: f32, b: f32) -> f32 { f32::from(2u8) + a }
pub fn float_f32_a_b_iter_cloned_fold_n_neg_i_9781(a: f32, b: f32) -> f32 { [a, b].iter().cloned().fold(f32::NEG_INFINITY, f32::max) }
pub fn float_f32_let_mut_v_vec_a_b_1_0_v_sort_9791(a: f32, b: f32) -> Vec<f32> { { let mut v = vec![a, b, 1.0]; v.sort_by(|x, y| y.total_cmp(x)); v } }
pub fn dur_a_duration_from_millis_1_9801(a: Duration) -> Duration { a - Duration::from_millis(1) }
pub fn dur_a_is_zero_9811(a: Duration) -> bool { a.is_zero() }
pub fn pathb_a_parent_9821<'a>(a: &'a PathBuf) -> Option<&'a Path> { a.parent() }
pub fn pathb_a_extension_and_then_e_e_to__9831<'a>(a: &'a PathBuf) -> Option<&'a str> { a.extension().and_then(|e| e.to_str()) }
pub fn pathb_a_to_str_9841<'a>(a: &'a PathBuf) -> Option<&'a str> { a.to_str() }
pub fn pathb_a_is_absolute_9851(a: &PathBuf) -> bool { a.is_absolute() }
pub fn pathb_a_ancestors_count_9861(a: &PathBuf) -> usize { a.ancestors().count() }
pub fn pathm_a_a_join_q_9872(a: &mut PathBuf) { *a = a.join("q"); }
pub fn own_s_s_1_9882<'a>(s: &'a Own) -> &'a str { &s.s[1..] }
pub fn own_box_new_s_clone_9892(s: &Own) -> Box<Own> { Box::new(s.clone()) }
pub fn own_s_s_clear_9902(s: &mut Own) { s.s.clear(); }
pub fn own_let_t_mut_s_t_n_5_t_s_push_s_9912(s: &mut Own) -> usize { { let t = &mut *s; t.n = 5; t.s.push_str("t"); t.len() } }
pub fn own_let_r_rc_new_s_let_q_rc_clon_9922(s: Own) -> i64 { { let r = Rc::new(s); let q = Rc::clone(&r); q.n + r.n } }
pub fn own_matches_k_kind_one_kind_two_9932(k: &Kind) -> bool { matches!(k, Kind::One | Kind::Two(_)) }
pub fn own_std_mem_replace_mut_k_kind_o_9942(k: &mut Kind) -> Kind { std::mem::replace(&mut *k, Kind::One) }
pub fn hold_h_x_s_len_9952(h: &Holder<Own>) -> usize { h.x.s.len() }
pub fn holdm_std_mem_swap_mut_h_x_s_mut_h_9963(h: &mut Holder<Own>) { std::mem::swap(&mut h.x.s, &mut h.name); }
pub fn fun_f_own_new_1_x_9973(f: impl FnOnce(Own) -> String) -> String { f(Own::new(1, "x")) }
pub fn fun_0_n_map_x_x_2_9983(n: i32) -> impl Iterator<Item = i32> { (0..n).map(|x| x * 2) }
pub fn arcvec_string_a_iter_map_x_k_sum_i64_in_9993(h: &Holder<Arc<Vec<String>>>) -> i64 { h.x.iter().map(|x| x.len() as i64).sum::<i64>() }
pub fn arcvec_tup_a_last_is_some_in_10003(h: &Holder<Arc<Vec<(i32, String)>>>) -> bool { h.x.last().is_some() }
pub fn arcvec_own_let_mut_n_0_for_x_in_a_iter__here_10013(_n: i32) -> (i64, Arc<Vec<Own>>) { #[allow(unused_mut)] let mut a: Arc<Vec<Own>> = Arc::new(vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b")]); let r = { { let mut n = 0; for x in a.iter() { n = n * 2 + x.n; } n } }; (r, a) }
pub fn arcvec_char_a_iter_cloned_collect_vecdeq_in_10023(h: &Holder<Arc<Vec<char>>>) -> VecDeque<char> { h.x.iter().cloned().collect::<VecDeque<_>>() }
pub fn rcvec_f64_a_len_10033(a: &Rc<Vec<f64>>) -> usize { a.len() }
pub fn rcvec_string_a_first_10043<'a>(a: &'a Rc<Vec<String>>) -> Option<&'a String> { a.first() }
pub fn rcvec_pair_a_2_iter_map_x_k_collect_vec_10053(a: &Rc<Vec<Pair>>) -> Vec<i64> { a[..2].iter().map(|x| x.0 as i64).collect::<Vec<_>>() }
pub fn rcvec_text_a_to_vec_10063(a: &Rc<Vec<&'static str>>) -> Vec<&'static str> { a.to_vec() }
pub fn rcvec_odd_a_iter_max_10073<'a>(a: &'a Rc<Vec<Odd>>) -> Option<&'a Odd> { a.iter().max() }
pub fn boxvec_text_a_iter_map_x_k_sum_i64_in_10083(h: &Holder<Box<Vec<&'static str>>>) -> i64 { h.x.iter().map(|x| x.len() as i64).sum::<i64>() }
pub fn boxvec_boxed_a_last_is_some_in_10093(h: &Holder<Box<Vec<Box<Own>>>>) -> bool { h.x.last().is_some() }
pub fn boxvec_kind_let_mut_n_0_for_x_in_a_iter__here_10103(_n: i32) -> (i64, Box<Vec<Kind>>) { #[allow(unused_mut)] let mut a: Box<Vec<Kind>> = Box::new(vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }]); let r = { { let mut n = 0; for x in a.iter() { n = n * 2 + x.size(); } n } }; (r, a) }
pub fn boxvec_opt_a_iter_cloned_collect_vecdeq_in_10113(h: &Holder<Box<Vec<Option<String>>>>) -> VecDeque<Option<String>> { h.x.iter().cloned().collect::<VecDeque<_>>() }
pub fn arcvec_boxed_let_mut_b_a_clone_b_reverse__10123(a: &Arc<Vec<Box<Own>>>) -> (Vec<Box<Own>>, usize) { { let mut b = (**a).clone(); b.reverse(); (b, a.len()) } }
pub fn arcvec_i32_let_mut_b_a_clone_b_push_1_b_here_10133(_n: i32) -> ((Vec<i32>, usize), Arc<Vec<i32>>) { let mut v: Arc<Vec<i32>> = Arc::new(vec![3, 1, 2]); let r = { let a = &v; { let mut b = (**a).clone(); b.push(1); b.swap(0, 2); (b, a.len()) } }; (r, v) }
pub fn arcvec_f64_let_mut_b_a_to_vec_b_truncat_here_10143(_n: i32) -> ((Vec<f64>, usize), Arc<Vec<f64>>) { #[allow(unused_mut)] let mut a: Arc<Vec<f64>> = Arc::new(vec![3.5, 1.0, 2.25]); let r = { { let mut b = a.to_vec(); b.truncate(1); (b, a.len()) } }; (r, a) }
pub fn arcvec_opt_let_b_a_b_len_10153(a: &Arc<Vec<Option<String>>>) -> usize { { let b = &**a; b.len() } }
pub fn rcvec_text_let_mut_b_a_clone_b_reverse__10165(a: &Rc<Vec<&'static str>>) -> (Vec<&'static str>, usize) { { let mut b = (**a).clone(); b.reverse(); (b, a.len()) } }
pub fn rcvec_odd_let_mut_b_a_clone_b_push_1_b_here_10175(_n: i32) -> ((Vec<Odd>, usize), Rc<Vec<Odd>>) { let mut v: Rc<Vec<Odd>> = Rc::new(vec![Odd(3), Odd(-1), Odd(2)]); let r = { let a = &v; { let mut b = (**a).clone(); b.push(Odd(-1)); b.swap(0, 2); (b, a.len()) } }; (r, v) }
pub fn rcvec_boxed_let_mut_b_a_to_vec_b_truncat_here_10185(_n: i32) -> ((Vec<Box<Own>>, usize), Rc<Vec<Box<Own>>>) { #[allow(unused_mut)] let mut a: Rc<Vec<Box<Own>>> = Rc::new(vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b"))]); let r = { { let mut b = a.to_vec(); b.truncate(1); (b, a.len()) } }; (r, a) }
pub fn rcvec_kind_let_b_a_b_len_10195(a: &Rc<Vec<Kind>>) -> usize { { let b = &**a; b.len() } }
pub fn boxvec_i32_let_mut_b_a_clone_b_reverse__10207(a: &Box<Vec<i32>>) -> (Vec<i32>, usize) { { let mut b = (**a).clone(); b.reverse(); (b, a.len()) } }
pub fn boxvec_f64_let_mut_b_a_clone_b_push_1_b_here_10217(_n: i32) -> ((Vec<f64>, usize), Box<Vec<f64>>) { let mut v: Box<Vec<f64>> = Box::new(vec![3.5, 1.0, 2.25]); let r = { let a = &v; { let mut b = (**a).clone(); b.push(1.0); b.swap(0, 2); (b, a.len()) } }; (r, v) }
pub fn boxvec_own_let_mut_b_a_to_vec_b_truncat_10227(a: &Box<Vec<Own>>) -> (Vec<Own>, usize) { { let mut b = a.to_vec(); b.truncate(1); (b, a.len()) } }
pub fn boxvec_i32_let_b_a_b_len_here_10237(_n: i32) -> (usize, Box<Vec<i32>>) { let mut v: Box<Vec<i32>> = Box::new(vec![3, 1, 2]); let r = { let a = &v; { let b = &**a; b.len() } }; (r, v) }
pub fn arcvec_odd_arc_make_mut_a_push_1_in_10249(h: &mut Holder<Arc<Vec<Odd>>>) { Arc::make_mut((&mut h.x)).push(Odd(-1)); }
pub fn arcvec_pair_arc_get_mut_a_map_v_v_pop_fl_in_10259(h: &mut Holder<Arc<Vec<Pair>>>) -> Option<Pair> { Arc::get_mut((&mut h.x)).map(|v| v.pop()).flatten() }
pub fn rcvec_list_rc_make_mut_a_reverse_10269(a: &mut Rc<Vec<Vec<i32>>>) { Rc::make_mut(a).reverse(); }
pub fn rcvec_dur_let_b_a_clone_rc_make_mut_a__here_10279(_n: i32) -> (usize, Rc<Vec<Duration>>) { let mut v: Rc<Vec<Duration>> = Rc::new(vec![Duration::from_millis(3), Duration::from_millis(1), Duration::from_millis(2)]); let r = { let a = &mut v; { let b = a.clone(); Rc::make_mut(a).push(Duration::from_millis(3)); b.len() } }; (r, v) }
pub fn boxvec_text_a_reverse_here_10289(_n: i32) -> ((), Box<Vec<&'static str>>) { #[allow(unused_mut)] let mut a: Box<Vec<&'static str>> = Box::new(vec!["cc", "a", "bé"]); let r = { a.reverse(); }; (r, a) }
pub fn boxvec_opt_a_pop_10299(a: &mut Box<Vec<Option<String>>>) -> Option<Option<String>> { a.pop() }
pub fn boxvec_own_a_iter_mut_for_each_x_x_1_10309(a: &mut Box<Vec<Own>>) { a.iter_mut().for_each(|x| *x = Own::new(1, "a")); }
pub fn boxvec_pair_a_vec_2_in_10319(h: &mut Holder<Box<Vec<Pair>>>) { **(&mut h.x) = vec![Pair(2, 2)]; }
pub fn boxvec_i32_std_mem_take_mut_a_in_10329(h: &mut Holder<Box<Vec<i32>>>) -> Vec<i32> { std::mem::take(&mut **(&mut h.x)) }
pub fn arcvec_tup_arc_try_unwrap_a_unwrap_10339(a: Arc<Vec<(i32, String)>>) -> Vec<(i32, String)> { Arc::try_unwrap(a).unwrap() }
pub fn arcvec_u64_arc_unwrap_or_clone_a_10349(a: Arc<Vec<u64>>) -> Vec<u64> { Arc::unwrap_or_clone(a) }
pub fn cellvec_own_a_borrow_iter_map_x_k_sum_i6_here_10359(_n: i32) -> (i64, RefCell<Vec<Own>>) { #[allow(unused_mut)] let mut a: RefCell<Vec<Own>> = RefCell::new(vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b")]); let r = { a.borrow().iter().map(|x| x.n).sum::<i64>() }; (r, a) }
pub fn cellvec_pair_a_borrow_iter_cloned_collect_10369(a: &RefCell<Vec<Pair>>) -> Vec<Pair> { a.borrow().iter().cloned().collect::<Vec<_>>() }
pub fn cellvec_f64_a_borrow_mut_push_1_10379(a: &RefCell<Vec<f64>>) { a.borrow_mut().push(1.0); }
pub fn cellvec_i32_a_borrow_mut_clear_10389(a: &RefCell<Vec<i32>>) { a.borrow_mut().clear(); }
pub fn cellvec_f64_a_borrow_mut_extend_0_1_10399(a: &RefCell<Vec<f64>>) { a.borrow_mut().extend([3.5, 1.0]); }
pub fn cellvec_i32_a_borrow_mut_sort_by_key_x_k_10409(a: &RefCell<Vec<i32>>) { a.borrow_mut().sort_by_key(|x| *x as i64); }
pub fn cellvec_f64_for_x_in_a_borrow_mut_iter_m_10419(a: &RefCell<Vec<f64>>) { for x in a.borrow_mut().iter_mut() { *x = 2.25; } }
pub fn cellvec_i32_let_mut_g_a_borrow_mut_g_pus_10429(a: &RefCell<Vec<i32>>) -> usize { { { let mut g = a.borrow_mut(); g.push(1); } let n = a.borrow().len(); n } }
pub fn cellvec_f64_std_mem_replace_mut_a_borrow_10439(a: &RefCell<Vec<f64>>) -> usize { std::mem::replace(&mut *a.borrow_mut(), vec![1.0]).len() }
pub fn mutexvec_opt_a_lock_unwrap_len_10449(a: &Mutex<Vec<Option<String>>>) -> usize { a.lock().unwrap().len() }
pub fn mutexvec_list_a_lock_unwrap_1_clone_10459(a: &Mutex<Vec<Vec<i32>>>) -> Vec<i32> { a.lock().unwrap()[1].clone() }
pub fn mutexvec_i32_a_lock_unwrap_first_cloned_10469(a: &Mutex<Vec<i32>>) -> Option<i32> { a.lock().unwrap().first().cloned() }
pub fn mutexvec_f64_a_lock_unwrap_pop_10479(a: &Mutex<Vec<f64>>) -> Option<f64> { a.lock().unwrap().pop() }
pub fn mutexvec_i32_a_lock_unwrap_retain_x_p_10489(a: &Mutex<Vec<i32>>) { a.lock().unwrap().retain(|x| *x > 1); }
pub fn mutexvec_f64_a_lock_unwrap_insert_0_2_10499(a: &Mutex<Vec<f64>>) { a.lock().unwrap().insert(0, 2.25); }
pub fn mutexvec_i32_if_let_some_x_a_lock_unwrap__10509(a: &Mutex<Vec<i32>>) { if let Some(x) = a.lock().unwrap().first_mut() { *x = 1; } }
pub fn mutexvec_f64_let_g_a_lock_unwrap_let_mut__10519(a: &Mutex<Vec<f64>>) -> i64 { { let g = a.lock().unwrap(); let mut n = 0; for x in g.iter() { n += *x as i64; } n } }
pub fn mutexvec_i32_std_mem_take_mut_a_lock_unwr_here_10530(_n: i32) -> (Vec<i32>, Mutex<Vec<i32>>) { let mut v: Mutex<Vec<i32>> = Mutex::new(vec![3, 1, 2]); let r = { let a = &v; std::mem::take(&mut *a.lock().unwrap()) }; (r, v) }
pub fn mutexvec_f64_a_lock_unwrap_vec_2_in_10540(h: &Holder<Mutex<Vec<f64>>>) { *h.x.lock().unwrap() = vec![2.25]; }
pub fn rcellvec_opt_a_borrow_iter_map_x_k_sum_i6_here_10550(_n: i32) -> (i64, Rc<RefCell<Vec<Option<String>>>>) { #[allow(unused_mut)] let mut a: Rc<RefCell<Vec<Option<String>>>> = Rc::new(RefCell::new(vec![Some("c".to_string()), None, Some("b".to_string())])); let r = { a.borrow().iter().map(|x| x.iter().count() as i64).sum::<i64>() }; (r, a) }
pub fn rcellvec_bool_a_borrow_clone_in_10560(h: &Holder<Rc<RefCell<Vec<bool>>>>) -> Vec<bool> { h.x.borrow().clone() }
pub fn rcellvec_string_a_borrow_mut_push_1_10570(a: &Rc<RefCell<Vec<String>>>) { a.borrow_mut().push("a".to_string()); }
pub fn rcellvec_pair_a_borrow_mut_clear_10580(a: &Rc<RefCell<Vec<Pair>>>) { a.borrow_mut().clear(); }
pub fn rcellvec_string_a_borrow_mut_extend_0_1_10590(a: &Rc<RefCell<Vec<String>>>) { a.borrow_mut().extend(["cc".to_string(), "a".to_string()]); }
pub fn rcellvec_pair_a_borrow_mut_sort_by_key_x_k_10600(a: &Rc<RefCell<Vec<Pair>>>) { a.borrow_mut().sort_by_key(|x| x.0 as i64); }
pub fn rcellvec_string_for_x_in_a_borrow_mut_iter_m_10610(a: &Rc<RefCell<Vec<String>>>) { for x in a.borrow_mut().iter_mut() { *x = "bé".to_string(); } }
pub fn rcellvec_pair_let_mut_g_a_borrow_mut_g_pus_10620(a: &Rc<RefCell<Vec<Pair>>>) -> usize { { { let mut g = a.borrow_mut(); g.push(Pair(1, 2)); } let n = a.borrow().len(); n } }
pub fn rcellvec_string_std_mem_replace_mut_a_borrow_10630(a: &Rc<RefCell<Vec<String>>>) -> usize { std::mem::replace(&mut *a.borrow_mut(), vec!["a".to_string()]).len() }
pub fn arcmutexvec_kind_a_lock_unwrap_len_10640(a: &Arc<Mutex<Vec<Kind>>>) -> usize { a.lock().unwrap().len() }
pub fn arcmutexvec_kind_a_lock_unwrap_1_clone_10650(a: &Arc<Mutex<Vec<Kind>>>) -> Kind { a.lock().unwrap()[1].clone() }
pub fn arcmutexvec_boxed_a_lock_unwrap_first_cloned_10660(a: &Arc<Mutex<Vec<Box<Own>>>>) -> Option<Box<Own>> { a.lock().unwrap().first().cloned() }
pub fn arcmutexvec_string_a_lock_unwrap_pop_10670(a: &Arc<Mutex<Vec<String>>>) -> Option<String> { a.lock().unwrap().pop() }
pub fn arcmutexvec_pair_a_lock_unwrap_retain_x_p_10680(a: &Arc<Mutex<Vec<Pair>>>) { a.lock().unwrap().retain(|x| x.0 > 1); }
pub fn arcmutexvec_string_a_lock_unwrap_insert_0_2_10690(a: &Arc<Mutex<Vec<String>>>) { a.lock().unwrap().insert(0, "bé".to_string()); }
pub fn arcmutexvec_pair_if_let_some_x_a_lock_unwrap__10700(a: &Arc<Mutex<Vec<Pair>>>) { if let Some(x) = a.lock().unwrap().first_mut() { *x = Pair(1, 2); } }
pub fn arcmutexvec_string_let_g_a_lock_unwrap_let_mut__10710(a: &Arc<Mutex<Vec<String>>>) -> i64 { { let g = a.lock().unwrap(); let mut n = 0; for x in g.iter() { n += x.len() as i64; } n } }
pub fn arcmutexvec_pair_std_mem_take_mut_a_lock_unwr_10720(a: &Arc<Mutex<Vec<Pair>>>) -> Vec<Pair> { std::mem::take(&mut *a.lock().unwrap()) }
pub fn arcmutexvec_string_a_lock_unwrap_vec_2_10730(a: &Arc<Mutex<Vec<String>>>) { *a.lock().unwrap() = vec!["bé".to_string()]; }
pub fn rwvec_kind_a_read_unwrap_iter_map_x_k_s_10740(a: &std::sync::RwLock<Vec<Kind>>) -> i64 { a.read().unwrap().iter().map(|x| x.size()).sum::<i64>() }
pub fn rwvec_u8_a_read_unwrap_clone_10750(a: &std::sync::RwLock<Vec<u8>>) -> Vec<u8> { a.read().unwrap().clone() }
pub fn rwvec_pair_a_write_unwrap_push_1_10760(a: &std::sync::RwLock<Vec<Pair>>) { a.write().unwrap().push(Pair(1, 2)); }
pub fn rwvec_string_a_write_unwrap_0_1_10770(a: &std::sync::RwLock<Vec<String>>) { a.write().unwrap()[0] = "a".to_string(); }
pub fn rwvec_pair_a_write_unwrap_extend_0_1_10780(a: &std::sync::RwLock<Vec<Pair>>) { a.write().unwrap().extend([Pair(3, 1), Pair(1, 2)]); }
pub fn rwvec_string_a_write_unwrap_drain_count_10790(a: &std::sync::RwLock<Vec<String>>) -> usize { a.write().unwrap().drain(..).count() }
pub fn rwvec_pair_for_x_in_a_write_unwrap_iter_10800(a: &std::sync::RwLock<Vec<Pair>>) { for x in a.write().unwrap().iter_mut() { *x = Pair(2, 2); } }
pub fn rwvec_string_let_mut_g_a_write_unwrap_g_p_10810(a: &std::sync::RwLock<Vec<String>>) -> usize { { let mut g = a.write().unwrap(); g.push("a".to_string()); g.reverse(); g.len() } }
pub fn rwvec_pair_std_mem_replace_mut_a_write__10820(a: &std::sync::RwLock<Vec<Pair>>) -> usize { std::mem::replace(&mut *a.write().unwrap(), vec![Pair(1, 2)]).len() }
pub fn rwvec_char_a_write_unwrap_sort_10830(a: &std::sync::RwLock<Vec<char>>) { a.write().unwrap().sort(); }
pub fn rcellvec_text_rc_strong_count_a_here_10840(_n: i32) -> (usize, Rc<RefCell<Vec<&'static str>>>) { let mut v: Rc<RefCell<Vec<&'static str>>> = Rc::new(RefCell::new(vec!["cc", "a", "bé"])); let r = { let a = &v; Rc::strong_count(a) }; (r, v) }
pub fn arcmutexvec_opt_let_b_arc_clone_a_let_h_move_here_10851(_n: i32) -> (usize, Arc<Mutex<Vec<Option<String>>>>) { let mut v: Arc<Mutex<Vec<Option<String>>>> = Arc::new(Mutex::new(vec![Some("c".to_string()), None])); let r = { let a = &v; { let b = Arc::clone(a); let h = move || b.lock().unwrap().push(None); h(); let n = a.lock().unwrap().len(); n } }; (r, v) }
pub fn optvec_text_a_as_ref_map_or_0_vec_len_10862(a: &Option<Vec<&'static str>>) -> usize { a.as_ref().map_or(0, Vec::len) }
pub fn optvec_tup_a_as_deref_map_v_v_len_here_10872(_n: i32) -> (Option<usize>, Option<Vec<(i32, String)>>) { #[allow(unused_mut)] let mut a: Option<Vec<(i32, String)>> = Some(vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string())]); let r = { a.as_deref().map(|v| v.len()) }; (r, a) }
pub fn optvec_own_a_as_ref_and_then_v_v_first_10882<'a>(a: &'a Option<Vec<Own>>) -> Option<&'a Own> { a.as_ref().and_then(|v| v.first()) }
pub fn optvec_pair_if_let_some_v_a_v_iter_map_x_in_10892(h: &Holder<Option<Vec<Pair>>>) -> i64 { if let Some(v) = (&h.x) { v.iter().map(|x| x.0 as i64).sum() } else { 0 } }
pub fn optvec_string_a_clone_unwrap_or_default_10902(a: &Option<Vec<String>>) -> Vec<String> { a.clone().unwrap_or_default() }
pub fn optvec_own_if_let_some_v_a_v_push_1_in_10912(h: &mut Holder<Option<Vec<Own>>>) { if let Some(v) = (&mut h.x) { v.push(Own::new(1, "a")); } }
pub fn optvec_tup_a_get_or_insert_with_vec_new_in_10923(h: &mut Holder<Option<Vec<(i32, String)>>>) { h.x.get_or_insert_with(Vec::new).push((1, "a".to_string())); }
pub fn optvec_string_if_let_some_v_a_as_mut_v_ret_in_10933(h: &mut Holder<Option<Vec<String>>>) { if let Some(v) = h.x.as_mut() { v.retain(|x| x.len() > 1); } }
pub fn optvec_pair_a_take_map_v_v_len_10943(a: &mut Option<Vec<Pair>>) -> Option<usize> { a.take().map(|v| v.len()) }
pub fn optvec_i32_a_as_mut_map_v_std_mem_take__here_10953(_n: i32) -> (Option<Vec<i32>>, Option<Vec<i32>>) { #[allow(unused_mut)] let mut a: Option<Vec<i32>> = Some(vec![3, 1, 2]); let r = { a.as_mut().map(|v| std::mem::take(v)) }; (r, a) }
pub fn optvec_f64_match_a_some_v_v_clear_none_10963(a: &mut Option<Vec<f64>>) { match a { Some(v) => v.clear(), None => {} } }
pub fn optvec_i32_a_into_iter_flatten_collect__10973(a: Option<Vec<i32>>) -> Vec<i32> { a.into_iter().flatten().collect::<Vec<_>>() }
pub fn optvec_pair_a_and_then_v_v_into_iter_nex_here_10983(_n: i32) -> Option<Pair> { #[allow(unused_mut)] let mut a: Option<Vec<Pair>> = Some(vec![Pair(3, 1), Pair(1, 2), Pair(2, 2)]); a.and_then(|v| v.into_iter().next()) }
pub fn okvec_own_a_as_ref_map_v_v_len_unwrap__here_10993(_n: i32) -> (usize, Result<Vec<Own>, String>) { #[allow(unused_mut)] let mut a: Result<Vec<Own>, String> = Ok(vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b")]); let r = { a.as_ref().map(|v| v.len()).unwrap_or(0) }; (r, a) }
pub fn okvec_tup_a_iter_flatten_count_11003(a: &Result<Vec<(i32, String)>, String>) -> usize { a.iter().flatten().count() }
pub fn okvec_string_if_let_ok_v_a_v_push_1_11013(a: &mut Result<Vec<String>, String>) { if let Ok(v) = a { v.push("a".to_string()); } }
pub fn okvec_f64_a_as_mut_map_v_v_pop_is_ok_in_11023(h: &mut Holder<Result<Vec<f64>, String>>) -> bool { h.x.as_mut().map(|v| v.pop()).is_ok() }
pub fn okvec_i32_let_mut_v_a_v_reverse_ok_v_here_11033(_n: i32) -> Result<Vec<i32>, String> { #[allow(unused_mut)] let mut a: Result<Vec<i32>, String> = Ok(vec![3, 1, 2]); { let mut v = a?; v.reverse(); Ok(v) } }
pub fn mapvec_tup_a_a_len_11043(a: &BTreeMap<String, Vec<(i32, String)>>) -> usize { a["a"].len() }
pub fn mapvec_string_a_get_a_map_v_v_len_here_11053(_n: i32) -> (Option<usize>, BTreeMap<String, Vec<String>>) { #[allow(unused_mut)] let mut a: BTreeMap<String, Vec<String>> = BTreeMap::from([("a".to_string(), vec!["cc".to_string(), "a".to_string()]), ("b".to_string(), vec![])]); let r = { a.get("a").map(|v| v.len()) }; (r, a) }
pub fn mapvec_pair_a_values_flatten_count_in_11063(h: &Holder<BTreeMap<String, Vec<Pair>>>) -> usize { h.x.values().flatten().count() }
pub fn mapvec_i32_a_values_map_v_v_len_max_in_11073(h: &Holder<BTreeMap<String, Vec<i32>>>) -> Option<usize> { h.x.values().map(|v| v.len()).max() }
pub fn mapvec_f64_a_values_flat_map_v_v_iter_m_11083(a: &BTreeMap<String, Vec<f64>>) -> i64 { a.values().flat_map(|v| v.iter()).map(|x| *x as i64).sum::<i64>() }
pub fn mapvec_boxed_let_mut_n_0_for_k_v_in_a_for_here_11093(_n: i32) -> (i64, BTreeMap<String, Vec<Box<Own>>>) { let mut v: BTreeMap<String, Vec<Box<Own>>> = BTreeMap::from([("a".to_string(), vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a"))]), ("b".to_string(), vec![])]); let r = { let a = &v; { let mut n = 0; for (k, v) in a { for x in v { n += k.len() as i64 * x.n; } } n } }; (r, v) }
pub fn mapvec_text_a_entry_a_to_string_or_defau_here_11103(_n: i32) -> ((), BTreeMap<String, Vec<&'static str>>) { #[allow(unused_mut)] let mut a: BTreeMap<String, Vec<&'static str>> = BTreeMap::from([("a".to_string(), vec!["cc", "a"]), ("b".to_string(), vec![])]); let r = { a.entry("a".to_string()).or_default().push("a"); }; (r, a) }
pub fn mapvec_opt_a_entry_c_to_string_or_inser_11113(a: &mut BTreeMap<String, Vec<Option<String>>>) { a.entry("c".to_string()).or_insert_with(Vec::new).push(None); }
pub fn mapvec_own_a_get_mut_a_unwrap_push_2_11123(a: &mut BTreeMap<String, Vec<Own>>) { a.get_mut("a").unwrap().push(Own::new(2, "b")); }
pub fn mapvec_tup_if_let_some_v_a_get_mut_a_v__11134(a: &mut BTreeMap<String, Vec<(i32, String)>>) { if let Some(v) = a.get_mut("a") { v.clear(); } }
pub fn mapvec_string_for___v_in_a_iter_mut_v_reve_11144(a: &mut BTreeMap<String, Vec<String>>) { for (_, v) in a.iter_mut() { v.reverse(); } }
pub fn mapvec_f64_a_retain___v_v_is_empty_in_11154(h: &mut Holder<BTreeMap<String, Vec<f64>>>) { h.x.retain(|_, v| !v.is_empty()); }
pub fn mapvec_boxed_a_remove_a_map_v_v_len_in_11164(h: &mut Holder<BTreeMap<String, Vec<Box<Own>>>>) -> Option<usize> { h.x.remove("a").map(|v| v.len()) }
pub fn mapvec_kind_a_get_mut_a_and_then_v_v_pop_in_11174(h: &mut Holder<BTreeMap<String, Vec<Kind>>>) -> Option<Kind> { h.x.get_mut("a").and_then(|v| v.pop()) }
pub fn mapvec_boxed_a_into_iter_map_k_v_v_len_k__here_11184(_n: i32) -> Vec<(usize, String)> { #[allow(unused_mut)] let mut a: BTreeMap<String, Vec<Box<Own>>> = BTreeMap::from([("a".to_string(), vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a"))]), ("b".to_string(), vec![])]); a.into_iter().map(|(k, v)| (v.len(), k)).collect::<Vec<_>>() }
pub fn mapopt_kind_a_values_flatten_count_in_11194(h: &Holder<BTreeMap<i32, Option<Kind>>>) -> usize { h.x.values().flatten().count() }
pub fn mapopt_boxed_a_get_2_unwrap_is_none_11204(a: &BTreeMap<i32, Option<Box<Own>>>) -> bool { a.get(&2).unwrap().is_none() }
pub fn mapopt_text_a_iter_filter___x_x_is_none__here_11214(_n: i32) -> (Vec<i32>, BTreeMap<i32, Option<&'static str>>) { #[allow(unused_mut)] let mut a: BTreeMap<i32, Option<&'static str>> = BTreeMap::from([(1, Some("cc")), (2, None)]); let r = { a.iter().filter(|(_, x)| x.is_none()).map(|(k, _)| *k).collect::<Vec<_>>() }; (r, a) }
pub fn mapopt_own_a_get_1_cloned_flatten_here_11224(_n: i32) -> (Option<Own>, BTreeMap<i32, Option<Own>>) { #[allow(unused_mut)] let mut a: BTreeMap<i32, Option<Own>> = BTreeMap::from([(1, Some(Own::new(3, "c"))), (2, None)]); let r = { a.get(&1).cloned().flatten() }; (r, a) }
pub fn mapopt_boxed_a_get_mut_1_unwrap_take_11234(a: &mut BTreeMap<i32, Option<Box<Own>>>) -> Option<Box<Own>> { a.get_mut(&1).unwrap().take() }
pub fn mapopt_text_if_let_some_x_a_get_mut_2_x__11244(a: &mut BTreeMap<i32, Option<&'static str>>) { if let Some(x) = a.get_mut(&2) { *x = Some("bé"); } }
pub fn mapopt_opt_a_retain___x_x_is_some_11255(a: &mut BTreeMap<i32, Option<Option<String>>>) { a.retain(|_, x| x.is_some()); }
pub fn vectup_text_a_iter_find_s___s_y_map___x__11265(a: &Vec<(String, &'static str)>) -> Option<i64> { a.iter().find(|(s, _)| s == "y").map(|(_, x)| x.len() as i64) }
pub fn vectup_opt_a_iter_filter_s___s_x_count_in_11275(h: &Holder<Vec<(String, Option<String>)>>) -> usize { h.x.iter().filter(|(s, _)| s == "x").count() }
pub fn vectup_kind_a_iter_position_p_p_0_starts_11285(a: &Vec<(String, Kind)>) -> Option<usize> { a.iter().position(|p| p.0.starts_with('y')) }
pub fn vectup_boxed_let_mut_m_btreemap_str_vec_t_11295(a: &Vec<(String, Box<Own>)>) -> usize { { let mut m: BTreeMap<&str, Vec<&Box<Own>>> = BTreeMap::new(); for (s, x) in a { m.entry(s).or_default().push(x); } m.len() } }
pub fn vectup_tup_a_iter_cloned_unzip_string_t_11305(a: &Vec<(String, (i32, String))>) -> (Vec<String>, Vec<(i32, String)>) { a.iter().cloned().unzip::<String, (i32, String), Vec<_>, Vec<_>>() }
pub fn vectup_pair_a_push_z_to_string_1_here_11315(_n: i32) -> ((), Vec<(String, Pair)>) { #[allow(unused_mut)] let mut a: Vec<(String, Pair)> = vec![("x".to_string(), Pair(3, 1)), ("y".to_string(), Pair(1, 2)), ("x".to_string(), Pair(2, 2))]; let r = { a.push(("z".to_string(), Pair(1, 2))); }; (r, a) }
pub fn vectup_string_a_0_1_2_11325(a: &mut Vec<(String, String)>) { a[0].1 = "bé".to_string(); }
pub fn vectup_f64_for_s_x_in_a_iter_mut_s_push_11335(a: &mut Vec<(String, f64)>) { for (s, x) in a.iter_mut() { s.push('-'); *x = 1.0; } }
pub fn vectup_boxed_if_let_some_s_x_a_last_mut_s_in_11345(h: &mut Holder<Vec<(String, Box<Own>)>>) { if let Some((s, x)) = h.x.last_mut() { s.clear(); *x = Box::new(Own::new(3, "c")); } }
pub fn vectup_text_a_retain_s___s_x_in_11355(h: &mut Holder<Vec<(String, &'static str)>>) { h.x.retain(|(s, _)| s != "x"); }
pub fn vectup_opt_a_dedup_by_x_y_x_0_y_0_11365(a: &mut Vec<(String, Option<String>)>) { a.dedup_by(|x, y| x.0 == y.0); }
pub fn vectup_own_a_swap_remove_0_0_here_11375(_n: i32) -> (String, Vec<(String, Own)>) { #[allow(unused_mut)] let mut a: Vec<(String, Own)> = vec![("x".to_string(), Own::new(3, "c")), ("y".to_string(), Own::new(1, "a")), ("x".to_string(), Own::new(2, "b"))]; let r = { a.swap_remove(0).0 }; (r, a) }
pub fn vectup_pair_a_into_iter_map_s_x_x_s_coll_here_11385(_n: i32) -> Vec<(Pair, String)> { #[allow(unused_mut)] let mut a: Vec<(String, Pair)> = vec![("x".to_string(), Pair(3, 1)), ("y".to_string(), Pair(1, 2)), ("x".to_string(), Pair(2, 2))]; a.into_iter().map(|(s, x)| (x, s)).collect::<Vec<_>>() }
pub fn vectup_own_a_into_iter_unzip_____vec____here_11395(_n: i32) -> (Vec<String>, Vec<Own>) { #[allow(unused_mut)] let mut a: Vec<(String, Own)> = vec![("x".to_string(), Own::new(3, "c")), ("y".to_string(), Own::new(1, "a")), ("x".to_string(), Own::new(2, "b"))]; a.into_iter().unzip::<_, _, Vec<_>, Vec<_>>() }
pub fn vecarc_opt_a_iter_map_x_let_x_x_k_sum_i_here_11405(_n: i32) -> (i64, Vec<Arc<Option<String>>>) { #[allow(unused_mut)] let mut a: Vec<Arc<Option<String>>> = vec![Arc::new(Some("c".to_string())), Arc::new(None)]; let r = { a.iter().map(|x| {let x = &**x; x.iter().count() as i64}).sum::<i64>() }; (r, a) }
pub fn vecarc_text_a_0_as_ref_in_11415<'a>(h: &'a Holder<Vec<Arc<&'static str>>>) -> &'a &'static str { h.x[0].as_ref() }
pub fn vecarc_opt_a_1_in_11425<'a>(h: &'a Holder<Vec<Arc<Option<String>>>>) -> &'a Option<String> { &*h.x[1] }
pub fn vecarc_opt_a_iter_map_x_x_clone_collect_11435(a: &Vec<Arc<Option<String>>>) -> Vec<Option<String>> { a.iter().map(|x| (**x).clone()).collect::<Vec<_>>() }
pub fn vecarc_arr_a_0_clone_in_11445(h: &Holder<Vec<Arc<[u8; 2]>>>) -> [u8; 2] { (*h.x[0]).clone() }
pub fn vecarc_usize_a_0_0_in_11455(h: &Holder<Vec<Arc<usize>>>) -> bool { *h.x[0] == 3 }
pub fn vecbox_tup_a_iter_map_x_let_x_x_k_sum_i_11465(a: &Vec<Box<(i32, String)>>) -> i64 { a.iter().map(|x| {let x = &**x; x.0 as i64}).sum::<i64>() }
pub fn vecbox_own_a_iter_any_x_let_x_x_p_11475(a: &Vec<Box<Own>>) -> bool { a.iter().any(|x| {let x = &**x; x.n > 1}) }
pub fn vecbox_tup_a_1_11485<'a>(a: &'a Vec<Box<(i32, String)>>) -> &'a (i32, String) { &*a[1] }
pub fn vecbox_i32_a_iter_map_x_x_clone_collect_here_11495(_n: i32) -> (Vec<i32>, Vec<Box<i32>>) { #[allow(unused_mut)] let mut a: Vec<Box<i32>> = vec![Box::new(3), Box::new(1)]; let r = { a.iter().map(|x| (**x).clone()).collect::<Vec<_>>() }; (r, a) }
pub fn vecbox_bool_a_0_clone_11505(a: &Vec<Box<bool>>) -> bool { (*a[0]).clone() }
pub fn vecbox_string_let_mut_n_0_for_x_in_a_let_x_11515(a: &Vec<Box<String>>) -> i64 { { let mut n = 0; for x in a { let x = &**x; n += x.len() as i64; } n } }
pub fn vecarc_f64_a_push_arc_new_1_in_11525(h: &mut Holder<Vec<Arc<f64>>>) { h.x.push(Arc::new(1.0)); }
pub fn vecarc_boxed_a_0_arc_new_2_in_11535(h: &mut Holder<Vec<Arc<Box<Own>>>>) { h.x[0] = Arc::new(Box::new(Own::new(2, "b"))); }
pub fn vecarc_kind_a_retain_x_let_x_x_p_11545(a: &mut Vec<Arc<Kind>>) { a.retain(|x| {let x = &**x; !matches!(x, Kind::One)}); }
pub fn vecarc_opt_a_pop_map_x_arc_strong_count_here_11555(_n: i32) -> (Option<usize>, Vec<Arc<Option<String>>>) { #[allow(unused_mut)] let mut a: Vec<Arc<Option<String>>> = vec![Arc::new(Some("c".to_string())), Arc::new(None)]; let r = { a.pop().map(|x| Arc::strong_count(&x)) }; (r, a) }
pub fn vecbox_own_a_push_box_new_1_here_11565(_n: i32) -> ((), Vec<Box<Own>>) { #[allow(unused_mut)] let mut a: Vec<Box<Own>> = vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a"))]; let r = { a.push(Box::new(Own::new(1, "a"))); }; (r, a) }
pub fn vecbox_tup_a_pop_map_x_x_11575(a: &mut Vec<Box<(i32, String)>>) -> Option<(i32, String)> { a.pop().map(|x| *x) }
pub fn vecbox_string_a_swap_0_1_11585(a: &mut Vec<Box<String>>) { a.swap(0, 1); }
pub fn vecbox_f64_a_reverse_in_11595(h: &mut Holder<Vec<Box<f64>>>) { h.x.reverse(); }
pub fn vecbox_i32_a_into_iter_map_x_x_collect__here_11605(_n: i32) -> Vec<i32> { #[allow(unused_mut)] let mut a: Vec<Box<i32>> = vec![Box::new(3), Box::new(1)]; a.into_iter().map(|x| *x).collect::<Vec<_>>() }
pub fn holdvec_f64_a_x_iter_map_x_k_sum_i64_a_i_11615(a: &Holder<Vec<f64>>) -> i64 { a.x.iter().map(|x| *x as i64).sum::<i64>() + a.id as i64 }
pub fn holdvec_i32_a_x_1_11625<'a>(a: &'a Holder<Vec<i32>>) -> &'a [i32] { &a.x[1..] }
pub fn holdvec_char_a_x_clone_11637(a: &Holder<Vec<char>>) -> Vec<char> { a.x.clone() }
pub fn holdvec_opt_a_x_push_1_11647(a: &mut Holder<Vec<Option<String>>>) { a.x.push(None); }
pub fn holdvec_own_std_mem_take_mut_a_x_11657(a: &mut Holder<Vec<Own>>) -> Vec<Own> { std::mem::take(&mut a.x) }
pub fn holdvec_pair_a_x_vec_in_11667(h: &mut Holder<Holder<Vec<Pair>>>) { h.x.x = vec![]; }
pub fn holdvec_i32_let_l_mut_a_x_l_push_1_a_id__in_11677(h: &mut Holder<Holder<Vec<i32>>>) { { let l = &mut h.x.x; l.push(1); h.x.id += 1; } }
pub fn holdvec_f64_for_x_in_mut_a_x_x_0_in_11687(h: &mut Holder<Holder<Vec<f64>>>) { for x in &mut h.x.x { *x = 3.5; } }
pub fn holdvec_boxed_for_x_in_a_x_iter_mut_x_0_a__in_11697(h: &mut Holder<Holder<Vec<Box<Own>>>>) { for x in h.x.x.iter_mut() { *x = Box::new(Own::new(3, "c")); h.x.id += 1; } }
pub fn holdvec_kind_a_x_drain_1_for_each___a_id__11707(a: &mut Holder<Vec<Kind>>) { a.x.drain(..1).for_each(|_| a.id += 1); }
pub fn holdvec_boxed_if_a_x_len_2_a_x_truncate_1__11719(a: &mut Holder<Vec<Box<Own>>>) { if a.x.len() > 2 { a.x.truncate(1); a.name.clear(); } }
pub fn holdvec_kind_a_x_11729(a: Holder<Vec<Kind>>) -> Vec<Kind> { a.x }
pub fn holdvec_i32_a_x_into_iter_last_11739(a: Holder<Vec<i32>>) -> Option<i32> { a.x.into_iter().last() }
pub fn holdvec_pair_holder_id_5_a_here_11749(_n: i32) -> Holder<Vec<Pair>> { #[allow(unused_mut)] let mut a: Holder<Vec<Pair>> = Holder { id: 1, x: vec![Pair(3, 1), Pair(1, 2), Pair(2, 2)], name: "n".to_string() }; Holder { id: 5, ..a } }
pub fn vechold_string_a_iter_map_h_let_x_h_x_k_sum_11759(a: &Vec<Holder<String>>) -> i64 { a.iter().map(|h| {let x = &h.x; x.len() as i64}).sum::<i64>() }
pub fn vechold_pair_a_1_name_as_str_11769<'a>(a: &'a Vec<Holder<Pair>>) -> &'a str { a[1].name.as_str() }
pub fn vechold_own_a_iter_map_h_h_name_clone_co_11779(a: &Vec<Holder<Own>>) -> String { a.iter().map(|h| h.name.clone()).collect::<Vec<_>>().join("+") }
pub fn vechold_tup_a_iter_max_by_key_h_h_id_map_11789<'a>(a: &'a Vec<Holder<(i32, String)>>) -> Option<&'a str> { a.iter().max_by_key(|h| h.id).map(|h| h.name.as_str()) }
pub fn vechold_string_a_iter_map_h_h_name_as_str_h_here_11799(_n: i32) -> (usize, Vec<Holder<String>>) { #[allow(unused_mut)] let mut a: Vec<Holder<String>> = vec![Holder { id: 1, x: "cc".to_string(), name: "n".to_string() }, Holder { id: 2, x: "a".to_string(), name: "m".to_string() }]; let r = { a.iter().map(|h| (h.name.as_str(), &h.x)).collect::<BTreeMap<_, _>>().len() }; (r, a) }
pub fn vechold_pair_a_0_x_2_11809(a: &mut Vec<Holder<Pair>>) { a[0].x = Pair(2, 2); }
pub fn vechold_i32_for_h_in_a_iter_mut_h_id_2_11819(a: &mut Vec<Holder<i32>>) { for h in a.iter_mut() { h.id *= 2; } }
pub fn vechold_kind_for_h_in_a_iter_mut_h_x_1_h__in_11829(h: &mut Holder<Vec<Holder<Kind>>>) { for h in h.x.iter_mut() { h.x = Kind::One; h.name.push('!'); } }
pub fn vechold_opt_if_let_some_h_a_iter_mut_fin_in_11839(h: &mut Holder<Vec<Holder<Option<String>>>>) { if let Some(h) = h.x.iter_mut().find(|h| h.id == 2) { h.x = Some("b".to_string()); } }
pub fn vechold_text_a_sort_by_x_y_y_id_cmp_x_id_11849(a: &mut Vec<Holder<&'static str>>) { a.sort_by(|x, y| y.id.cmp(&x.id)); }
pub fn vechold_tup_a_retain_h_h_id_1_here_11859(_n: i32) -> ((), Vec<Holder<(i32, String)>>) { #[allow(unused_mut)] let mut a: Vec<Holder<(i32, String)>> = vec![Holder { id: 1, x: (3, "c".to_string()), name: "n".to_string() }, Holder { id: 2, x: (1, "a".to_string()), name: "m".to_string() }]; let r = { a.retain(|h| h.id > 1); }; (r, a) }
pub fn vechold_string_a_remove_0_x_here_11869(_n: i32) -> (String, Vec<Holder<String>>) { #[allow(unused_mut)] let mut a: Vec<Holder<String>> = vec![Holder { id: 1, x: "cc".to_string(), name: "n".to_string() }, Holder { id: 2, x: "a".to_string(), name: "m".to_string() }]; let r = { a.remove(0).x }; (r, a) }
pub fn vechold_pair_let_h_mut_a_1_h_id_7_h_x_0_h_here_11879(_n: i32) -> (u32, Vec<Holder<Pair>>) { #[allow(unused_mut)] let mut a: Vec<Holder<Pair>> = vec![Holder { id: 1, x: Pair(3, 1), name: "n".to_string() }, Holder { id: 2, x: Pair(1, 2), name: "m".to_string() }]; let r = { { let h = &mut a[1]; h.id = 7; h.x = Pair(3, 1); h.id }  }; (r, a) }
pub fn vechold_i32_std_mem_replace_mut_a_0_x_1_here_11889(_n: i32) -> (i32, Vec<Holder<i32>>) { #[allow(unused_mut)] let mut a: Vec<Holder<i32>> = vec![Holder { id: 1, x: 3, name: "n".to_string() }, Holder { id: 2, x: 1, name: "m".to_string() }]; let r = { std::mem::replace(&mut a[0].x, 1) }; (r, a) }
pub fn vechold_pair_a_into_iter_map_h_h_id_h_nam_11899(a: Vec<Holder<Pair>>) -> BTreeMap<u32, String> { a.into_iter().map(|h| (h.id, h.name)).collect::<BTreeMap<_, _>>() }
pub fn arcmap_own_a_get_1_11909<'a>(a: &'a Arc<BTreeMap<i32, Own>>) -> Option<&'a Own> { a.get(&1) }
pub fn arcmap_tup_a_len_here_11919(_n: i32) -> (usize, Arc<BTreeMap<i32, (i32, String)>>) { #[allow(unused_mut)] let mut a: Arc<BTreeMap<i32, (i32, String)>> = Arc::new(BTreeMap::from([(1, (3, "c".to_string())), (2, (1, "a".to_string()))])); let r = { a.len() }; (r, a) }
pub fn arcmap_string_a_contains_key_3_here_11929(_n: i32) -> (bool, Arc<BTreeMap<i32, String>>) { #[allow(unused_mut)] let mut a: Arc<BTreeMap<i32, String>> = Arc::new(BTreeMap::from([(1, "cc".to_string()), (2, "a".to_string())])); let r = { a.contains_key(&3) }; (r, a) }
pub fn arcmap_pair_a_2_in_11939<'a>(h: &'a Holder<Arc<BTreeMap<i32, Pair>>>) -> &'a Pair { &h.x[&2] }
pub fn arcmap_tup_let_mut_b_btreemap_clone_a_b_in_11950(h: &Holder<Arc<BTreeMap<i32, (i32, String)>>>) -> usize { { let mut b = BTreeMap::clone((&h.x)); b.clear(); h.x.len() } }
pub fn arcmap_rc_arc_make_mut_a_insert_5_1_is_in_11960(h: &mut Holder<Arc<BTreeMap<i32, Rc<Own>>>>) -> bool { Arc::make_mut((&mut h.x)).insert(5, Rc::new(Own::new(1, "a"))).is_none() }
pub fn tupvec_boxed_a_0_len_a_1_in_11970(h: &Holder<(Vec<Box<Own>>, usize)>) -> usize { h.x.0.len() + h.x.1 }
pub fn tupvec_kind_let_l_n_a_l_len_n_in_11981(h: &Holder<(Vec<Kind>, usize)>) -> usize { { let (l, n) = (&h.x); l.len() + n } }
pub fn tupvec_i32_a_0_push_1_11992(a: &mut (Vec<i32>, usize)) { a.0.push(1); }
pub fn tupvec_kind_a_1_1_here_12002(_n: i32) -> ((), (Vec<Kind>, usize)) { #[allow(unused_mut)] let mut a: (Vec<Kind>, usize) = (vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }], 3); let r = { a.1 += 1; }; (r, a) }
pub fn tupvec_boxed_a_0_0_2_in_12014(h: &mut Holder<(Vec<Box<Own>>, usize)>) { h.x.0[0] = Box::new(Own::new(2, "b")); }
pub fn tupvec_kind_a_0_12024(a: (Vec<Kind>, usize)) -> Vec<Kind> { a.0 }
pub fn tupvec_i32_let_l___a_l_12034(a: (Vec<i32>, usize)) -> Vec<i32> { { let (l, _) = a; l } }
pub fn optopt_kind_a_is_some_in_12044(h: &Holder<Option<Option<Kind>>>) -> bool { h.x.is_some() }
pub fn optopt_boxed_a_as_ref_and_then_x_x_as_ref_12054(a: &Option<Option<Box<Own>>>) -> bool { a.as_ref().and_then(|x| x.as_ref()).is_some() }
pub fn optopt_text_match_a_some_some_x_k_some_n_here_12064(_n: i32) -> (i64, Option<Option<&'static str>>) { let mut v: Option<Option<&'static str>> = Some(Some("cc")); let r = { let a = &v; match a { Some(Some(x)) => x.len() as i64, Some(None) => -1, None => -2 } }; (r, v) }
pub fn optopt_boxed_a_unwrap_unwrap_12074(a: Option<Option<Box<Own>>>) -> Box<Own> { a.unwrap().unwrap() }
pub fn optopt_kind_a_some_none_in_12084(h: &mut Holder<Option<Option<Kind>>>) { *(&mut h.x) = Some(None); }
pub fn optopt_opt_if_let_some_x_a_x_take_in_12094(h: &mut Holder<Option<Option<Option<String>>>>) { if let Some(x) = (&mut h.x) { x.take(); } }
pub fn optopt_text_a_as_mut_unwrap_replace_1_12104(a: &mut Option<Option<&'static str>>) -> Option<&'static str> { a.as_mut().unwrap().replace("a") }
pub fn optref_tup_a_as_ref_and_then_h_h_x_as_r_here_12114(_n: i32) -> (Option<i64>, Option<Holder<Option<(i32, String)>>>) { #[allow(unused_mut)] let mut a: Option<Holder<Option<(i32, String)>>> = Some(Holder { id: 1, x: Some((3, "c".to_string())), name: "n".to_string() }); let r = { a.as_ref().and_then(|h| h.x.as_ref()).map(|x| x.0 as i64) }; (r, a) }
pub fn run(t: &mut Told) {
    t.one("c2::one_dur_a_max_1_8091", || { let r = format!("{:?}", { one_dur_a_max_1_8091(Duration::from_millis(3)) }); r });
    t.one("c2::one_bool_a_max_1_8101", || { let r = format!("{:?}", { one_bool_a_max_1_8101(true) }); r });
    t.one("c2::one_tup_std_cmp_min_a_2_8111", || { let r = format!("{:?}", { one_tup_std_cmp_min_a_2_8111((3, "c".to_string())) }); r });
    t.one("c2::one_arr_std_cmp_min_a_2_8121", || { let r = format!("{:?}", { one_arr_std_cmp_min_a_2_8121([3, 1]) }); r });
    t.one("c2::one_u64_std_cmp_min_a_2_8131", || { let r = format!("{:?}", { one_u64_std_cmp_min_a_2_8131(3) }); r });
    t.one("c2::one_f64_if_1_2_a_else_1_8141", || { let r = format!("{:?}", { one_f64_if_1_2_a_else_1_8141(3.5) }); r });
    t.one("c2::one_i32_if_1_2_a_else_1_8151", || { let r = format!("{:?}", { one_i32_if_1_2_a_else_1_8151(3) }); r });
    t.one("c2::one_pair_match_3_1_1___a_here_8161", || { let r = format!("{:?}", { one_pair_match_3_1_1___a_here_8161(1) }); r });
    t.one("c2::one_string_match_3_1_1___a_here_8171", || { let r = format!("{:?}", { one_string_match_3_1_1___a_here_8171(1) }); r });
    t.one("c2::one_opt_std_iter_once_a_collect_vec_here_8181", || { let r = format!("{:?}", { one_opt_std_iter_once_a_collect_vec_here_8181(1) }); r });
    t.one("c2::one_kind_std_iter_once_a_collect_vec_8191", || { let r = format!("{:?}", { one_kind_std_iter_once_a_collect_vec_8191(Kind::Two(3)) }); r });
    t.one("c2::one_char_std_iter_repeat_a_take_2_col_here_8201", || { let r = format!("{:?}", { one_char_std_iter_repeat_a_take_2_col_here_8201(1) }); r });
    t.one("c2::one_odd_std_iter_repeat_a_take_2_col_8211", || { let r = format!("{:?}", { one_odd_std_iter_repeat_a_take_2_col_8211(Odd(3)) }); r });
    t.one("c2::one_rc_std_iter_repeat_a_take_2_col_8221", || { let r = format!("{:?}", { one_rc_std_iter_repeat_a_take_2_col_8221(Rc::new(Own::new(3, "c"))) }); r });
    t.one("c2::one_pair_let_mut_l_vec_new_l_push_a_l_8231", || { let r = format!("{:?}", { one_pair_let_mut_l_vec_new_l_push_a_l_8231(Pair(3, 1)) }); r });
    t.one("c2::one_string_let_mut_l_vec_new_l_push_a_l_here_8241", || { let r = format!("{:?}", { one_string_let_mut_l_vec_new_l_push_a_l_here_8241(1) }); r });
    t.one("c2::one_opt_let_mut_m_hashmap_new_m_inse_8251", || { let r = format!("{:?}", { one_opt_let_mut_m_hashmap_new_m_inse_8251(Some("c".to_string())) }); r });
    t.one("c2::one_kind_let_mut_m_hashmap_new_m_inse_8261", || { let r = format!("{:?}", { one_kind_let_mut_m_hashmap_new_m_inse_8261(Kind::Two(3)) }); r });
    t.one("c2::one_usize_let___a_default_default_here_8271", || { let r = format!("{:?}", { one_usize_let___a_default_default_here_8271(1) }); r });
    t.one("c2::one_string_let___a_default_default_here_8281", || { let r = format!("{:?}", { one_string_let___a_default_default_here_8281(1) }); r });
    t.one("c2::one_tup_let___a_default_default_8291", || { let r = format!("{:?}", { one_tup_let___a_default_default_8291((3, "c".to_string())) }); r });
    t.one("c2::one_arr_let___a_default_default_8301", || { let r = format!("{:?}", { one_arr_let___a_default_default_8301([3, 1]) }); r });
    t.one("c2::one_f64_let___a_t_default_here_8311", || { let r = format!("{:?}", { one_f64_let___a_t_default_here_8311(1) }); r });
    t.one("c2::one_pair_let___a_t_default_8321", || { let r = format!("{:?}", { one_pair_let___a_t_default_8321(Pair(3, 1)) }); r });
    t.one("c2::one_list_let___a_t_default_8331", || { let r = format!("{:?}", { one_list_let___a_t_default_8331(vec![3, 1]) }); r });
    t.one("c2::one_i32_let___a_t_default_8341", || { let r = format!("{:?}", { one_i32_let___a_t_default_8341(3) }); r });
    t.one("c2::str0_a_trim_8351", || { let r = format!("{:?}", { str0_a_trim_8351(" Hello, wörld: a=1; b = 22 ") }); r });
    t.one("c2::str1_a_trim_start_matches_h_8361", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_a_trim_start_matches_h_8361(&p0) }); r });
    t.one("c2::str0_a_to_lowercase_8371", || { let r = format!("{:?}", { str0_a_to_lowercase_8371("line one\nline two\r\n\nlast") }); r });
    t.one("c2::str4_a_eq_ignore_ascii_case_x_8381", || { let mut p0: Holder<String> = Holder { id: 7, x: " Hello, wörld: a=1; b = 22 ".to_string(), name: "h".to_string() }; let r = format!("{:?}", { str4_a_eq_ignore_ascii_case_x_8381(&p0) }); r });
    t.one("c2::str4_a_contains_char_is_numeric_8391", || { let mut p0: Holder<String> = Holder { id: 7, x: " Hello, wörld: a=1; b = 22 ".to_string(), name: "h".to_string() }; let r = format!("{:?}", { str4_a_contains_char_is_numeric_8391(&p0) }); r });
    t.one("c2::str3_a_contains_c_char_c_z_8401", || { let r = format!("{:?}", { str3_a_contains_c_char_c_z_8401(1) }); r });
    t.one("c2::str1_a_starts_with_8411", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_a_starts_with_8411(&p0) }); r });
    t.one("c2::str1_a_ends_with_22_8421", || { let mut p0: String = "line one\nline two\r\n\nlast".to_string(); let r = format!("{:?}", { str1_a_ends_with_22_8421(&p0) }); r });
    t.one("c2::str0_a_find_c_char_c_is_ascii_dig_8431", || { let r = format!("{:?}", { str0_a_find_c_char_c_is_ascii_dig_8431(" Hello, wörld: a=1; b = 22 ") }); r });
    t.one("c2::str3_a_rfind_l_8441", || { let r = format!("{:?}", { str3_a_rfind_l_8441(1) }); r });
    t.one("c2::str2_a_replace_l_8451", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str2_a_replace_l_8451(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::str3_a_split_map_s_s_len_collect__8461", || { let r = format!("{:?}", { str3_a_split_map_s_s_len_collect__8461(1) }); r });
    t.one("c2::str1_a_split_char_is_whitespace_m_8471", || { let mut p0: String = "line one\nline two\r\n\nlast".to_string(); let r = format!("{:?}", { str1_a_split_char_is_whitespace_m_8471(&p0) }); r });
    t.one("c2::str0_a_split_terminator_count_8481", || { let r = format!("{:?}", { str0_a_split_terminator_count_8481(" Hello, wörld: a=1; b = 22 ") }); r });
    t.one("c2::str3_a_split_whitespace_rev_colle_8491", || { let r = format!("{:?}", { str3_a_split_whitespace_rev_colle_8491(1) }); r });
    t.one("c2::str1_a_split_whitespace_last_8501", || { let mut p0: String = "line one\nline two\r\n\nlast".to_string(); let r = format!("{:?}", { str1_a_split_whitespace_last_8501(&p0) }); r });
    t.one("c2::str0_a_split_at_3_8511", || { let r = format!("{:?}", { str0_a_split_at_3_8511(" Hello, wörld: a=1; b = 22 ") }); r });
    t.one("c2::str1_a_lines_enumerate_map_i_l_fo_8521", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_a_lines_enumerate_map_i_l_fo_8521(&p0) }); r });
    t.one("c2::str0_a_chars_filter_c_c_is_alphab_8531", || { let r = format!("{:?}", { str0_a_chars_filter_c_c_is_alphab_8531(" Hello, wörld: a=1; b = 22 ") }); r });
    t.one("c2::str3_a_chars_next_8541", || { let r = format!("{:?}", { str3_a_chars_next_8541(1) }); r });
    t.one("c2::str2_a_chars_next_back_8551", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str2_a_chars_next_back_8551(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::str1_a_chars_skip_2_step_by_2_col_8561", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_a_chars_skip_2_step_by_2_col_8561(&p0) }); r });
    t.one("c2::str0_a_chars_position_c_c_w_8571", || { let r = format!("{:?}", { str0_a_chars_position_c_c_w_8571("line one\nline two\r\n\nlast") }); r });
    t.one("c2::str4_a_chars_collect_vec_char_8581", || { let mut p0: Holder<String> = Holder { id: 7, x: " Hello, wörld: a=1; b = 22 ".to_string(), name: "h".to_string() }; let r = format!("{:?}", { str4_a_chars_collect_vec_char_8581(&p0) }); r });
    t.one("c2::str4_a_chars_zip_a_chars_skip_1_f_8591", || { let mut p0: Holder<String> = Holder { id: 7, x: " Hello, wörld: a=1; b = 22 ".to_string(), name: "h".to_string() }; let r = format!("{:?}", { str4_a_chars_zip_a_chars_skip_1_f_8591(&p0) }); r });
    t.one("c2::str3_a_char_indices_filter___c_c__8601", || { let r = format!("{:?}", { str3_a_char_indices_filter___c_c__8601(1) }); r });
    t.one("c2::str4_a_bytes_map_b_b_as_u32_sum_u_8611", || { let mut p0: Holder<String> = Holder { id: 7, x: " Hello, wörld: a=1; b = 22 ".to_string(), name: "h".to_string() }; let r = format!("{:?}", { str4_a_bytes_map_b_b_as_u32_sum_u_8611(&p0) }); r });
    t.one("c2::str3_a_as_bytes_len_8621", || { let r = format!("{:?}", { str3_a_as_bytes_len_8621(1) }); r });
    t.one("c2::str4_a_as_bytes_3_8631", || { let mut p0: Holder<String> = Holder { id: 7, x: " Hello, wörld: a=1; b = 22 ".to_string(), name: "h".to_string() }; let r = format!("{:?}", { str4_a_as_bytes_3_8631(&p0) }); r });
    t.one("c2::str4_a_1_4_8641", || { let mut p0: Holder<String> = Holder { id: 7, x: " Hello, wörld: a=1; b = 22 ".to_string(), name: "h".to_string() }; let r = format!("{:?}", { str4_a_1_4_8641(&p0) }); r });
    t.one("c2::str0_a_get_8_9_8651", || { let r = format!("{:?}", { str0_a_get_8_9_8651(" Hello, wörld: a=1; b = 22 ") }); r });
    t.one("c2::str0_a_strip_prefix_8661", || { let r = format!("{:?}", { str0_a_strip_prefix_8661(" Hello, wörld: a=1; b = 22 ") }); r });
    t.one("c2::str0_a_matches_char_is_numeric_co_8671", || { let r = format!("{:?}", { str0_a_matches_char_is_numeric_co_8671(" Hello, wörld: a=1; b = 22 ") }); r });
    t.one("c2::str0_a_parse_i32_is_err_8681", || { let r = format!("{:?}", { str0_a_parse_i32_is_err_8681("line one\nline two\r\n\nlast") }); r });
    t.one("c2::str0_a_to_string_8691", || { let r = format!("{:?}", { str0_a_to_string_8691(" Hello, wörld: a=1; b = 22 ") }); r });
    t.one("c2::str1_a_is_ascii_8703", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_a_is_ascii_8703(&p0) }); r });
    t.one("c2::str0_a_cmp_zz_8713", || { let r = format!("{:?}", { str0_a_cmp_zz_8713(" Hello, wörld: a=1; b = 22 ") }); r });
    t.one("c2::str3_x_a_8726", || { let r = format!("{:?}", { str3_x_a_8726(1) }); r });
    t.one("c2::str2_a_as_bytes_chunks_4_map_c_c__8736", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str2_a_as_bytes_chunks_4_map_c_c__8736(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::str1_format_a_8746", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { str1_format_a_8746(&p0) }); r });
    t.one("c2::str0_let_mut_o_string_new_for_c_i_8756", || { let r = format!("{:?}", { str0_let_mut_o_string_new_for_c_i_8756(" Hello, wörld: a=1; b = 22 ") }); r });
    t.one("c2::str3_let_mut_it_a_char_indices_it_8766", || { let r = format!("{:?}", { str3_let_mut_it_a_char_indices_it_8766(1) }); r });
    t.one("c2::str3_match_a_chars_next_some_a_z__8776", || { let r = format!("{:?}", { str3_match_a_chars_next_some_a_z__8776(1) }); r });
    t.one("c2::str1_path_new_a_components_count_8786", || { let mut p0: String = "line one\nline two\r\n\nlast".to_string(); let r = format!("{:?}", { str1_path_new_a_components_count_8786(&p0) }); r });
    t.one("c2::strm_a_push_str_2_to_string_in_8796", || { let mut p0: Holder<String> = Holder { id: 7, x: " Hello, wörld: a=1; b = 22 ".to_string(), name: "h".to_string() }; let r = format!("{:?}", { strm_a_push_str_2_to_string_in_8796(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::strm_a_remove_0_8806", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { strm_a_remove_0_8806(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::strm_a_retain_c_c_l_here_8816", || { let r = format!("{:?}", { strm_a_retain_c_c_l_here_8816(1) }); r });
    t.one("c2::strm_a_extend_a_b_in_8826", || { let mut p0: Holder<String> = Holder { id: 7, x: " Hello, wörld: a=1; b = 22 ".to_string(), name: "h".to_string() }; let r = format!("{:?}", { strm_a_extend_a_b_in_8826(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::strm_a_reserve_3_8836", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { strm_a_reserve_3_8836(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::strm_a_string_new_here_8846", || { let r = format!("{:?}", { strm_a_string_new_here_8846(1) }); r });
    t.one("c2::strm_use_std_fmt_write_write_a_02_8857", || { let mut p0: String = " Hello, wörld: a=1; b = 22 ".to_string(); let r = format!("{:?}", { strm_use_std_fmt_write_write_a_02_8857(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::strm_while_a_ends_with_a_pop_here_8867", || { let r = format!("{:?}", { strm_while_a_ends_with_a_pop_here_8867(1) }); r });
    t.one("c2::strm_let_n_a_len_a_push_n_in_8877", || { let mut p0: Holder<String> = Holder { id: 7, x: " Hello, wörld: a=1; b = 22 ".to_string(), name: "h".to_string() }; let r = format!("{:?}", { strm_let_n_a_len_a_push_n_in_8877(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::stro_std_str_from_utf8_a_as_bytes_8887", || { let r = format!("{:?}", { stro_std_str_from_utf8_a_as_bytes_8887(" Hello, wörld: a=1; b = 22 ".to_string()) }); r });
    t.one("c2::stro_cow_static_str_owned_a_8897", || { let r = format!("{:?}", { stro_cow_static_str_owned_a_8897(" Hello, wörld: a=1; b = 22 ".to_string()) }); r });
    t.one("c2::num_a_parse_i64_unwrap_8907", || { let r = format!("{:?}", { num_a_parse_i64_unwrap_8907("42") }); r });
    t.one("c2::num_let_n_i8_a_parse_map_err___n_8917", || { let r = format!("{:?}", { num_let_n_i8_a_parse_map_err___n_8917("42") }); r });
    t.one("c2::char_a_is_numeric_8927", || { let r = format!("{:?}", { char_a_is_numeric_8927('f') }); r });
    t.one("c2::char_a_is_control_8937", || { let r = format!("{:?}", { char_a_is_control_8937('f') }); r });
    t.one("c2::char_a_is_ascii_alphanumeric_8947", || { let r = format!("{:?}", { char_a_is_ascii_alphanumeric_8947('f') }); r });
    t.one("c2::char_a_is_ascii_graphic_8957", || { let r = format!("{:?}", { char_a_is_ascii_graphic_8957('f') }); r });
    t.one("c2::char_a_to_ascii_lowercase_8967", || { let r = format!("{:?}", { char_a_to_ascii_lowercase_8967('f') }); r });
    t.one("c2::char_a_eq_ignore_ascii_case_f_8977", || { let r = format!("{:?}", { char_a_eq_ignore_ascii_case_f_8977('f') }); r });
    t.one("c2::char_a_to_string_8987", || { let r = format!("{:?}", { char_a_to_string_8987('f') }); r });
    t.one("c2::char_char_from_digit_7_10_8997", || { let r = format!("{:?}", { char_char_from_digit_7_10_8997('f') }); r });
    t.one("c2::char_match_a_a_e_1_0_9_2_c_if_c_i_9007", || { let r = format!("{:?}", { char_match_a_a_e_1_0_9_2_c_if_c_i_9007('f') }); r });
    t.one("c2::char_format_a_a_a_3_9017", || { let r = format!("{:?}", { char_format_a_a_a_3_9017('f') }); r });
    t.one("c2::int_i32_a_b_9027", || { let r = format!("{:?}", { int_i32_a_b_9027(5, 2) }); r });
    t.one("c2::int_u16_a_b_9037", || { let r = format!("{:?}", { int_u16_a_b_9037(5, 2) }); r });
    t.one("c2::int_u32_a_as_i64_9047", || { let r = format!("{:?}", { int_u32_a_as_i64_9047(5, 2) }); r });
    t.one("c2::int_usize_a_b_9057", || { let r = format!("{:?}", { int_usize_a_b_9057(5, 2) }); r });
    t.one("c2::int_i32_a_2_9067", || { let r = format!("{:?}", { int_i32_a_2_9067(5, 2) }); r });
    t.one("c2::int_u16_a_pow_2_9077", || { let r = format!("{:?}", { int_u16_a_pow_2_9077(5, 2) }); r });
    t.one("c2::int_u32_a_max_b_9087", || { let r = format!("{:?}", { int_u32_a_max_b_9087(5, 2) }); r });
    t.one("c2::int_usize_a_checked_add_b_9097", || { let r = format!("{:?}", { int_usize_a_checked_add_b_9097(5, 2) }); r });
    t.one("c2::int_i32_a_checked_div_0_9107", || { let r = format!("{:?}", { int_i32_a_checked_div_0_9107(5, 2) }); r });
    t.one("c2::int_u16_a_checked_pow_9_9117", || { let r = format!("{:?}", { int_u16_a_checked_pow_9_9117(5, 2) }); r });
    t.one("c2::int_u32_a_saturating_mul_b_9127", || { let r = format!("{:?}", { int_u32_a_saturating_mul_b_9127(5, 2) }); r });
    t.one("c2::int_usize_a_wrapping_sub_n_max_9137", || { let r = format!("{:?}", { int_usize_a_wrapping_sub_n_max_9137(5, 2) }); r });
    t.one("c2::int_i32_a_wrapping_shl_3_9147", || { let r = format!("{:?}", { int_i32_a_wrapping_shl_3_9147(5, 2) }); r });
    t.one("c2::int_u16_a_overflowing_sub_b_9157", || { let r = format!("{:?}", { int_u16_a_overflowing_sub_b_9157(5, 2) }); r });
    t.one("c2::int_u32_a_div_euclid_b_9167", || { let r = format!("{:?}", { int_u32_a_div_euclid_b_9167(5, 2) }); r });
    t.one("c2::int_usize_a_count_zeros_9177", || { let r = format!("{:?}", { int_usize_a_count_zeros_9177(5, 2) }); r });
    t.one("c2::int_i32_a_rotate_left_3_9187", || { let r = format!("{:?}", { int_i32_a_rotate_left_3_9187(5, 2) }); r });
    t.one("c2::int_u16_a_swap_bytes_9197", || { let r = format!("{:?}", { int_u16_a_swap_bytes_9197(5, 2) }); r });
    t.one("c2::int_u32_a_ilog2_9207", || { let r = format!("{:?}", { int_u32_a_ilog2_9207(5, 2) }); r });
    t.one("c2::int_usize_a_to_le_bytes_0_9217", || { let r = format!("{:?}", { int_usize_a_to_le_bytes_0_9217(5, 2) }); r });
    t.one("c2::int_i32_a_cmp_b_9227", || { let r = format!("{:?}", { int_i32_a_cmp_b_9227(5, 2) }); r });
    t.one("c2::int_u16_a_b_9237", || { let r = format!("{:?}", { int_u16_a_b_9237(5, 2) }); r });
    t.one("c2::int_u32_n_max_a_9247", || { let r = format!("{:?}", { int_u32_n_max_a_9247(5, 2) }); r });
    t.one("c2::int_usize_n_bits_9257", || { let r = format!("{:?}", { int_usize_n_bits_9257(5, 2) }); r });
    t.one("c2::int_i32_a_as_i8_9267", || { let r = format!("{:?}", { int_i32_a_as_i8_9267(5, 2) }); r });
    t.one("c2::int_u16_a_as_usize_9277", || { let r = format!("{:?}", { int_u16_a_as_usize_9277(5, 2) }); r });
    t.one("c2::int_u32_a_as_i64_as_u32_9287", || { let r = format!("{:?}", { int_u32_a_as_i64_as_u32_9287(5, 2) }); r });
    t.one("c2::int_usize_i8_try_from_a_as_i64_200_is__9297", || { let r = format!("{:?}", { int_usize_i8_try_from_a_as_i64_200_is__9297(5, 2) }); r });
    t.one("c2::int_i32_let_n_result_u16___a_as_i64__9307", || { let r = format!("{:?}", { int_i32_let_n_result_u16___a_as_i64__9307(5, 2) }); r });
    t.one("c2::int_u16_u128_from_a_as_u64_2_9317", || { let r = format!("{:?}", { int_u16_u128_from_a_as_u64_2_9317(5, 2) }); r });
    t.one("c2::int_u32_1_b_product_n_9327", || { let r = format!("{:?}", { int_u32_1_b_product_n_9327(5, 2) }); r });
    t.one("c2::int_usize_0_a_step_by_2_count_9337", || { let r = format!("{:?}", { int_usize_0_a_step_by_2_count_9337(5, 2) }); r });
    t.one("c2::int_i32_0_a_filter_x_x_2_0_max_9347", || { let r = format!("{:?}", { int_i32_0_a_filter_x_x_2_0_max_9347(5, 2) }); r });
    t.one("c2::int_u16_0_b_flat_map_x_0_x_map_move__9357", || { let r = format!("{:?}", { int_u16_0_b_flat_map_x_0_x_map_move__9357(5, 2) }); r });
    t.one("c2::int_u32_0_a_chain_5_7_fold_0_x_y_x_y_9367", || { let r = format!("{:?}", { int_u32_0_a_chain_5_7_fold_0_x_y_x_y_9367(5, 2) }); r });
    t.one("c2::int_usize_let_mut_n_a_let_mut_k_0_whil_9377", || { let r = format!("{:?}", { int_usize_let_mut_n_a_let_mut_k_0_whil_9377(5, 2) }); r });
    t.one("c2::int_i32_let_mut_x_a_x_1_x_1_x_7_x_2__9387", || { let r = format!("{:?}", { int_i32_let_mut_x_a_x_1_x_1_x_7_x_2__9387(5, 2) }); r });
    t.one("c2::int_u16_o_loop_for_i_in_0_a_if_i_i_a_9397", || { let r = format!("{:?}", { int_u16_o_loop_for_i_in_0_a_if_i_i_a_9397(5, 2) }); r });
    t.one("c2::int_u32_a_b_iter_sum_n_9407", || { let r = format!("{:?}", { int_u32_a_b_iter_sum_n_9407(5, 2) }); r });
    t.one("c2::int_usize_a_3_9417", || { let r = format!("{:?}", { int_usize_a_3_9417(5, 2) }); r });
    t.one("c2::int_i32_format_a_04_a_5_a_5_a_5_a_9427", || { let r = format!("{:?}", { int_i32_format_a_04_a_5_a_5_a_5_a_9427(5, 2) }); r });
    t.one("c2::int_u16_format_width_1_2_a_5_b_width_9437", || { let r = format!("{:?}", { int_u16_format_width_1_2_a_5_b_width_9437(5, 2) }); r });
    t.one("c2::int_u32_a_b_b_a_9447", || { let r = format!("{:?}", { int_u32_a_b_b_a_9447(5, 2) }); r });
    t.one("c2::int_usize_let_mut_c_0_let_mut_f_c_1_c__9457", || { let r = format!("{:?}", { int_usize_let_mut_c_0_let_mut_f_c_1_c__9457(5, 2) }); r });
    t.one("c2::int_i32_std_iter_successors_some_a_x_9467", || { let r = format!("{:?}", { int_i32_std_iter_successors_some_a_x_9467(5, 2) }); r });
    t.one("c2::int_u16_let_mut_i_0_std_iter_from_fn_9477", || { let r = format!("{:?}", { int_u16_let_mut_i_0_std_iter_from_fn_9477(5, 2) }); r });
    t.one("c2::sint_i32_a_is_negative_9487", || { let r = format!("{:?}", { sint_i32_a_is_negative_9487(-7) }); r });
    t.one("c2::sint_i8_a_unsigned_abs_9497", || { let r = format!("{:?}", { sint_i8_a_unsigned_abs_9497(-7) }); r });
    t.one("c2::sint_i32_a_wrapping_abs_9507", || { let r = format!("{:?}", { sint_i32_a_wrapping_abs_9507(-7) }); r });
    t.one("c2::sint_i8_a_2_9517", || { let r = format!("{:?}", { sint_i8_a_2_9517(-7) }); r });
    t.one("c2::sint_i32_a_as_un_9527", || { let r = format!("{:?}", { sint_i32_a_as_un_9527(-7) }); r });
    t.one("c2::sint_i16_a_as_f64_9538", || { let r = format!("{:?}", { sint_i16_a_as_f64_9538(-7) }); r });
    t.one("c2::uint_u8_a_next_power_of_two_9548", || { let r = format!("{:?}", { uint_u8_a_next_power_of_two_9548(12) }); r });
    t.one("c2::uint_u64_a_div_ceil_3_9558", || { let r = format!("{:?}", { uint_u64_a_div_ceil_3_9558(12) }); r });
    t.one("c2::intm_i32_if_a_3_a_0_9569", || { let mut p0: i32 = 5; let r = format!("{:?}", { intm_i32_if_a_3_a_0_9569(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::intm_u8_if_a_3_a_0_9580", || { let mut p0: u8 = 5; let r = format!("{:?}", { intm_u8_if_a_3_a_0_9580(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::intm_u64_std_mem_swap_a_mut_9_9590", || { let mut p0: u64 = 5; let r = format!("{:?}", { intm_u64_std_mem_swap_a_mut_9_9590(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::intm_usize_std_mem_swap_a_mut_9_9601", || { let mut p0: usize = 5; let r = format!("{:?}", { intm_usize_std_mem_swap_a_mut_9_9601(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::intm_i64_a_1_a_9611", || { let mut p0: i64 = 5; let r = format!("{:?}", { intm_i64_a_1_a_9611(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::big_i128_a_a_9621", || { let r = format!("{:?}", { big_i128_a_a_9621(123456789012) }); r });
    t.one("c2::big_i128_a_as_u64_9631", || { let r = format!("{:?}", { big_i128_a_as_u64_9631(123456789012) }); r });
    t.one("c2::big_i128_a_as_f64_9641", || { let r = format!("{:?}", { big_i128_a_as_f64_9641(123456789012) }); r });
    t.one("c2::big_i128_some_a_9651", || { let r = format!("{:?}", { big_i128_some_a_9651(123456789012) }); r });
    t.one("c2::float_f32_a_b_9661", || { let r = format!("{:?}", { float_f32_a_b_9661(2.75, 0.5) }); r });
    t.one("c2::float_f32_a_powi_3_9671", || { let r = format!("{:?}", { float_f32_a_powi_3_9671(2.75, 0.5) }); r });
    t.one("c2::float_f32_a_log2_9681", || { let r = format!("{:?}", { float_f32_a_log2_9681(2.75, 0.5) }); r });
    t.one("c2::float_f32_a_atan2_b_9691", || { let r = format!("{:?}", { float_f32_a_atan2_b_9691(2.75, 0.5) }); r });
    t.one("c2::float_f32_a_round_9701", || { let r = format!("{:?}", { float_f32_a_round_9701(2.75, 0.5) }); r });
    t.one("c2::float_f32_a_recip_9711", || { let r = format!("{:?}", { float_f32_a_recip_9711(2.75, 0.5) }); r });
    t.one("c2::float_f32_a_max_b_9721", || { let r = format!("{:?}", { float_f32_a_max_b_9721(2.75, 0.5) }); r });
    t.one("c2::float_f32_a_is_finite_9731", || { let r = format!("{:?}", { float_f32_a_is_finite_9731(2.75, 0.5) }); r });
    t.one("c2::float_f32_a_to_bits_9741", || { let r = format!("{:?}", { float_f32_a_to_bits_9741(2.75, 0.5) }); r });
    t.one("c2::float_f32_a_as_i64_as_n_9751", || { let r = format!("{:?}", { float_f32_a_as_i64_as_n_9751(2.75, 0.5) }); r });
    t.one("c2::float_f32_a_0_0_is_infinite_9761", || { let r = format!("{:?}", { float_f32_a_0_0_is_infinite_9761(2.75, 0.5) }); r });
    t.one("c2::float_f32_n_from_2u8_a_9771", || { let r = format!("{:?}", { float_f32_n_from_2u8_a_9771(2.75, 0.5) }); r });
    t.one("c2::float_f32_a_b_iter_cloned_fold_n_neg_i_9781", || { let r = format!("{:?}", { float_f32_a_b_iter_cloned_fold_n_neg_i_9781(2.75, 0.5) }); r });
    t.one("c2::float_f32_let_mut_v_vec_a_b_1_0_v_sort_9791", || { let r = format!("{:?}", { float_f32_let_mut_v_vec_a_b_1_0_v_sort_9791(2.75, 0.5) }); r });
    t.one("c2::dur_a_duration_from_millis_1_9801", || { let r = format!("{:?}", { dur_a_duration_from_millis_1_9801(Duration::from_millis(1500)) }); r });
    t.one("c2::dur_a_is_zero_9811", || { let r = format!("{:?}", { dur_a_is_zero_9811(Duration::from_millis(1500)) }); r });
    t.one("c2::pathb_a_parent_9821", || { let mut p0: PathBuf = PathBuf::from("/a/b/c.rs"); let r = format!("{:?}", { pathb_a_parent_9821(&p0) }); r });
    t.one("c2::pathb_a_extension_and_then_e_e_to__9831", || { let mut p0: PathBuf = PathBuf::from("/a/b/c.rs"); let r = format!("{:?}", { pathb_a_extension_and_then_e_e_to__9831(&p0) }); r });
    t.one("c2::pathb_a_to_str_9841", || { let mut p0: PathBuf = PathBuf::from("/a/b/c.rs"); let r = format!("{:?}", { pathb_a_to_str_9841(&p0) }); r });
    t.one("c2::pathb_a_is_absolute_9851", || { let mut p0: PathBuf = PathBuf::from("/a/b/c.rs"); let r = format!("{:?}", { pathb_a_is_absolute_9851(&p0) }); r });
    t.one("c2::pathb_a_ancestors_count_9861", || { let mut p0: PathBuf = PathBuf::from("/a/b/c.rs"); let r = format!("{:?}", { pathb_a_ancestors_count_9861(&p0) }); r });
    t.one("c2::pathm_a_a_join_q_9872", || { let mut p0: PathBuf = PathBuf::from("/a/b/c.rs"); let r = format!("{:?}", { pathm_a_a_join_q_9872(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::own_s_s_1_9882", || { let mut p0: Own = Own::new(3, "abc"); let r = format!("{:?}", { own_s_s_1_9882(&p0) }); r });
    t.one("c2::own_box_new_s_clone_9892", || { let mut p0: Own = Own::new(3, "abc"); let r = format!("{:?}", { own_box_new_s_clone_9892(&p0) }); r });
    t.one("c2::own_s_s_clear_9902", || { let mut p0: Own = Own::new(3, "abc"); let r = format!("{:?}", { own_s_s_clear_9902(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::own_let_t_mut_s_t_n_5_t_s_push_s_9912", || { let mut p0: Own = Own::new(3, "abc"); let r = format!("{:?}", { own_let_t_mut_s_t_n_5_t_s_push_s_9912(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::own_let_r_rc_new_s_let_q_rc_clon_9922", || { let r = format!("{:?}", { own_let_r_rc_new_s_let_q_rc_clon_9922(Own::new(3, "abc")) }); r });
    t.one("c2::own_matches_k_kind_one_kind_two_9932", || { let mut p0: Kind = Kind::Named { a: 2, b: "bb".to_string() }; let r = format!("{:?}", { own_matches_k_kind_one_kind_two_9932(&p0) }); r });
    t.one("c2::own_std_mem_replace_mut_k_kind_o_9942", || { let mut p0: Kind = Kind::Two(4); let r = format!("{:?}", { own_std_mem_replace_mut_k_kind_o_9942(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::hold_h_x_s_len_9952", || { let mut p0: Holder<Own> = Holder { id: 1, x: Own::new(3, "abc"), name: "nm".to_string() }; let r = format!("{:?}", { hold_h_x_s_len_9952(&p0) }); r });
    t.one("c2::holdm_std_mem_swap_mut_h_x_s_mut_h_9963", || { let mut p0: Holder<Own> = Holder { id: 1, x: Own::new(3, "abc"), name: "nm".to_string() }; let r = format!("{:?}", { holdm_std_mem_swap_mut_h_x_s_mut_h_9963(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::fun_f_own_new_1_x_9973", || { let r = format!("{:?}", { fun_f_own_new_1_x_9973(|o| o.s) }); r });
    t.one("c2::fun_0_n_map_x_x_2_9983", || { let r = format!("{:?}", { fun_0_n_map_x_x_2_9983(5).collect::<Vec<_>>() }); r });
    t.one("c2::arcvec_string_a_iter_map_x_k_sum_i64_in_9993", || { let mut p0: Holder<Arc<Vec<String>>> = Holder { id: 7, x: Arc::new(vec!["cc".to_string(), "a".to_string(), "bé".to_string()]), name: "h".to_string() }; let r = format!("{:?}", { arcvec_string_a_iter_map_x_k_sum_i64_in_9993(&p0) }); r });
    t.one("c2::arcvec_tup_a_last_is_some_in_10003", || { let mut p0: Holder<Arc<Vec<(i32, String)>>> = Holder { id: 7, x: Arc::new(vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string())]), name: "h".to_string() }; let r = format!("{:?}", { arcvec_tup_a_last_is_some_in_10003(&p0) }); r });
    t.one("c2::arcvec_own_let_mut_n_0_for_x_in_a_iter__here_10013", || { let r = format!("{:?}", { arcvec_own_let_mut_n_0_for_x_in_a_iter__here_10013(1) }); r });
    t.one("c2::arcvec_char_a_iter_cloned_collect_vecdeq_in_10023", || { let mut p0: Holder<Arc<Vec<char>>> = Holder { id: 7, x: Arc::new(vec!['c', 'a', 'ß']), name: "h".to_string() }; let r = format!("{:?}", { arcvec_char_a_iter_cloned_collect_vecdeq_in_10023(&p0) }); r });
    t.one("c2::rcvec_f64_a_len_10033", || { let mut p0: Rc<Vec<f64>> = Rc::new(vec![3.5, 1.0, 2.25]); let r = format!("{:?}", { rcvec_f64_a_len_10033(&p0) }); r });
    t.one("c2::rcvec_string_a_first_10043", || { let mut p0: Rc<Vec<String>> = Rc::new(vec!["cc".to_string(), "a".to_string(), "bé".to_string()]); let r = format!("{:?}", { rcvec_string_a_first_10043(&p0) }); r });
    t.one("c2::rcvec_pair_a_2_iter_map_x_k_collect_vec_10053", || { let mut p0: Rc<Vec<Pair>> = Rc::new(vec![Pair(3, 1), Pair(1, 2), Pair(2, 2)]); let r = format!("{:?}", { rcvec_pair_a_2_iter_map_x_k_collect_vec_10053(&p0) }); r });
    t.one("c2::rcvec_text_a_to_vec_10063", || { let mut p0: Rc<Vec<&'static str>> = Rc::new(vec!["cc", "a", "bé"]); let r = format!("{:?}", { rcvec_text_a_to_vec_10063(&p0) }); r });
    t.one("c2::rcvec_odd_a_iter_max_10073", || { let mut p0: Rc<Vec<Odd>> = Rc::new(vec![Odd(3), Odd(-1), Odd(2)]); let r = format!("{:?}", { rcvec_odd_a_iter_max_10073(&p0) }); r });
    t.one("c2::boxvec_text_a_iter_map_x_k_sum_i64_in_10083", || { let mut p0: Holder<Box<Vec<&'static str>>> = Holder { id: 7, x: Box::new(vec!["cc", "a", "bé"]), name: "h".to_string() }; let r = format!("{:?}", { boxvec_text_a_iter_map_x_k_sum_i64_in_10083(&p0) }); r });
    t.one("c2::boxvec_boxed_a_last_is_some_in_10093", || { let mut p0: Holder<Box<Vec<Box<Own>>>> = Holder { id: 7, x: Box::new(vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b"))]), name: "h".to_string() }; let r = format!("{:?}", { boxvec_boxed_a_last_is_some_in_10093(&p0) }); r });
    t.one("c2::boxvec_kind_let_mut_n_0_for_x_in_a_iter__here_10103", || { let r = format!("{:?}", { boxvec_kind_let_mut_n_0_for_x_in_a_iter__here_10103(1) }); r });
    t.one("c2::boxvec_opt_a_iter_cloned_collect_vecdeq_in_10113", || { let mut p0: Holder<Box<Vec<Option<String>>>> = Holder { id: 7, x: Box::new(vec![Some("c".to_string()), None, Some("b".to_string())]), name: "h".to_string() }; let r = format!("{:?}", { boxvec_opt_a_iter_cloned_collect_vecdeq_in_10113(&p0) }); r });
    t.one("c2::arcvec_boxed_let_mut_b_a_clone_b_reverse__10123", || { let mut p0: Arc<Vec<Box<Own>>> = Arc::new(vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b"))]); let r = format!("{:?}", { arcvec_boxed_let_mut_b_a_clone_b_reverse__10123(&p0) }); r });
    t.one("c2::arcvec_i32_let_mut_b_a_clone_b_push_1_b_here_10133", || { let r = format!("{:?}", { arcvec_i32_let_mut_b_a_clone_b_push_1_b_here_10133(1) }); r });
    t.one("c2::arcvec_f64_let_mut_b_a_to_vec_b_truncat_here_10143", || { let r = format!("{:?}", { arcvec_f64_let_mut_b_a_to_vec_b_truncat_here_10143(1) }); r });
    t.one("c2::arcvec_opt_let_b_a_b_len_10153", || { let mut p0: Arc<Vec<Option<String>>> = Arc::new(vec![Some("c".to_string()), None, Some("b".to_string())]); let r = format!("{:?}", { arcvec_opt_let_b_a_b_len_10153(&p0) }); r });
    t.one("c2::rcvec_text_let_mut_b_a_clone_b_reverse__10165", || { let mut p0: Rc<Vec<&'static str>> = Rc::new(vec!["cc", "a", "bé"]); let r = format!("{:?}", { rcvec_text_let_mut_b_a_clone_b_reverse__10165(&p0) }); r });
    t.one("c2::rcvec_odd_let_mut_b_a_clone_b_push_1_b_here_10175", || { let r = format!("{:?}", { rcvec_odd_let_mut_b_a_clone_b_push_1_b_here_10175(1) }); r });
    t.one("c2::rcvec_boxed_let_mut_b_a_to_vec_b_truncat_here_10185", || { let r = format!("{:?}", { rcvec_boxed_let_mut_b_a_to_vec_b_truncat_here_10185(1) }); r });
    t.one("c2::rcvec_kind_let_b_a_b_len_10195", || { let mut p0: Rc<Vec<Kind>> = Rc::new(vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }]); let r = format!("{:?}", { rcvec_kind_let_b_a_b_len_10195(&p0) }); r });
    t.one("c2::boxvec_i32_let_mut_b_a_clone_b_reverse__10207", || { let mut p0: Box<Vec<i32>> = Box::new(vec![3, 1, 2]); let r = format!("{:?}", { boxvec_i32_let_mut_b_a_clone_b_reverse__10207(&p0) }); r });
    t.one("c2::boxvec_f64_let_mut_b_a_clone_b_push_1_b_here_10217", || { let r = format!("{:?}", { boxvec_f64_let_mut_b_a_clone_b_push_1_b_here_10217(1) }); r });
    t.one("c2::boxvec_own_let_mut_b_a_to_vec_b_truncat_10227", || { let mut p0: Box<Vec<Own>> = Box::new(vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b")]); let r = format!("{:?}", { boxvec_own_let_mut_b_a_to_vec_b_truncat_10227(&p0) }); r });
    t.one("c2::boxvec_i32_let_b_a_b_len_here_10237", || { let r = format!("{:?}", { boxvec_i32_let_b_a_b_len_here_10237(1) }); r });
    t.one("c2::arcvec_odd_arc_make_mut_a_push_1_in_10249", || { let mut p0: Holder<Arc<Vec<Odd>>> = Holder { id: 7, x: Arc::new(vec![Odd(3), Odd(-1), Odd(2)]), name: "h".to_string() }; let r = format!("{:?}", { arcvec_odd_arc_make_mut_a_push_1_in_10249(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::arcvec_pair_arc_get_mut_a_map_v_v_pop_fl_in_10259", || { let mut p0: Holder<Arc<Vec<Pair>>> = Holder { id: 7, x: Arc::new(vec![Pair(3, 1), Pair(1, 2), Pair(2, 2)]), name: "h".to_string() }; let r = format!("{:?}", { arcvec_pair_arc_get_mut_a_map_v_v_pop_fl_in_10259(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::rcvec_list_rc_make_mut_a_reverse_10269", || { let mut p0: Rc<Vec<Vec<i32>>> = Rc::new(vec![vec![3, 1], vec![1], vec![2, 2, 2]]); let r = format!("{:?}", { rcvec_list_rc_make_mut_a_reverse_10269(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::rcvec_dur_let_b_a_clone_rc_make_mut_a__here_10279", || { let r = format!("{:?}", { rcvec_dur_let_b_a_clone_rc_make_mut_a__here_10279(1) }); r });
    t.one("c2::boxvec_text_a_reverse_here_10289", || { let r = format!("{:?}", { boxvec_text_a_reverse_here_10289(1) }); r });
    t.one("c2::boxvec_opt_a_pop_10299", || { let mut p0: Box<Vec<Option<String>>> = Box::new(vec![Some("c".to_string()), None, Some("b".to_string())]); let r = format!("{:?}", { boxvec_opt_a_pop_10299(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::boxvec_own_a_iter_mut_for_each_x_x_1_10309", || { let mut p0: Box<Vec<Own>> = Box::new(vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b")]); let r = format!("{:?}", { boxvec_own_a_iter_mut_for_each_x_x_1_10309(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::boxvec_pair_a_vec_2_in_10319", || { let mut p0: Holder<Box<Vec<Pair>>> = Holder { id: 7, x: Box::new(vec![Pair(3, 1), Pair(1, 2), Pair(2, 2)]), name: "h".to_string() }; let r = format!("{:?}", { boxvec_pair_a_vec_2_in_10319(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::boxvec_i32_std_mem_take_mut_a_in_10329", || { let mut p0: Holder<Box<Vec<i32>>> = Holder { id: 7, x: Box::new(vec![3, 1, 2]), name: "h".to_string() }; let r = format!("{:?}", { boxvec_i32_std_mem_take_mut_a_in_10329(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::arcvec_tup_arc_try_unwrap_a_unwrap_10339", || { let r = format!("{:?}", { arcvec_tup_arc_try_unwrap_a_unwrap_10339(Arc::new(vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string())])) }); r });
    t.one("c2::arcvec_u64_arc_unwrap_or_clone_a_10349", || { let r = format!("{:?}", { arcvec_u64_arc_unwrap_or_clone_a_10349(Arc::new(vec![3, 18446744073709551615, 2])) }); r });
    t.one("c2::cellvec_own_a_borrow_iter_map_x_k_sum_i6_here_10359", || { let r = format!("{:?}", { cellvec_own_a_borrow_iter_map_x_k_sum_i6_here_10359(1) }); r });
    t.one("c2::cellvec_pair_a_borrow_iter_cloned_collect_10369", || { let mut p0: RefCell<Vec<Pair>> = RefCell::new(vec![Pair(3, 1), Pair(1, 2), Pair(2, 2)]); let r = format!("{:?}", { cellvec_pair_a_borrow_iter_cloned_collect_10369(&p0) }); r });
    t.one("c2::cellvec_f64_a_borrow_mut_push_1_10379", || { let mut p0: RefCell<Vec<f64>> = RefCell::new(vec![3.5, 1.0, 2.25]); let r = format!("{:?}", { cellvec_f64_a_borrow_mut_push_1_10379(&p0) }); r });
    t.one("c2::cellvec_i32_a_borrow_mut_clear_10389", || { let mut p0: RefCell<Vec<i32>> = RefCell::new(vec![3, 1, 2]); let r = format!("{:?}", { cellvec_i32_a_borrow_mut_clear_10389(&p0) }); r });
    t.one("c2::cellvec_f64_a_borrow_mut_extend_0_1_10399", || { let mut p0: RefCell<Vec<f64>> = RefCell::new(vec![3.5, 1.0, 2.25]); let r = format!("{:?}", { cellvec_f64_a_borrow_mut_extend_0_1_10399(&p0) }); r });
    t.one("c2::cellvec_i32_a_borrow_mut_sort_by_key_x_k_10409", || { let mut p0: RefCell<Vec<i32>> = RefCell::new(vec![3, 1, 2]); let r = format!("{:?}", { cellvec_i32_a_borrow_mut_sort_by_key_x_k_10409(&p0) }); r });
    t.one("c2::cellvec_f64_for_x_in_a_borrow_mut_iter_m_10419", || { let mut p0: RefCell<Vec<f64>> = RefCell::new(vec![3.5, 1.0, 2.25]); let r = format!("{:?}", { cellvec_f64_for_x_in_a_borrow_mut_iter_m_10419(&p0) }); r });
    t.one("c2::cellvec_i32_let_mut_g_a_borrow_mut_g_pus_10429", || { let mut p0: RefCell<Vec<i32>> = RefCell::new(vec![3, 1, 2]); let r = format!("{:?}", { cellvec_i32_let_mut_g_a_borrow_mut_g_pus_10429(&p0) }); r });
    t.one("c2::cellvec_f64_std_mem_replace_mut_a_borrow_10439", || { let mut p0: RefCell<Vec<f64>> = RefCell::new(vec![3.5, 1.0, 2.25]); let r = format!("{:?}", { cellvec_f64_std_mem_replace_mut_a_borrow_10439(&p0) }); r });
    t.one("c2::mutexvec_opt_a_lock_unwrap_len_10449", || { let mut p0: Mutex<Vec<Option<String>>> = Mutex::new(vec![Some("c".to_string()), None, Some("b".to_string())]); let r = format!("{:?}", { mutexvec_opt_a_lock_unwrap_len_10449(&p0) }); r });
    t.one("c2::mutexvec_list_a_lock_unwrap_1_clone_10459", || { let mut p0: Mutex<Vec<Vec<i32>>> = Mutex::new(vec![vec![3, 1], vec![1], vec![2, 2, 2]]); let r = format!("{:?}", { mutexvec_list_a_lock_unwrap_1_clone_10459(&p0) }); r });
    t.one("c2::mutexvec_i32_a_lock_unwrap_first_cloned_10469", || { let mut p0: Mutex<Vec<i32>> = Mutex::new(vec![3, 1, 2]); let r = format!("{:?}", { mutexvec_i32_a_lock_unwrap_first_cloned_10469(&p0) }); r });
    t.one("c2::mutexvec_f64_a_lock_unwrap_pop_10479", || { let mut p0: Mutex<Vec<f64>> = Mutex::new(vec![3.5, 1.0, 2.25]); let r = format!("{:?}", { mutexvec_f64_a_lock_unwrap_pop_10479(&p0) }); r });
    t.one("c2::mutexvec_i32_a_lock_unwrap_retain_x_p_10489", || { let mut p0: Mutex<Vec<i32>> = Mutex::new(vec![3, 1, 2]); let r = format!("{:?}", { mutexvec_i32_a_lock_unwrap_retain_x_p_10489(&p0) }); r });
    t.one("c2::mutexvec_f64_a_lock_unwrap_insert_0_2_10499", || { let mut p0: Mutex<Vec<f64>> = Mutex::new(vec![3.5, 1.0, 2.25]); let r = format!("{:?}", { mutexvec_f64_a_lock_unwrap_insert_0_2_10499(&p0) }); r });
    t.one("c2::mutexvec_i32_if_let_some_x_a_lock_unwrap__10509", || { let mut p0: Mutex<Vec<i32>> = Mutex::new(vec![3, 1, 2]); let r = format!("{:?}", { mutexvec_i32_if_let_some_x_a_lock_unwrap__10509(&p0) }); r });
    t.one("c2::mutexvec_f64_let_g_a_lock_unwrap_let_mut__10519", || { let mut p0: Mutex<Vec<f64>> = Mutex::new(vec![3.5, 1.0, 2.25]); let r = format!("{:?}", { mutexvec_f64_let_g_a_lock_unwrap_let_mut__10519(&p0) }); r });
    t.one("c2::mutexvec_i32_std_mem_take_mut_a_lock_unwr_here_10530", || { let r = format!("{:?}", { mutexvec_i32_std_mem_take_mut_a_lock_unwr_here_10530(1) }); r });
    t.one("c2::mutexvec_f64_a_lock_unwrap_vec_2_in_10540", || { let mut p0: Holder<Mutex<Vec<f64>>> = Holder { id: 7, x: Mutex::new(vec![3.5, 1.0, 2.25]), name: "h".to_string() }; let r = format!("{:?}", { mutexvec_f64_a_lock_unwrap_vec_2_in_10540(&p0) }); r });
    t.one("c2::rcellvec_opt_a_borrow_iter_map_x_k_sum_i6_here_10550", || { let r = format!("{:?}", { rcellvec_opt_a_borrow_iter_map_x_k_sum_i6_here_10550(1) }); r });
    t.one("c2::rcellvec_bool_a_borrow_clone_in_10560", || { let mut p0: Holder<Rc<RefCell<Vec<bool>>>> = Holder { id: 7, x: Rc::new(RefCell::new(vec![true, false, true])), name: "h".to_string() }; let r = format!("{:?}", { rcellvec_bool_a_borrow_clone_in_10560(&p0) }); r });
    t.one("c2::rcellvec_string_a_borrow_mut_push_1_10570", || { let mut p0: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(vec!["cc".to_string(), "a".to_string(), "bé".to_string()])); let r = format!("{:?}", { rcellvec_string_a_borrow_mut_push_1_10570(&p0) }); r });
    t.one("c2::rcellvec_pair_a_borrow_mut_clear_10580", || { let mut p0: Rc<RefCell<Vec<Pair>>> = Rc::new(RefCell::new(vec![Pair(3, 1), Pair(1, 2), Pair(2, 2)])); let r = format!("{:?}", { rcellvec_pair_a_borrow_mut_clear_10580(&p0) }); r });
    t.one("c2::rcellvec_string_a_borrow_mut_extend_0_1_10590", || { let mut p0: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(vec!["cc".to_string(), "a".to_string(), "bé".to_string()])); let r = format!("{:?}", { rcellvec_string_a_borrow_mut_extend_0_1_10590(&p0) }); r });
    t.one("c2::rcellvec_pair_a_borrow_mut_sort_by_key_x_k_10600", || { let mut p0: Rc<RefCell<Vec<Pair>>> = Rc::new(RefCell::new(vec![Pair(3, 1), Pair(1, 2), Pair(2, 2)])); let r = format!("{:?}", { rcellvec_pair_a_borrow_mut_sort_by_key_x_k_10600(&p0) }); r });
    t.one("c2::rcellvec_string_for_x_in_a_borrow_mut_iter_m_10610", || { let mut p0: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(vec!["cc".to_string(), "a".to_string(), "bé".to_string()])); let r = format!("{:?}", { rcellvec_string_for_x_in_a_borrow_mut_iter_m_10610(&p0) }); r });
    t.one("c2::rcellvec_pair_let_mut_g_a_borrow_mut_g_pus_10620", || { let mut p0: Rc<RefCell<Vec<Pair>>> = Rc::new(RefCell::new(vec![Pair(3, 1), Pair(1, 2), Pair(2, 2)])); let r = format!("{:?}", { rcellvec_pair_let_mut_g_a_borrow_mut_g_pus_10620(&p0) }); r });
    t.one("c2::rcellvec_string_std_mem_replace_mut_a_borrow_10630", || { let mut p0: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(vec!["cc".to_string(), "a".to_string(), "bé".to_string()])); let r = format!("{:?}", { rcellvec_string_std_mem_replace_mut_a_borrow_10630(&p0) }); r });
    t.one("c2::arcmutexvec_kind_a_lock_unwrap_len_10640", || { let mut p0: Arc<Mutex<Vec<Kind>>> = Arc::new(Mutex::new(vec![Kind::Two(3), Kind::One])); let r = format!("{:?}", { arcmutexvec_kind_a_lock_unwrap_len_10640(&p0) }); r });
    t.one("c2::arcmutexvec_kind_a_lock_unwrap_1_clone_10650", || { let mut p0: Arc<Mutex<Vec<Kind>>> = Arc::new(Mutex::new(vec![Kind::Two(3), Kind::One])); let r = format!("{:?}", { arcmutexvec_kind_a_lock_unwrap_1_clone_10650(&p0) }); r });
    t.one("c2::arcmutexvec_boxed_a_lock_unwrap_first_cloned_10660", || { let mut p0: Arc<Mutex<Vec<Box<Own>>>> = Arc::new(Mutex::new(vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a"))])); let r = format!("{:?}", { arcmutexvec_boxed_a_lock_unwrap_first_cloned_10660(&p0) }); r });
    t.one("c2::arcmutexvec_string_a_lock_unwrap_pop_10670", || { let mut p0: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(vec!["cc".to_string(), "a".to_string()])); let r = format!("{:?}", { arcmutexvec_string_a_lock_unwrap_pop_10670(&p0) }); r });
    t.one("c2::arcmutexvec_pair_a_lock_unwrap_retain_x_p_10680", || { let mut p0: Arc<Mutex<Vec<Pair>>> = Arc::new(Mutex::new(vec![Pair(3, 1), Pair(1, 2)])); let r = format!("{:?}", { arcmutexvec_pair_a_lock_unwrap_retain_x_p_10680(&p0) }); r });
    t.one("c2::arcmutexvec_string_a_lock_unwrap_insert_0_2_10690", || { let mut p0: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(vec!["cc".to_string(), "a".to_string()])); let r = format!("{:?}", { arcmutexvec_string_a_lock_unwrap_insert_0_2_10690(&p0) }); r });
    t.one("c2::arcmutexvec_pair_if_let_some_x_a_lock_unwrap__10700", || { let mut p0: Arc<Mutex<Vec<Pair>>> = Arc::new(Mutex::new(vec![Pair(3, 1), Pair(1, 2)])); let r = format!("{:?}", { arcmutexvec_pair_if_let_some_x_a_lock_unwrap__10700(&p0) }); r });
    t.one("c2::arcmutexvec_string_let_g_a_lock_unwrap_let_mut__10710", || { let mut p0: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(vec!["cc".to_string(), "a".to_string()])); let r = format!("{:?}", { arcmutexvec_string_let_g_a_lock_unwrap_let_mut__10710(&p0) }); r });
    t.one("c2::arcmutexvec_pair_std_mem_take_mut_a_lock_unwr_10720", || { let mut p0: Arc<Mutex<Vec<Pair>>> = Arc::new(Mutex::new(vec![Pair(3, 1), Pair(1, 2)])); let r = format!("{:?}", { arcmutexvec_pair_std_mem_take_mut_a_lock_unwr_10720(&p0) }); r });
    t.one("c2::arcmutexvec_string_a_lock_unwrap_vec_2_10730", || { let mut p0: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(vec!["cc".to_string(), "a".to_string()])); let r = format!("{:?}", { arcmutexvec_string_a_lock_unwrap_vec_2_10730(&p0) }); r });
    t.one("c2::rwvec_kind_a_read_unwrap_iter_map_x_k_s_10740", || { let mut p0: std::sync::RwLock<Vec<Kind>> = std::sync::RwLock::new(vec![Kind::Two(3), Kind::One]); let r = format!("{:?}", { rwvec_kind_a_read_unwrap_iter_map_x_k_s_10740(&p0) }); r });
    t.one("c2::rwvec_u8_a_read_unwrap_clone_10750", || { let mut p0: std::sync::RwLock<Vec<u8>> = std::sync::RwLock::new(vec![3, 1]); let r = format!("{:?}", { rwvec_u8_a_read_unwrap_clone_10750(&p0) }); r });
    t.one("c2::rwvec_pair_a_write_unwrap_push_1_10760", || { let mut p0: std::sync::RwLock<Vec<Pair>> = std::sync::RwLock::new(vec![Pair(3, 1), Pair(1, 2)]); let r = format!("{:?}", { rwvec_pair_a_write_unwrap_push_1_10760(&p0) }); r });
    t.one("c2::rwvec_string_a_write_unwrap_0_1_10770", || { let mut p0: std::sync::RwLock<Vec<String>> = std::sync::RwLock::new(vec!["cc".to_string(), "a".to_string()]); let r = format!("{:?}", { rwvec_string_a_write_unwrap_0_1_10770(&p0) }); r });
    t.one("c2::rwvec_pair_a_write_unwrap_extend_0_1_10780", || { let mut p0: std::sync::RwLock<Vec<Pair>> = std::sync::RwLock::new(vec![Pair(3, 1), Pair(1, 2)]); let r = format!("{:?}", { rwvec_pair_a_write_unwrap_extend_0_1_10780(&p0) }); r });
    t.one("c2::rwvec_string_a_write_unwrap_drain_count_10790", || { let mut p0: std::sync::RwLock<Vec<String>> = std::sync::RwLock::new(vec!["cc".to_string(), "a".to_string()]); let r = format!("{:?}", { rwvec_string_a_write_unwrap_drain_count_10790(&p0) }); r });
    t.one("c2::rwvec_pair_for_x_in_a_write_unwrap_iter_10800", || { let mut p0: std::sync::RwLock<Vec<Pair>> = std::sync::RwLock::new(vec![Pair(3, 1), Pair(1, 2)]); let r = format!("{:?}", { rwvec_pair_for_x_in_a_write_unwrap_iter_10800(&p0) }); r });
    t.one("c2::rwvec_string_let_mut_g_a_write_unwrap_g_p_10810", || { let mut p0: std::sync::RwLock<Vec<String>> = std::sync::RwLock::new(vec!["cc".to_string(), "a".to_string()]); let r = format!("{:?}", { rwvec_string_let_mut_g_a_write_unwrap_g_p_10810(&p0) }); r });
    t.one("c2::rwvec_pair_std_mem_replace_mut_a_write__10820", || { let mut p0: std::sync::RwLock<Vec<Pair>> = std::sync::RwLock::new(vec![Pair(3, 1), Pair(1, 2)]); let r = format!("{:?}", { rwvec_pair_std_mem_replace_mut_a_write__10820(&p0) }); r });
    t.one("c2::rwvec_char_a_write_unwrap_sort_10830", || { let mut p0: std::sync::RwLock<Vec<char>> = std::sync::RwLock::new(vec!['c', 'a']); let r = format!("{:?}", { rwvec_char_a_write_unwrap_sort_10830(&p0) }); r });
    t.one("c2::rcellvec_text_rc_strong_count_a_here_10840", || { let r = format!("{:?}", { rcellvec_text_rc_strong_count_a_here_10840(1) }); r });
    t.one("c2::arcmutexvec_opt_let_b_arc_clone_a_let_h_move_here_10851", || { let r = format!("{:?}", { arcmutexvec_opt_let_b_arc_clone_a_let_h_move_here_10851(1) }); r });
    t.one("c2::optvec_text_a_as_ref_map_or_0_vec_len_10862", || { let mut p0: Option<Vec<&'static str>> = Some(vec!["cc", "a", "bé"]); let r = format!("{:?}", { optvec_text_a_as_ref_map_or_0_vec_len_10862(&p0) }); r });
    t.one("c2::optvec_tup_a_as_deref_map_v_v_len_here_10872", || { let r = format!("{:?}", { optvec_tup_a_as_deref_map_v_v_len_here_10872(1) }); r });
    t.one("c2::optvec_own_a_as_ref_and_then_v_v_first_10882", || { let mut p0: Option<Vec<Own>> = Some(vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b")]); let r = format!("{:?}", { optvec_own_a_as_ref_and_then_v_v_first_10882(&p0) }); r });
    t.one("c2::optvec_pair_if_let_some_v_a_v_iter_map_x_in_10892", || { let mut p0: Holder<Option<Vec<Pair>>> = Holder { id: 7, x: Some(vec![Pair(3, 1), Pair(1, 2), Pair(2, 2)]), name: "h".to_string() }; let r = format!("{:?}", { optvec_pair_if_let_some_v_a_v_iter_map_x_in_10892(&p0) }); r });
    t.one("c2::optvec_string_a_clone_unwrap_or_default_10902", || { let mut p0: Option<Vec<String>> = Some(vec!["cc".to_string(), "a".to_string(), "bé".to_string()]); let r = format!("{:?}", { optvec_string_a_clone_unwrap_or_default_10902(&p0) }); r });
    t.one("c2::optvec_own_if_let_some_v_a_v_push_1_in_10912", || { let mut p0: Holder<Option<Vec<Own>>> = Holder { id: 7, x: Some(vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b")]), name: "h".to_string() }; let r = format!("{:?}", { optvec_own_if_let_some_v_a_v_push_1_in_10912(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::optvec_tup_a_get_or_insert_with_vec_new_in_10923", || { let mut p0: Holder<Option<Vec<(i32, String)>>> = Holder { id: 7, x: Some(vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string())]), name: "h".to_string() }; let r = format!("{:?}", { optvec_tup_a_get_or_insert_with_vec_new_in_10923(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::optvec_string_if_let_some_v_a_as_mut_v_ret_in_10933", || { let mut p0: Holder<Option<Vec<String>>> = Holder { id: 7, x: Some(vec!["cc".to_string(), "a".to_string(), "bé".to_string()]), name: "h".to_string() }; let r = format!("{:?}", { optvec_string_if_let_some_v_a_as_mut_v_ret_in_10933(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::optvec_pair_a_take_map_v_v_len_10943", || { let mut p0: Option<Vec<Pair>> = Some(vec![Pair(3, 1), Pair(1, 2), Pair(2, 2)]); let r = format!("{:?}", { optvec_pair_a_take_map_v_v_len_10943(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::optvec_i32_a_as_mut_map_v_std_mem_take__here_10953", || { let r = format!("{:?}", { optvec_i32_a_as_mut_map_v_std_mem_take__here_10953(1) }); r });
    t.one("c2::optvec_f64_match_a_some_v_v_clear_none_10963", || { let mut p0: Option<Vec<f64>> = Some(vec![3.5, 1.0, 2.25]); let r = format!("{:?}", { optvec_f64_match_a_some_v_v_clear_none_10963(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::optvec_i32_a_into_iter_flatten_collect__10973", || { let r = format!("{:?}", { optvec_i32_a_into_iter_flatten_collect__10973(Some(vec![3, 1, 2])) }); r });
    t.one("c2::optvec_pair_a_and_then_v_v_into_iter_nex_here_10983", || { let r = format!("{:?}", { optvec_pair_a_and_then_v_v_into_iter_nex_here_10983(1) }); r });
    t.one("c2::okvec_own_a_as_ref_map_v_v_len_unwrap__here_10993", || { let r = format!("{:?}", { okvec_own_a_as_ref_map_v_v_len_unwrap__here_10993(1) }); r });
    t.one("c2::okvec_tup_a_iter_flatten_count_11003", || { let mut p0: Result<Vec<(i32, String)>, String> = Ok(vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string())]); let r = format!("{:?}", { okvec_tup_a_iter_flatten_count_11003(&p0) }); r });
    t.one("c2::okvec_string_if_let_ok_v_a_v_push_1_11013", || { let mut p0: Result<Vec<String>, String> = Ok(vec!["cc".to_string(), "a".to_string(), "bé".to_string()]); let r = format!("{:?}", { okvec_string_if_let_ok_v_a_v_push_1_11013(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::okvec_f64_a_as_mut_map_v_v_pop_is_ok_in_11023", || { let mut p0: Holder<Result<Vec<f64>, String>> = Holder { id: 7, x: Ok(vec![3.5, 1.0, 2.25]), name: "h".to_string() }; let r = format!("{:?}", { okvec_f64_a_as_mut_map_v_v_pop_is_ok_in_11023(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::okvec_i32_let_mut_v_a_v_reverse_ok_v_here_11033", || { let r = format!("{:?}", { okvec_i32_let_mut_v_a_v_reverse_ok_v_here_11033(1) }); r });
    t.one("c2::mapvec_tup_a_a_len_11043", || { let mut p0: BTreeMap<String, Vec<(i32, String)>> = BTreeMap::from([("a".to_string(), vec![(3, "c".to_string()), (1, "a".to_string())]), ("b".to_string(), vec![])]); let r = format!("{:?}", { mapvec_tup_a_a_len_11043(&p0) }); r });
    t.one("c2::mapvec_string_a_get_a_map_v_v_len_here_11053", || { let r = format!("{:?}", { mapvec_string_a_get_a_map_v_v_len_here_11053(1) }); r });
    t.one("c2::mapvec_pair_a_values_flatten_count_in_11063", || { let mut p0: Holder<BTreeMap<String, Vec<Pair>>> = Holder { id: 7, x: BTreeMap::from([("a".to_string(), vec![Pair(3, 1), Pair(1, 2)]), ("b".to_string(), vec![])]), name: "h".to_string() }; let r = format!("{:?}", { mapvec_pair_a_values_flatten_count_in_11063(&p0) }); r });
    t.one("c2::mapvec_i32_a_values_map_v_v_len_max_in_11073", || { let mut p0: Holder<BTreeMap<String, Vec<i32>>> = Holder { id: 7, x: BTreeMap::from([("a".to_string(), vec![3, 1]), ("b".to_string(), vec![])]), name: "h".to_string() }; let r = format!("{:?}", { mapvec_i32_a_values_map_v_v_len_max_in_11073(&p0) }); r });
    t.one("c2::mapvec_f64_a_values_flat_map_v_v_iter_m_11083", || { let mut p0: BTreeMap<String, Vec<f64>> = BTreeMap::from([("a".to_string(), vec![3.5, 1.0]), ("b".to_string(), vec![])]); let r = format!("{:?}", { mapvec_f64_a_values_flat_map_v_v_iter_m_11083(&p0) }); r });
    t.one("c2::mapvec_boxed_let_mut_n_0_for_k_v_in_a_for_here_11093", || { let r = format!("{:?}", { mapvec_boxed_let_mut_n_0_for_k_v_in_a_for_here_11093(1) }); r });
    t.one("c2::mapvec_text_a_entry_a_to_string_or_defau_here_11103", || { let r = format!("{:?}", { mapvec_text_a_entry_a_to_string_or_defau_here_11103(1) }); r });
    t.one("c2::mapvec_opt_a_entry_c_to_string_or_inser_11113", || { let mut p0: BTreeMap<String, Vec<Option<String>>> = BTreeMap::from([("a".to_string(), vec![Some("c".to_string()), None]), ("b".to_string(), vec![])]); let r = format!("{:?}", { mapvec_opt_a_entry_c_to_string_or_inser_11113(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::mapvec_own_a_get_mut_a_unwrap_push_2_11123", || { let mut p0: BTreeMap<String, Vec<Own>> = BTreeMap::from([("a".to_string(), vec![Own::new(3, "c"), Own::new(1, "a")]), ("b".to_string(), vec![])]); let r = format!("{:?}", { mapvec_own_a_get_mut_a_unwrap_push_2_11123(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::mapvec_tup_if_let_some_v_a_get_mut_a_v__11134", || { let mut p0: BTreeMap<String, Vec<(i32, String)>> = BTreeMap::from([("a".to_string(), vec![(3, "c".to_string()), (1, "a".to_string())]), ("b".to_string(), vec![])]); let r = format!("{:?}", { mapvec_tup_if_let_some_v_a_get_mut_a_v__11134(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::mapvec_string_for___v_in_a_iter_mut_v_reve_11144", || { let mut p0: BTreeMap<String, Vec<String>> = BTreeMap::from([("a".to_string(), vec!["cc".to_string(), "a".to_string()]), ("b".to_string(), vec![])]); let r = format!("{:?}", { mapvec_string_for___v_in_a_iter_mut_v_reve_11144(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::mapvec_f64_a_retain___v_v_is_empty_in_11154", || { let mut p0: Holder<BTreeMap<String, Vec<f64>>> = Holder { id: 7, x: BTreeMap::from([("a".to_string(), vec![3.5, 1.0]), ("b".to_string(), vec![])]), name: "h".to_string() }; let r = format!("{:?}", { mapvec_f64_a_retain___v_v_is_empty_in_11154(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::mapvec_boxed_a_remove_a_map_v_v_len_in_11164", || { let mut p0: Holder<BTreeMap<String, Vec<Box<Own>>>> = Holder { id: 7, x: BTreeMap::from([("a".to_string(), vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a"))]), ("b".to_string(), vec![])]), name: "h".to_string() }; let r = format!("{:?}", { mapvec_boxed_a_remove_a_map_v_v_len_in_11164(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::mapvec_kind_a_get_mut_a_and_then_v_v_pop_in_11174", || { let mut p0: Holder<BTreeMap<String, Vec<Kind>>> = Holder { id: 7, x: BTreeMap::from([("a".to_string(), vec![Kind::Two(3), Kind::One]), ("b".to_string(), vec![])]), name: "h".to_string() }; let r = format!("{:?}", { mapvec_kind_a_get_mut_a_and_then_v_v_pop_in_11174(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::mapvec_boxed_a_into_iter_map_k_v_v_len_k__here_11184", || { let r = format!("{:?}", { mapvec_boxed_a_into_iter_map_k_v_v_len_k__here_11184(1) }); r });
    t.one("c2::mapopt_kind_a_values_flatten_count_in_11194", || { let mut p0: Holder<BTreeMap<i32, Option<Kind>>> = Holder { id: 7, x: BTreeMap::from([(1, Some(Kind::Two(3))), (2, None)]), name: "h".to_string() }; let r = format!("{:?}", { mapopt_kind_a_values_flatten_count_in_11194(&p0) }); r });
    t.one("c2::mapopt_boxed_a_get_2_unwrap_is_none_11204", || { let mut p0: BTreeMap<i32, Option<Box<Own>>> = BTreeMap::from([(1, Some(Box::new(Own::new(3, "c")))), (2, None)]); let r = format!("{:?}", { mapopt_boxed_a_get_2_unwrap_is_none_11204(&p0) }); r });
    t.one("c2::mapopt_text_a_iter_filter___x_x_is_none__here_11214", || { let r = format!("{:?}", { mapopt_text_a_iter_filter___x_x_is_none__here_11214(1) }); r });
    t.one("c2::mapopt_own_a_get_1_cloned_flatten_here_11224", || { let r = format!("{:?}", { mapopt_own_a_get_1_cloned_flatten_here_11224(1) }); r });
    t.one("c2::mapopt_boxed_a_get_mut_1_unwrap_take_11234", || { let mut p0: BTreeMap<i32, Option<Box<Own>>> = BTreeMap::from([(1, Some(Box::new(Own::new(3, "c")))), (2, None)]); let r = format!("{:?}", { mapopt_boxed_a_get_mut_1_unwrap_take_11234(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::mapopt_text_if_let_some_x_a_get_mut_2_x__11244", || { let mut p0: BTreeMap<i32, Option<&'static str>> = BTreeMap::from([(1, Some("cc")), (2, None)]); let r = format!("{:?}", { mapopt_text_if_let_some_x_a_get_mut_2_x__11244(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::mapopt_opt_a_retain___x_x_is_some_11255", || { let mut p0: BTreeMap<i32, Option<Option<String>>> = BTreeMap::from([(1, Some(Some("c".to_string()))), (2, None)]); let r = format!("{:?}", { mapopt_opt_a_retain___x_x_is_some_11255(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vectup_text_a_iter_find_s___s_y_map___x__11265", || { let mut p0: Vec<(String, &'static str)> = vec![("x".to_string(), "cc"), ("y".to_string(), "a"), ("x".to_string(), "bé")]; let r = format!("{:?}", { vectup_text_a_iter_find_s___s_y_map___x__11265(&p0) }); r });
    t.one("c2::vectup_opt_a_iter_filter_s___s_x_count_in_11275", || { let mut p0: Holder<Vec<(String, Option<String>)>> = Holder { id: 7, x: vec![("x".to_string(), Some("c".to_string())), ("y".to_string(), None), ("x".to_string(), Some("b".to_string()))], name: "h".to_string() }; let r = format!("{:?}", { vectup_opt_a_iter_filter_s___s_x_count_in_11275(&p0) }); r });
    t.one("c2::vectup_kind_a_iter_position_p_p_0_starts_11285", || { let mut p0: Vec<(String, Kind)> = vec![("x".to_string(), Kind::Two(3)), ("y".to_string(), Kind::One), ("x".to_string(), Kind::Named { a: 2, b: "b".to_string() })]; let r = format!("{:?}", { vectup_kind_a_iter_position_p_p_0_starts_11285(&p0) }); r });
    t.one("c2::vectup_boxed_let_mut_m_btreemap_str_vec_t_11295", || { let mut p0: Vec<(String, Box<Own>)> = vec![("x".to_string(), Box::new(Own::new(3, "c"))), ("y".to_string(), Box::new(Own::new(1, "a"))), ("x".to_string(), Box::new(Own::new(2, "b")))]; let r = format!("{:?}", { vectup_boxed_let_mut_m_btreemap_str_vec_t_11295(&p0) }); r });
    t.one("c2::vectup_tup_a_iter_cloned_unzip_string_t_11305", || { let mut p0: Vec<(String, (i32, String))> = vec![("x".to_string(), (3, "c".to_string())), ("y".to_string(), (1, "a".to_string())), ("x".to_string(), (2, "b".to_string()))]; let r = format!("{:?}", { vectup_tup_a_iter_cloned_unzip_string_t_11305(&p0) }); r });
    t.one("c2::vectup_pair_a_push_z_to_string_1_here_11315", || { let r = format!("{:?}", { vectup_pair_a_push_z_to_string_1_here_11315(1) }); r });
    t.one("c2::vectup_string_a_0_1_2_11325", || { let mut p0: Vec<(String, String)> = vec![("x".to_string(), "cc".to_string()), ("y".to_string(), "a".to_string()), ("x".to_string(), "bé".to_string())]; let r = format!("{:?}", { vectup_string_a_0_1_2_11325(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vectup_f64_for_s_x_in_a_iter_mut_s_push_11335", || { let mut p0: Vec<(String, f64)> = vec![("x".to_string(), 3.5), ("y".to_string(), 1.0), ("x".to_string(), 2.25)]; let r = format!("{:?}", { vectup_f64_for_s_x_in_a_iter_mut_s_push_11335(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vectup_boxed_if_let_some_s_x_a_last_mut_s_in_11345", || { let mut p0: Holder<Vec<(String, Box<Own>)>> = Holder { id: 7, x: vec![("x".to_string(), Box::new(Own::new(3, "c"))), ("y".to_string(), Box::new(Own::new(1, "a"))), ("x".to_string(), Box::new(Own::new(2, "b")))], name: "h".to_string() }; let r = format!("{:?}", { vectup_boxed_if_let_some_s_x_a_last_mut_s_in_11345(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vectup_text_a_retain_s___s_x_in_11355", || { let mut p0: Holder<Vec<(String, &'static str)>> = Holder { id: 7, x: vec![("x".to_string(), "cc"), ("y".to_string(), "a"), ("x".to_string(), "bé")], name: "h".to_string() }; let r = format!("{:?}", { vectup_text_a_retain_s___s_x_in_11355(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vectup_opt_a_dedup_by_x_y_x_0_y_0_11365", || { let mut p0: Vec<(String, Option<String>)> = vec![("x".to_string(), Some("c".to_string())), ("y".to_string(), None), ("x".to_string(), Some("b".to_string()))]; let r = format!("{:?}", { vectup_opt_a_dedup_by_x_y_x_0_y_0_11365(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vectup_own_a_swap_remove_0_0_here_11375", || { let r = format!("{:?}", { vectup_own_a_swap_remove_0_0_here_11375(1) }); r });
    t.one("c2::vectup_pair_a_into_iter_map_s_x_x_s_coll_here_11385", || { let r = format!("{:?}", { vectup_pair_a_into_iter_map_s_x_x_s_coll_here_11385(1) }); r });
    t.one("c2::vectup_own_a_into_iter_unzip_____vec____here_11395", || { let r = format!("{:?}", { vectup_own_a_into_iter_unzip_____vec____here_11395(1) }); r });
    t.one("c2::vecarc_opt_a_iter_map_x_let_x_x_k_sum_i_here_11405", || { let r = format!("{:?}", { vecarc_opt_a_iter_map_x_let_x_x_k_sum_i_here_11405(1) }); r });
    t.one("c2::vecarc_text_a_0_as_ref_in_11415", || { let mut p0: Holder<Vec<Arc<&'static str>>> = Holder { id: 7, x: vec![Arc::new("cc"), Arc::new("a")], name: "h".to_string() }; let r = format!("{:?}", { vecarc_text_a_0_as_ref_in_11415(&p0) }); r });
    t.one("c2::vecarc_opt_a_1_in_11425", || { let mut p0: Holder<Vec<Arc<Option<String>>>> = Holder { id: 7, x: vec![Arc::new(Some("c".to_string())), Arc::new(None)], name: "h".to_string() }; let r = format!("{:?}", { vecarc_opt_a_1_in_11425(&p0) }); r });
    t.one("c2::vecarc_opt_a_iter_map_x_x_clone_collect_11435", || { let mut p0: Vec<Arc<Option<String>>> = vec![Arc::new(Some("c".to_string())), Arc::new(None)]; let r = format!("{:?}", { vecarc_opt_a_iter_map_x_x_clone_collect_11435(&p0) }); r });
    t.one("c2::vecarc_arr_a_0_clone_in_11445", || { let mut p0: Holder<Vec<Arc<[u8; 2]>>> = Holder { id: 7, x: vec![Arc::new([3, 1]), Arc::new([1, 0])], name: "h".to_string() }; let r = format!("{:?}", { vecarc_arr_a_0_clone_in_11445(&p0) }); r });
    t.one("c2::vecarc_usize_a_0_0_in_11455", || { let mut p0: Holder<Vec<Arc<usize>>> = Holder { id: 7, x: vec![Arc::new(3), Arc::new(1)], name: "h".to_string() }; let r = format!("{:?}", { vecarc_usize_a_0_0_in_11455(&p0) }); r });
    t.one("c2::vecbox_tup_a_iter_map_x_let_x_x_k_sum_i_11465", || { let mut p0: Vec<Box<(i32, String)>> = vec![Box::new((3, "c".to_string())), Box::new((1, "a".to_string()))]; let r = format!("{:?}", { vecbox_tup_a_iter_map_x_let_x_x_k_sum_i_11465(&p0) }); r });
    t.one("c2::vecbox_own_a_iter_any_x_let_x_x_p_11475", || { let mut p0: Vec<Box<Own>> = vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a"))]; let r = format!("{:?}", { vecbox_own_a_iter_any_x_let_x_x_p_11475(&p0) }); r });
    t.one("c2::vecbox_tup_a_1_11485", || { let mut p0: Vec<Box<(i32, String)>> = vec![Box::new((3, "c".to_string())), Box::new((1, "a".to_string()))]; let r = format!("{:?}", { vecbox_tup_a_1_11485(&p0) }); r });
    t.one("c2::vecbox_i32_a_iter_map_x_x_clone_collect_here_11495", || { let r = format!("{:?}", { vecbox_i32_a_iter_map_x_x_clone_collect_here_11495(1) }); r });
    t.one("c2::vecbox_bool_a_0_clone_11505", || { let mut p0: Vec<Box<bool>> = vec![Box::new(true), Box::new(false)]; let r = format!("{:?}", { vecbox_bool_a_0_clone_11505(&p0) }); r });
    t.one("c2::vecbox_string_let_mut_n_0_for_x_in_a_let_x_11515", || { let mut p0: Vec<Box<String>> = vec![Box::new("cc".to_string()), Box::new("a".to_string())]; let r = format!("{:?}", { vecbox_string_let_mut_n_0_for_x_in_a_let_x_11515(&p0) }); r });
    t.one("c2::vecarc_f64_a_push_arc_new_1_in_11525", || { let mut p0: Holder<Vec<Arc<f64>>> = Holder { id: 7, x: vec![Arc::new(3.5), Arc::new(1.0)], name: "h".to_string() }; let r = format!("{:?}", { vecarc_f64_a_push_arc_new_1_in_11525(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vecarc_boxed_a_0_arc_new_2_in_11535", || { let mut p0: Holder<Vec<Arc<Box<Own>>>> = Holder { id: 7, x: vec![Arc::new(Box::new(Own::new(3, "c"))), Arc::new(Box::new(Own::new(1, "a")))], name: "h".to_string() }; let r = format!("{:?}", { vecarc_boxed_a_0_arc_new_2_in_11535(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vecarc_kind_a_retain_x_let_x_x_p_11545", || { let mut p0: Vec<Arc<Kind>> = vec![Arc::new(Kind::Two(3)), Arc::new(Kind::One)]; let r = format!("{:?}", { vecarc_kind_a_retain_x_let_x_x_p_11545(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vecarc_opt_a_pop_map_x_arc_strong_count_here_11555", || { let r = format!("{:?}", { vecarc_opt_a_pop_map_x_arc_strong_count_here_11555(1) }); r });
    t.one("c2::vecbox_own_a_push_box_new_1_here_11565", || { let r = format!("{:?}", { vecbox_own_a_push_box_new_1_here_11565(1) }); r });
    t.one("c2::vecbox_tup_a_pop_map_x_x_11575", || { let mut p0: Vec<Box<(i32, String)>> = vec![Box::new((3, "c".to_string())), Box::new((1, "a".to_string()))]; let r = format!("{:?}", { vecbox_tup_a_pop_map_x_x_11575(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vecbox_string_a_swap_0_1_11585", || { let mut p0: Vec<Box<String>> = vec![Box::new("cc".to_string()), Box::new("a".to_string())]; let r = format!("{:?}", { vecbox_string_a_swap_0_1_11585(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vecbox_f64_a_reverse_in_11595", || { let mut p0: Holder<Vec<Box<f64>>> = Holder { id: 7, x: vec![Box::new(3.5), Box::new(1.0)], name: "h".to_string() }; let r = format!("{:?}", { vecbox_f64_a_reverse_in_11595(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vecbox_i32_a_into_iter_map_x_x_collect__here_11605", || { let r = format!("{:?}", { vecbox_i32_a_into_iter_map_x_x_collect__here_11605(1) }); r });
    t.one("c2::holdvec_f64_a_x_iter_map_x_k_sum_i64_a_i_11615", || { let mut p0: Holder<Vec<f64>> = Holder { id: 1, x: vec![3.5, 1.0, 2.25], name: "n".to_string() }; let r = format!("{:?}", { holdvec_f64_a_x_iter_map_x_k_sum_i64_a_i_11615(&p0) }); r });
    t.one("c2::holdvec_i32_a_x_1_11625", || { let mut p0: Holder<Vec<i32>> = Holder { id: 1, x: vec![3, 1, 2], name: "n".to_string() }; let r = format!("{:?}", { holdvec_i32_a_x_1_11625(&p0) }); r });
    t.one("c2::holdvec_char_a_x_clone_11637", || { let mut p0: Holder<Vec<char>> = Holder { id: 1, x: vec!['c', 'a', 'ß'], name: "n".to_string() }; let r = format!("{:?}", { holdvec_char_a_x_clone_11637(&p0) }); r });
    t.one("c2::holdvec_opt_a_x_push_1_11647", || { let mut p0: Holder<Vec<Option<String>>> = Holder { id: 1, x: vec![Some("c".to_string()), None, Some("b".to_string())], name: "n".to_string() }; let r = format!("{:?}", { holdvec_opt_a_x_push_1_11647(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::holdvec_own_std_mem_take_mut_a_x_11657", || { let mut p0: Holder<Vec<Own>> = Holder { id: 1, x: vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b")], name: "n".to_string() }; let r = format!("{:?}", { holdvec_own_std_mem_take_mut_a_x_11657(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::holdvec_pair_a_x_vec_in_11667", || { let mut p0: Holder<Holder<Vec<Pair>>> = Holder { id: 7, x: Holder { id: 1, x: vec![Pair(3, 1), Pair(1, 2), Pair(2, 2)], name: "n".to_string() }, name: "h".to_string() }; let r = format!("{:?}", { holdvec_pair_a_x_vec_in_11667(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::holdvec_i32_let_l_mut_a_x_l_push_1_a_id__in_11677", || { let mut p0: Holder<Holder<Vec<i32>>> = Holder { id: 7, x: Holder { id: 1, x: vec![3, 1, 2], name: "n".to_string() }, name: "h".to_string() }; let r = format!("{:?}", { holdvec_i32_let_l_mut_a_x_l_push_1_a_id__in_11677(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::holdvec_f64_for_x_in_mut_a_x_x_0_in_11687", || { let mut p0: Holder<Holder<Vec<f64>>> = Holder { id: 7, x: Holder { id: 1, x: vec![3.5, 1.0, 2.25], name: "n".to_string() }, name: "h".to_string() }; let r = format!("{:?}", { holdvec_f64_for_x_in_mut_a_x_x_0_in_11687(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::holdvec_boxed_for_x_in_a_x_iter_mut_x_0_a__in_11697", || { let mut p0: Holder<Holder<Vec<Box<Own>>>> = Holder { id: 7, x: Holder { id: 1, x: vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b"))], name: "n".to_string() }, name: "h".to_string() }; let r = format!("{:?}", { holdvec_boxed_for_x_in_a_x_iter_mut_x_0_a__in_11697(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::holdvec_kind_a_x_drain_1_for_each___a_id__11707", || { let mut p0: Holder<Vec<Kind>> = Holder { id: 1, x: vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }], name: "n".to_string() }; let r = format!("{:?}", { holdvec_kind_a_x_drain_1_for_each___a_id__11707(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::holdvec_boxed_if_a_x_len_2_a_x_truncate_1__11719", || { let mut p0: Holder<Vec<Box<Own>>> = Holder { id: 1, x: vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b"))], name: "n".to_string() }; let r = format!("{:?}", { holdvec_boxed_if_a_x_len_2_a_x_truncate_1__11719(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::holdvec_kind_a_x_11729", || { let r = format!("{:?}", { holdvec_kind_a_x_11729(Holder { id: 1, x: vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }], name: "n".to_string() }) }); r });
    t.one("c2::holdvec_i32_a_x_into_iter_last_11739", || { let r = format!("{:?}", { holdvec_i32_a_x_into_iter_last_11739(Holder { id: 1, x: vec![3, 1, 2], name: "n".to_string() }) }); r });
    t.one("c2::holdvec_pair_holder_id_5_a_here_11749", || { let r = format!("{:?}", { holdvec_pair_holder_id_5_a_here_11749(1) }); r });
    t.one("c2::vechold_string_a_iter_map_h_let_x_h_x_k_sum_11759", || { let mut p0: Vec<Holder<String>> = vec![Holder { id: 1, x: "cc".to_string(), name: "n".to_string() }, Holder { id: 2, x: "a".to_string(), name: "m".to_string() }]; let r = format!("{:?}", { vechold_string_a_iter_map_h_let_x_h_x_k_sum_11759(&p0) }); r });
    t.one("c2::vechold_pair_a_1_name_as_str_11769", || { let mut p0: Vec<Holder<Pair>> = vec![Holder { id: 1, x: Pair(3, 1), name: "n".to_string() }, Holder { id: 2, x: Pair(1, 2), name: "m".to_string() }]; let r = format!("{:?}", { vechold_pair_a_1_name_as_str_11769(&p0) }); r });
    t.one("c2::vechold_own_a_iter_map_h_h_name_clone_co_11779", || { let mut p0: Vec<Holder<Own>> = vec![Holder { id: 1, x: Own::new(3, "c"), name: "n".to_string() }, Holder { id: 2, x: Own::new(1, "a"), name: "m".to_string() }]; let r = format!("{:?}", { vechold_own_a_iter_map_h_h_name_clone_co_11779(&p0) }); r });
    t.one("c2::vechold_tup_a_iter_max_by_key_h_h_id_map_11789", || { let mut p0: Vec<Holder<(i32, String)>> = vec![Holder { id: 1, x: (3, "c".to_string()), name: "n".to_string() }, Holder { id: 2, x: (1, "a".to_string()), name: "m".to_string() }]; let r = format!("{:?}", { vechold_tup_a_iter_max_by_key_h_h_id_map_11789(&p0) }); r });
    t.one("c2::vechold_string_a_iter_map_h_h_name_as_str_h_here_11799", || { let r = format!("{:?}", { vechold_string_a_iter_map_h_h_name_as_str_h_here_11799(1) }); r });
    t.one("c2::vechold_pair_a_0_x_2_11809", || { let mut p0: Vec<Holder<Pair>> = vec![Holder { id: 1, x: Pair(3, 1), name: "n".to_string() }, Holder { id: 2, x: Pair(1, 2), name: "m".to_string() }]; let r = format!("{:?}", { vechold_pair_a_0_x_2_11809(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vechold_i32_for_h_in_a_iter_mut_h_id_2_11819", || { let mut p0: Vec<Holder<i32>> = vec![Holder { id: 1, x: 3, name: "n".to_string() }, Holder { id: 2, x: 1, name: "m".to_string() }]; let r = format!("{:?}", { vechold_i32_for_h_in_a_iter_mut_h_id_2_11819(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vechold_kind_for_h_in_a_iter_mut_h_x_1_h__in_11829", || { let mut p0: Holder<Vec<Holder<Kind>>> = Holder { id: 7, x: vec![Holder { id: 1, x: Kind::Two(3), name: "n".to_string() }, Holder { id: 2, x: Kind::One, name: "m".to_string() }], name: "h".to_string() }; let r = format!("{:?}", { vechold_kind_for_h_in_a_iter_mut_h_x_1_h__in_11829(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vechold_opt_if_let_some_h_a_iter_mut_fin_in_11839", || { let mut p0: Holder<Vec<Holder<Option<String>>>> = Holder { id: 7, x: vec![Holder { id: 1, x: Some("c".to_string()), name: "n".to_string() }, Holder { id: 2, x: None, name: "m".to_string() }], name: "h".to_string() }; let r = format!("{:?}", { vechold_opt_if_let_some_h_a_iter_mut_fin_in_11839(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vechold_text_a_sort_by_x_y_y_id_cmp_x_id_11849", || { let mut p0: Vec<Holder<&'static str>> = vec![Holder { id: 1, x: "cc", name: "n".to_string() }, Holder { id: 2, x: "a", name: "m".to_string() }]; let r = format!("{:?}", { vechold_text_a_sort_by_x_y_y_id_cmp_x_id_11849(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::vechold_tup_a_retain_h_h_id_1_here_11859", || { let r = format!("{:?}", { vechold_tup_a_retain_h_h_id_1_here_11859(1) }); r });
    t.one("c2::vechold_string_a_remove_0_x_here_11869", || { let r = format!("{:?}", { vechold_string_a_remove_0_x_here_11869(1) }); r });
    t.one("c2::vechold_pair_let_h_mut_a_1_h_id_7_h_x_0_h_here_11879", || { let r = format!("{:?}", { vechold_pair_let_h_mut_a_1_h_id_7_h_x_0_h_here_11879(1) }); r });
    t.one("c2::vechold_i32_std_mem_replace_mut_a_0_x_1_here_11889", || { let r = format!("{:?}", { vechold_i32_std_mem_replace_mut_a_0_x_1_here_11889(1) }); r });
    t.one("c2::vechold_pair_a_into_iter_map_h_h_id_h_nam_11899", || { let r = format!("{:?}", { vechold_pair_a_into_iter_map_h_h_id_h_nam_11899(vec![Holder { id: 1, x: Pair(3, 1), name: "n".to_string() }, Holder { id: 2, x: Pair(1, 2), name: "m".to_string() }]) }); r });
    t.one("c2::arcmap_own_a_get_1_11909", || { let mut p0: Arc<BTreeMap<i32, Own>> = Arc::new(BTreeMap::from([(1, Own::new(3, "c")), (2, Own::new(1, "a"))])); let r = format!("{:?}", { arcmap_own_a_get_1_11909(&p0) }); r });
    t.one("c2::arcmap_tup_a_len_here_11919", || { let r = format!("{:?}", { arcmap_tup_a_len_here_11919(1) }); r });
    t.one("c2::arcmap_string_a_contains_key_3_here_11929", || { let r = format!("{:?}", { arcmap_string_a_contains_key_3_here_11929(1) }); r });
    t.one("c2::arcmap_pair_a_2_in_11939", || { let mut p0: Holder<Arc<BTreeMap<i32, Pair>>> = Holder { id: 7, x: Arc::new(BTreeMap::from([(1, Pair(3, 1)), (2, Pair(1, 2))])), name: "h".to_string() }; let r = format!("{:?}", { arcmap_pair_a_2_in_11939(&p0) }); r });
    t.one("c2::arcmap_tup_let_mut_b_btreemap_clone_a_b_in_11950", || { let mut p0: Holder<Arc<BTreeMap<i32, (i32, String)>>> = Holder { id: 7, x: Arc::new(BTreeMap::from([(1, (3, "c".to_string())), (2, (1, "a".to_string()))])), name: "h".to_string() }; let r = format!("{:?}", { arcmap_tup_let_mut_b_btreemap_clone_a_b_in_11950(&p0) }); r });
    t.one("c2::arcmap_rc_arc_make_mut_a_insert_5_1_is_in_11960", || { let mut p0: Holder<Arc<BTreeMap<i32, Rc<Own>>>> = Holder { id: 7, x: Arc::new(BTreeMap::from([(1, Rc::new(Own::new(3, "c"))), (2, Rc::new(Own::new(1, "a")))])), name: "h".to_string() }; let r = format!("{:?}", { arcmap_rc_arc_make_mut_a_insert_5_1_is_in_11960(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::tupvec_boxed_a_0_len_a_1_in_11970", || { let mut p0: Holder<(Vec<Box<Own>>, usize)> = Holder { id: 7, x: (vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b"))], 3), name: "h".to_string() }; let r = format!("{:?}", { tupvec_boxed_a_0_len_a_1_in_11970(&p0) }); r });
    t.one("c2::tupvec_kind_let_l_n_a_l_len_n_in_11981", || { let mut p0: Holder<(Vec<Kind>, usize)> = Holder { id: 7, x: (vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }], 3), name: "h".to_string() }; let r = format!("{:?}", { tupvec_kind_let_l_n_a_l_len_n_in_11981(&p0) }); r });
    t.one("c2::tupvec_i32_a_0_push_1_11992", || { let mut p0: (Vec<i32>, usize) = (vec![3, 1, 2], 3); let r = format!("{:?}", { tupvec_i32_a_0_push_1_11992(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::tupvec_kind_a_1_1_here_12002", || { let r = format!("{:?}", { tupvec_kind_a_1_1_here_12002(1) }); r });
    t.one("c2::tupvec_boxed_a_0_0_2_in_12014", || { let mut p0: Holder<(Vec<Box<Own>>, usize)> = Holder { id: 7, x: (vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b"))], 3), name: "h".to_string() }; let r = format!("{:?}", { tupvec_boxed_a_0_0_2_in_12014(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::tupvec_kind_a_0_12024", || { let r = format!("{:?}", { tupvec_kind_a_0_12024((vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }], 3)) }); r });
    t.one("c2::tupvec_i32_let_l___a_l_12034", || { let r = format!("{:?}", { tupvec_i32_let_l___a_l_12034((vec![3, 1, 2], 3)) }); r });
    t.one("c2::optopt_kind_a_is_some_in_12044", || { let mut p0: Holder<Option<Option<Kind>>> = Holder { id: 7, x: Some(Some(Kind::Two(3))), name: "h".to_string() }; let r = format!("{:?}", { optopt_kind_a_is_some_in_12044(&p0) }); r });
    t.one("c2::optopt_boxed_a_as_ref_and_then_x_x_as_ref_12054", || { let mut p0: Option<Option<Box<Own>>> = Some(Some(Box::new(Own::new(3, "c")))); let r = format!("{:?}", { optopt_boxed_a_as_ref_and_then_x_x_as_ref_12054(&p0) }); r });
    t.one("c2::optopt_text_match_a_some_some_x_k_some_n_here_12064", || { let r = format!("{:?}", { optopt_text_match_a_some_some_x_k_some_n_here_12064(1) }); r });
    t.one("c2::optopt_boxed_a_unwrap_unwrap_12074", || { let r = format!("{:?}", { optopt_boxed_a_unwrap_unwrap_12074(Some(Some(Box::new(Own::new(3, "c"))))) }); r });
    t.one("c2::optopt_kind_a_some_none_in_12084", || { let mut p0: Holder<Option<Option<Kind>>> = Holder { id: 7, x: Some(Some(Kind::Two(3))), name: "h".to_string() }; let r = format!("{:?}", { optopt_kind_a_some_none_in_12084(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::optopt_opt_if_let_some_x_a_x_take_in_12094", || { let mut p0: Holder<Option<Option<Option<String>>>> = Holder { id: 7, x: Some(Some(Some("c".to_string()))), name: "h".to_string() }; let r = format!("{:?}", { optopt_opt_if_let_some_x_a_x_take_in_12094(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::optopt_text_a_as_mut_unwrap_replace_1_12104", || { let mut p0: Option<Option<&'static str>> = Some(Some("cc")); let r = format!("{:?}", { optopt_text_a_as_mut_unwrap_replace_1_12104(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c2::optref_tup_a_as_ref_and_then_h_h_x_as_r_here_12114", || { let r = format!("{:?}", { optref_tup_a_as_ref_and_then_h_h_x_as_r_here_12114(1) }); r });
}
