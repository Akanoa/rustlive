#![allow(warnings)]
use crate::kinds::*;
pub fn vec_string_a_len_3(a: &Vec<String>) -> usize { a.len() }
pub fn vec_f64_a_is_empty_here_13(_n: i32) -> (bool, Vec<f64>) { #[allow(unused_mut)] let mut a: Vec<f64> = vec![3.5, 1.0, 2.25, 1.0]; let r = { a.is_empty() }; (r, a) }
pub fn vec_string_a_last_23<'a>(a: &'a Vec<String>) -> Option<&'a String> { a.last() }
pub fn vec_pair_a_get_9_is_none_in_33(h: &Holder<Vec<Pair>>) -> bool { h.x.get(9).is_none() }
pub fn vec_i32_a_get_1_3_map_x_x_len_in_43(h: &Holder<Vec<i32>>) -> Option<usize> { h.x.get(1..3).map(|x| x.len()) }
pub fn vec_pair_a_1_3_in_53<'a>(h: &'a Holder<Vec<Pair>>) -> &'a [Pair] { &h.x[1..3] }
pub fn vec_own_a_1_in_63<'a>(h: &'a Holder<Vec<Own>>) -> &'a [Own] { &h.x[1..] }
pub fn vec_opt_a_in_73<'a>(h: &'a Holder<Vec<Option<String>>>) -> &'a [Option<String>] { &h.x[..] }
pub fn vec_kind_a_split_last_map_x_r_r_len_x_in_83<'a>(h: &'a Holder<Vec<Kind>>) -> Option<(usize, &'a Kind)> { h.x.split_last().map(|(x, r)| (r.len(), x)) }
pub fn vec_i32_a_iter_count_93(a: &Vec<i32>) -> usize { a.iter().count() }
pub fn vec_kind_a_iter_rposition_x_p_103(a: &Vec<Kind>) -> Option<usize> { a.iter().rposition(|x| !matches!(x, Kind::One)) }
pub fn vec_opt_a_iter_any_x_p_in_113(h: &Holder<Vec<Option<String>>>) -> bool { h.x.iter().any(|x| x.is_some()) }
pub fn vec_own_a_iter_all_x_p_in_123(h: &Holder<Vec<Own>>) -> bool { h.x.iter().all(|x| x.n > 1) }
pub fn vec_opt_a_iter_filter_x_let_x_x_p_co_133(a: &Vec<Option<String>>) -> usize { a.iter().filter(|x| {let x = *x; x.is_some()}).count() }
pub fn vec_own_a_iter_map_x_k_sum_i64_143(a: &Vec<Own>) -> i64 { a.iter().map(|x| x.n).sum::<i64>() }
pub fn vec_pair_a_iter_map_x_k_max_in_153(h: &Holder<Vec<Pair>>) -> Option<i64> { h.x.iter().map(|x| x.0 as i64).max() }
pub fn vec_i32_a_iter_map_x_k_min_in_163(h: &Holder<Vec<i32>>) -> Option<i64> { h.x.iter().map(|x| *x as i64).min() }
pub fn vec_f64_a_iter_rev_map_x_k_collect_v_173(a: &Vec<f64>) -> Vec<i64> { a.iter().rev().map(|x| *x as i64).collect::<Vec<i64>>() }
pub fn vec_boxed_a_iter_enumerate_map_i_x_i_a_here_183(_n: i32) -> (Vec<i64>, Vec<Box<Own>>) { #[allow(unused_mut)] let mut a: Vec<Box<Own>> = vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]; let r = { a.iter().enumerate().map(|(i, x)| i as i64 * (x.n)).collect::<Vec<_>>() }; (r, a) }
pub fn vec_kind_a_iter_take_2_collect_vec_193<'a>(a: &'a Vec<Kind>) -> Vec<&'a Kind> { a.iter().take(2).collect::<Vec<_>>() }
pub fn vec_opt_a_iter_take_while_x_let_x_x__in_203(h: &Holder<Vec<Option<String>>>) -> usize { h.x.iter().take_while(|x| {let x = *x; x.is_some()}).count() }
pub fn vec_text_a_iter_map_while_x_if_p_some_213(a: &Vec<&'static str>) -> Vec<i64> { a.iter().map_while(|x| if x.len() > 1 { Some(x.len() as i64) } else { None }).collect::<Vec<_>>() }
pub fn vec_tup_a_iter_filter_map_x_if_p_som_here_223(_n: i32) -> (Vec<i64>, Vec<(i32, String)>) { #[allow(unused_mut)] let mut a: Vec<(i32, String)> = vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]; let r = { a.iter().filter_map(|x| if x.0 > 1 { Some(x.0 as i64) } else { None }).collect::<Vec<_>>() }; (r, a) }
pub fn vec_string_a_iter_zip_a_iter_skip_1_map_here_233(_n: i32) -> (Vec<i64>, Vec<String>) { #[allow(unused_mut)] let mut a: Vec<String> = vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]; let r = { a.iter().zip(a.iter().skip(1)).map(|(x, y)| (x.len() as i64) - { let x = y; x.len() as i64 }).collect::<Vec<_>>() }; (r, a) }
pub fn vec_pair_a_iter_chain_a_iter_count_243(a: &Vec<Pair>) -> usize { a.iter().chain(a.iter()).count() }
pub fn vec_i32_a_iter_try_fold_0i64_n_x_if__253(a: &Vec<i32>) -> Option<i64> { a.iter().try_fold(0i64, |n, x| if *x > 1 { Some(n + *x as i64) } else { None }) }
pub fn vec_kind_a_iter_scan_0i64_n_x_n_k_som_in_263(h: &Holder<Vec<Kind>>) -> Vec<i64> { h.x.iter().scan(0i64, |n, x| { *n += x.size(); Some(*n) }).collect::<Vec<_>>() }
pub fn vec_i32_a_iter_min_by_key_x_let_x_x__273<'a>(a: &'a Vec<i32>) -> Option<&'a i32> { a.iter().min_by_key(|x| {let x = *x; *x as i64}) }
pub fn vec_pair_a_iter_last_283<'a>(a: &'a Vec<Pair>) -> Option<&'a Pair> { a.iter().last() }
pub fn vec_own_a_iter_next_293<'a>(a: &'a Vec<Own>) -> Option<&'a Own> { a.iter().next() }
pub fn vec_tup_a_iter_inspect___count_here_303(_n: i32) -> (usize, Vec<(i32, String)>) { #[allow(unused_mut)] let mut a: Vec<(i32, String)> = vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]; let r = { a.iter().inspect(|_| ()).count() }; (r, a) }
pub fn vec_own_a_iter_peekable_peek_map_x_l_313(a: &Vec<Own>) -> Option<i64> { a.iter().peekable().peek().map(|x| {let x = *x; x.n}) }
pub fn vec_pair_a_windows_2_map_w_let_x_w_1__323(a: &Vec<Pair>) -> Vec<i64> { a.windows(2).map(|w| {let x = &w[1]; x.0 as i64}).collect::<Vec<_>>() }
pub fn vec_i32_a_chunks_3_map_c_c_len_colle_in_333(h: &Holder<Vec<i32>>) -> Vec<usize> { h.x.chunks(3).map(|c| c.len()).collect::<Vec<_>>() }
pub fn vec_kind_a_chunks_exact_2_map_c_let_x_in_343(h: &Holder<Vec<Kind>>) -> Vec<i64> { h.x.chunks_exact(2).map(|c| {let x = &c[0]; x.size()}).collect::<Vec<_>>() }
pub fn vec_boxed_a_split_x_p_map_c_c_len_coll_353(a: &Vec<Box<Own>>) -> Vec<usize> { a.split(|x| x.n > 1).map(|c| c.len()).collect::<Vec<_>>() }
pub fn vec_text_a_binary_search_by_x_k_cmp_2_here_363(_n: i32) -> (bool, Vec<&'static str>) { #[allow(unused_mut)] let mut a: Vec<&'static str> = vec!["cc", "a", "bé", "a"]; let r = { a.binary_search_by(|x| (x.len() as i64).cmp(&2)).is_ok() }; (r, a) }
pub fn vec_tup_a_partition_point_x_p_here_373(_n: i32) -> (usize, Vec<(i32, String)>) { #[allow(unused_mut)] let mut a: Vec<(i32, String)> = vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]; let r = { a.partition_point(|x| x.0 > 1) }; (r, a) }
pub fn vec_own_a_is_sorted_by_key_x_k_383(a: &Vec<Own>) -> bool { a.is_sorted_by_key(|x| x.n) }
pub fn vec_u64_a_first_cloned_393(a: &Vec<u64>) -> Option<u64> { a.first().cloned() }
pub fn vec_string_a_last_cloned_unwrap_in_403(h: &Holder<Vec<String>>) -> String { h.x.last().cloned().unwrap() }
pub fn vec_odd_a_iter_cloned_collect_vec_413(a: &Vec<Odd>) -> Vec<Odd> { a.iter().cloned().collect::<Vec<_>>() }
pub fn vec_boxed_a_iter_cloned_rev_collect_ve_in_423(h: &Holder<Vec<Box<Own>>>) -> VecDeque<Box<Own>> { h.x.iter().cloned().rev().collect::<VecDeque<_>>() }
pub fn vec_i32_a_1_to_vec_in_433(h: &Holder<Vec<i32>>) -> Vec<i32> { h.x[1..].to_vec() }
pub fn vec_u8_a_0_443(a: &Vec<u8>) -> u8 { a[0] }
pub fn vec_bool_a_iter_copied_collect_vec_here_453(_n: i32) -> (Vec<bool>, Vec<bool>) { #[allow(unused_mut)] let mut a: Vec<bool> = vec![true, false, true, false]; let r = { a.iter().copied().collect::<Vec<_>>() }; (r, a) }
pub fn vec_arr_a_iter_copied_last_unwrap_here_463(_n: i32) -> ([u8; 2], Vec<[u8; 2]>) { #[allow(unused_mut)] let mut a: Vec<[u8; 2]> = vec![[3, 1], [1, 0], [2, 9], [1, 0]]; let r = { a.iter().copied().last().unwrap() }; (r, a) }
pub fn vec_usize_a_contains_2_473(a: &Vec<usize>) -> bool { a.contains(&2) }
pub fn vec_char_a_ends_with_0_1_483(a: &Vec<char>) -> bool { a.ends_with(&['c', 'a']) }
pub fn vec_pair_a_iter_position_x_x_2_in_493(h: &Holder<Vec<Pair>>) -> Option<usize> { h.x.iter().position(|x| *x == Pair(2, 2)) }
pub fn vec_list_a_1_a_3_504(a: &Vec<Vec<i32>>) -> bool { a[1] == a[3] }
pub fn vec_dur_a_2_a_2_in_514(h: &Holder<Vec<Duration>>) -> bool { h.x[..2] == h.x[2..] }
pub fn vec_u64_a_iter_eq_a_iter_in_524(h: &Holder<Vec<u64>>) -> bool { h.x.iter().eq(h.x.iter()) }
pub fn vec_char_a_iter_min_in_534<'a>(h: &'a Holder<Vec<char>>) -> Option<&'a char> { h.x.iter().min() }
pub fn vec_kind_a_0_a_1_544(a: &Vec<Kind>) -> bool { a[0] < a[1] }
pub fn vec_list_a_0_cmp_a_2_here_554(_n: i32) -> (Ordering, Vec<Vec<i32>>) { #[allow(unused_mut)] let mut a: Vec<Vec<i32>> = vec![vec![3, 1], vec![1], vec![2, 2, 2], vec![1]]; let r = { a[0].cmp(&a[2]) }; (r, a) }
pub fn vec_i32_a_iter_cmp_a_iter_rev_in_564(h: &Holder<Vec<i32>>) -> Ordering { h.x.iter().cmp(h.x.iter().rev()) }
pub fn vec_char_a_iter_collect_btreeset___le_here_574(_n: i32) -> (usize, Vec<char>) { #[allow(unused_mut)] let mut a: Vec<char> = vec!['c', 'a', 'ß', 'a']; let r = { a.iter().collect::<BTreeSet<_>>().len() }; (r, a) }
pub fn vec_usize_a_iter_max_by_x_y_x_partial__in_584<'a>(h: &'a Holder<Vec<usize>>) -> Option<&'a usize> { h.x.iter().max_by(|x, y| x.partial_cmp(y).unwrap()) }
pub fn vec_string_a_0_a_2_594(a: &Vec<String>) -> bool { a[0] >= a[2] }
pub fn vec_usize_a_iter_collect_hashset___len_here_604(_n: i32) -> (usize, Vec<usize>) { #[allow(unused_mut)] let mut a: Vec<usize> = vec![3, 1, 2, 1]; let r = { a.iter().collect::<HashSet<_>>().len() }; (r, a) }
pub fn vec_i32_a_iter_sum_t_here_614(_n: i32) -> (i32, Vec<i32>) { #[allow(unused_mut)] let mut a: Vec<i32> = vec![3, 1, 2, 1]; let r = { a.iter().sum::<i32>() }; (r, a) }
pub fn vec_u8_a_iter_copied_sum_t_624(a: &Vec<u8>) -> u8 { a.iter().copied().sum::<u8>() }
pub fn vec_i32_a_iter_map_x_x_to_string_col_634(a: &Vec<i32>) -> String { a.iter().map(|x| x.to_string()).collect::<Vec<_>>().join("-") }
pub fn vec_f64_a_iter_map_x_format_x_4_coll_in_644(h: &Holder<Vec<f64>>) -> String { h.x.iter().map(|x| format!("{x:>4}")).collect::<String>() }
pub fn vec_string_a_concat_654(a: &Vec<String>) -> String { a.concat() }
pub fn vec_pair_format_a_iter_map_x_k_collec_here_664(_n: i32) -> (String, Vec<Pair>) { #[allow(unused_mut)] let mut a: Vec<Pair> = vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = { format!("{:?}", a.iter().map(|x| x.0 as i64).collect::<Vec<_>>()) }; (r, a) }
pub fn vec_string_let_mut_n_0_for_x_in_a_iter__674(a: &Vec<String>) -> i64 { { let mut n = 0; for x in a.iter() { n = n * 2 + x.len() as i64; } n } }
pub fn vec_f64_let_mut_i_0_let_mut_n_0_whil_684(a: &Vec<f64>) -> i64 { { let mut i = 0; let mut n = 0; while i < a.len() { let x = &a[i]; n += *x as i64; i += 1; } n } }
pub fn vec_boxed_match_a_x___k_1___2_in_694(h: &Holder<Vec<Box<Own>>>) -> i64 { match &h.x[..] { [x, .., _] => x.n, [] => -1, _ => -2 } }
pub fn vec_text_if_let_x_y_rest_a_k_rest_len_in_704(h: &Holder<Vec<&'static str>>) -> i64 { if let [x, y, rest @ ..] = &h.x[..] { (x.len() as i64) + rest.len() as i64 } else { 0 } }
pub fn array_boxed_a_get_1_in_714<'a>(h: &'a Holder<[Box<Own>; 4]>) -> Option<&'a Box<Own>> { h.x.get(1) }
pub fn array_f64_a_1_in_724<'a>(h: &'a Holder<[f64; 4]>) -> &'a [f64] { &h.x[1..] }
pub fn array_string_a_iter_count_in_734(h: &Holder<[String; 4]>) -> usize { h.x.iter().count() }
pub fn array_pair_a_iter_filter_x_let_x_x_p_co_here_744(_n: i32) -> (usize, [Pair; 4]) { #[allow(unused_mut)] let mut a: [Pair; 4] = [Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = { a.iter().filter(|x| {let x = *x; x.0 > 1}).count() }; (r, a) }
pub fn array_string_a_iter_map_x_k_min_in_754(h: &Holder<[String; 4]>) -> Option<i64> { h.x.iter().map(|x| x.len() as i64).min() }
pub fn array_pair_a_iter_take_while_x_let_x_x__here_764(_n: i32) -> (usize, [Pair; 4]) { #[allow(unused_mut)] let mut a: [Pair; 4] = [Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = { a.iter().take_while(|x| {let x = *x; x.0 > 1}).count() }; (r, a) }
pub fn array_string_a_iter_flat_map_x_vec_k_2_co_in_774(h: &Holder<[String; 4]>) -> Vec<i64> { h.x.iter().flat_map(|x| vec![x.len() as i64; 2]).collect::<Vec<_>>() }
pub fn array_tup_a_iter_partition_vec_t___x_l_784<'a>(a: &'a [(i32, String); 4]) -> (Vec<&'a (i32, String)>, Vec<&'a (i32, String)>) { a.iter().partition::<Vec<&(i32, String)>, _>(|x| {let x = *x; x.0 > 1}) }
pub fn array_text_a_iter_next_back_in_794<'a>(h: &'a Holder<[&'static str; 4]>) -> Option<&'a &'static str> { h.x.iter().next_back() }
pub fn array_opt_a_chunks_exact_2_map_c_let_x_here_804(_n: i32) -> (Vec<i64>, [Option<String>; 4]) { #[allow(unused_mut)] let mut a: [Option<String>; 4] = [Some("c".to_string()), None, Some("b".to_string()), None]; let r = { a.chunks_exact(2).map(|c| {let x = &c[0]; x.iter().count() as i64}).collect::<Vec<_>>() }; (r, a) }
pub fn array_text_a_binary_search_by_key_2_x_k_in_814(h: &Holder<[&'static str; 4]>) -> bool { h.x.binary_search_by_key(&2, |x| x.len() as i64).is_ok() }
pub fn array_char_a_2_clone_here_824(_n: i32) -> (char, [char; 4]) { #[allow(unused_mut)] let mut a: [char; 4] = ['c', 'a', 'ß', 'a']; let r = { a[2].clone() }; (r, a) }
pub fn array_u8_a_iter_copied_collect_vec_834(a: &[u8; 4]) -> Vec<u8> { a.iter().copied().collect::<Vec<_>>() }
pub fn array_bool_a_starts_with_0_844(a: &[bool; 4]) -> bool { a.starts_with(&[true]) }
pub fn array_pair_a_iter_eq_a_iter_854(a: &[Pair; 4]) -> bool { a.iter().eq(a.iter()) }
pub fn array_odd_a_0_a_1_in_864(h: &Holder<[Odd; 4]>) -> bool { h.x[0] < h.x[1] }
pub fn array_kind_a_0_a_2_874(a: &[Kind; 4]) -> bool { a[0] >= a[2] }
pub fn array_usize_a_iter_copied_sum_t_884(a: &[usize; 4]) -> usize { a.iter().copied().sum::<usize>() }
pub fn array_pair_format_a_894(a: &[Pair; 4]) -> String { format!("{:?}", a) }
pub fn array_string_let_mut_i_0_let_mut_n_0_whil_904(a: &[String; 4]) -> i64 { { let mut i = 0; let mut n = 0; while i < a.len() { let x = &a[i]; n += x.len() as i64; i += 1; } n } }
pub fn slice_opt_a_first_914<'a>(a: &'a [Option<String>]) -> Option<&'a Option<String>> { a.first() }
pub fn slice_opt_a_1_924<'a>(a: &'a [Option<String>]) -> &'a Option<String> { &a[1] }
pub fn slice_opt_a_934<'a>(a: &'a [Option<String>]) -> &'a [Option<String>] { &a[..] }
pub fn slice_opt_a_iter_position_x_p_944(a: &[Option<String>]) -> Option<usize> { a.iter().position(|x| x.is_some()) }
pub fn slice_opt_a_iter_filter_x_let_x_x_p_co_954(a: &[Option<String>]) -> usize { a.iter().filter(|x| {let x = *x; x.is_some()}).count() }
pub fn slice_opt_a_iter_map_x_k_product_i64_964(a: &[Option<String>]) -> i64 { a.iter().map(|x| x.iter().count() as i64).product::<i64>() }
pub fn slice_opt_a_iter_take_while_x_let_x_x__974(a: &[Option<String>]) -> usize { a.iter().take_while(|x| {let x = *x; x.is_some()}).count() }
pub fn slice_opt_a_iter_zip_a_iter_skip_1_map_984(a: &[Option<String>]) -> Vec<i64> { a.iter().zip(a.iter().skip(1)).map(|(x, y)| (x.iter().count() as i64) - { let x = y; x.iter().count() as i64 }).collect::<Vec<_>>() }
pub fn slice_opt_a_iter_partition_vec_t___x_l_994<'a>(a: &'a [Option<String>]) -> (Vec<&'a Option<String>>, Vec<&'a Option<String>>) { a.iter().partition::<Vec<&Option<String>>, _>(|x| {let x = *x; x.is_some()}) }
pub fn slice_opt_a_iter_next_1004<'a>(a: &'a [Option<String>]) -> Option<&'a Option<String>> { a.iter().next() }
pub fn slice_opt_a_windows_2_map_w_let_x_w_1__1014(a: &[Option<String>]) -> Vec<i64> { a.windows(2).map(|w| {let x = &w[1]; x.iter().count() as i64}).collect::<Vec<_>>() }
pub fn slice_opt_a_binary_search_by_x_k_cmp_2_1024(a: &[Option<String>]) -> bool { a.binary_search_by(|x| (x.iter().count() as i64).cmp(&2)).is_ok() }
pub fn slice_opt_a_first_cloned_1034(a: &[Option<String>]) -> Option<Option<String>> { a.first().cloned() }
pub fn slice_f64_a_1_to_vec_1044(a: &[f64]) -> Vec<f64> { a[1..].to_vec() }
pub fn slice_i32_a_iter_copied_last_unwrap_1054(a: &[i32]) -> i32 { a.iter().copied().last().unwrap() }
pub fn slice_i32_a_iter_filter_x_x_1_count_1064(a: &[i32]) -> usize { a.iter().filter(|x| **x != 1).count() }
pub fn slice_dur_a_iter_min_1074<'a>(a: &'a [Duration]) -> Option<&'a Duration> { a.iter().min() }
pub fn slice_pair_a_iter_cmp_a_iter_rev_1084(a: &[Pair]) -> Ordering { a.iter().cmp(a.iter().rev()) }
pub fn slice_rc_a_0_a_2_1094(a: &[Rc<Own>]) -> bool { a[0] >= a[2] }
pub fn slice_f64_a_iter_product_t_1104(a: &[f64]) -> f64 { a.iter().product::<f64>() }
pub fn slice_pair_format_a_1114(a: &[Pair]) -> String { format!("{:?}", a) }
pub fn slice_pair_match_a_x___k_1___2_1124(a: &[Pair]) -> i64 { match &a[..] { [x, .., _] => x.0 as i64, [] => -1, _ => -2 } }
pub fn vec_own_a_reverse_in_1134(h: &mut Holder<Vec<Own>>) { h.x.reverse(); }
pub fn vec_tup_a_rotate_left_1_1144(a: &mut Vec<(i32, String)>) { a.rotate_left(1); }
pub fn vec_string_a_rotate_right_1_here_1154(_n: i32) -> ((), Vec<String>) { #[allow(unused_mut)] let mut a: Vec<String> = vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]; let r = { a.rotate_right(1); }; (r, a) }
pub fn vec_f64_a_0_2_reverse_here_1164(_n: i32) -> ((), Vec<f64>) { #[allow(unused_mut)] let mut a: Vec<f64> = vec![3.5, 1.0, 2.25, 1.0]; let r = { a[0..2].reverse(); }; (r, a) }
pub fn vec_i32_a_first_mut_map_x_x_2_is_som_1174(a: &mut Vec<i32>) -> bool { a.first_mut().map(|x| *x = 2).is_some() }
pub fn vec_kind_if_let_some_x_a_get_mut_1_x__1184(a: &mut Vec<Kind>) { if let Some(x) = a.get_mut(1) { *x = Kind::Two(3); } }
pub fn vec_opt_for_x_in_a_iter_mut_x_1_in_1194(h: &mut Holder<Vec<Option<String>>>) { for x in h.x.iter_mut() { *x = None; } }
pub fn vec_own_for_i_x_in_a_iter_mut_enumer_in_1204(h: &mut Holder<Vec<Own>>) { for (i, x) in h.x.iter_mut().enumerate() { if i % 2 == 0 { *x = Own::new(2, "b"); } } }
pub fn vec_tup_a_iter_mut_filter_x_let_x_x__1214(a: &mut Vec<(i32, String)>) -> usize { a.iter_mut().filter(|x| {let x = &**x; x.0 > 1}).count() }
pub fn vec_string_a_sort_by_x_y_k_cmp_let_x_y__here_1224(_n: i32) -> ((), Vec<String>) { #[allow(unused_mut)] let mut a: Vec<String> = vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]; let r = { a.sort_by(|x, y| (x.len() as i64).cmp(&{ let x = y; x.len() as i64 })); }; (r, a) }
pub fn vec_f64_a_sort_by_key_x_reverse_k_here_1234(_n: i32) -> ((), Vec<f64>) { #[allow(unused_mut)] let mut a: Vec<f64> = vec![3.5, 1.0, 2.25, 1.0]; let r = { a.sort_by_key(|x| Reverse(*x as i64)); }; (r, a) }
pub fn vec_i32_a_sort_by_cached_key_x_k_1244(a: &mut Vec<i32>) { a.sort_by_cached_key(|x| *x as i64); }
pub fn vec_kind_a_sort_unstable_by_x_y_let_n_1254(a: &mut Vec<Kind>) { a.sort_unstable_by(|x, y| { let n = x.size(); let x = y; n.cmp(&(x.size())) }); }
pub fn vec_opt_let_l_r_a_split_at_mut_2_std_in_1264(h: &mut Holder<Vec<Option<String>>>) { { let (l, r) = h.x.split_at_mut(2); std::mem::swap(&mut l[0], &mut r[1]); } }
pub fn vec_own_std_mem_replace_mut_a_0_1_in_1274(h: &mut Holder<Vec<Own>>) -> Own { std::mem::replace(&mut h.x[0], Own::new(1, "a")) }
pub fn vec_tup_a_split_first_mut_map_x_r_x__1284(a: &mut Vec<(i32, String)>) -> Option<usize> { a.split_first_mut().map(|(x, r)| { *x = (2, "b".to_string()); r.len() }) }
pub fn vec_arr_a_sort_here_1294(_n: i32) -> ((), Vec<[u8; 2]>) { #[allow(unused_mut)] let mut a: Vec<[u8; 2]> = vec![[3, 1], [1, 0], [2, 9], [1, 0]]; let r = { a.sort(); }; (r, a) }
pub fn vec_usize_a_sort_by_x_y_y_cmp_x_here_1304(_n: i32) -> ((), Vec<usize>) { #[allow(unused_mut)] let mut a: Vec<usize> = vec![3, 1, 2, 1]; let r = { a.sort_by(|x, y| y.cmp(x)); }; (r, a) }
pub fn vec_text_a_sort_a_binary_search_2_1314(a: &mut Vec<&'static str>) -> Result<usize, usize> { { a.sort(); a.binary_search(&"bé") } }
pub fn vec_text_a_fill_2_1324(a: &mut Vec<&'static str>) { a.fill("bé"); }
pub fn vec_odd_a_clone_from_slice_1_1_0_0_in_1334(h: &mut Holder<Vec<Odd>>) { h.x.clone_from_slice(&[Odd(-1), Odd(-1), Odd(3), Odd(3)]); }
pub fn vec_f64_a_copy_from_slice_1_1_0_0_in_1344(h: &mut Holder<Vec<f64>>) { h.x.copy_from_slice(&[1.0, 1.0, 3.5, 3.5]); }
pub fn vec_u8_std_mem_take_mut_a_0_1354(a: &mut Vec<u8>) -> u8 { std::mem::take(&mut a[0]) }
pub fn vec_f64_a_0_0_here_1364(_n: i32) -> ((), Vec<f64>) { #[allow(unused_mut)] let mut a: Vec<f64> = vec![3.5, 1.0, 2.25, 1.0]; let r = { a[0] += 3.5; }; (r, a) }
pub fn vec_f64_a_iter_mut_for_each_x_x_x_1_here_1374(_n: i32) -> ((), Vec<f64>) { #[allow(unused_mut)] let mut a: Vec<f64> = vec![3.5, 1.0, 2.25, 1.0]; let r = { a.iter_mut().for_each(|x| *x = *x + 1.0); }; (r, a) }
pub fn vec_pair_if_a_0_a_1_a_swap_0_1_1384(a: &mut Vec<Pair>) { if a[0] != a[1] { a.swap(0, 1); } }
pub fn slice_boxed_a_reverse_1394(a: &mut [Box<Own>]) { a.reverse(); }
pub fn slice_boxed_a_0_2_reverse_1404(a: &mut [Box<Own>]) { a[0..2].reverse(); }
pub fn slice_boxed_for_i_x_in_a_iter_mut_enumer_1414(a: &mut [Box<Own>]) { for (i, x) in a.iter_mut().enumerate() { if i % 2 == 0 { *x = Box::new(Own::new(2, "b")); } } }
pub fn slice_boxed_a_sort_by_key_x_reverse_k_1424(a: &mut [Box<Own>]) { a.sort_by_key(|x| Reverse(x.n)); }
pub fn slice_boxed_std_mem_replace_mut_a_0_1_1434(a: &mut [Box<Own>]) -> Box<Own> { std::mem::replace(&mut a[0], Box::new(Own::new(1, "a"))) }
pub fn slice_tup_a_sort_by_x_y_y_cmp_x_1444(a: &mut [(i32, String)]) { a.sort_by(|x, y| y.cmp(x)); }
pub fn slice_pair_a_copy_from_slice_1_1_0_0_1454(a: &mut [Pair]) { a.copy_from_slice(&[Pair(1, 2), Pair(1, 2), Pair(3, 1), Pair(3, 1)]); }
pub fn slice_usize_a_iter_mut_for_each_x_x_x_1_1464(a: &mut [usize]) { a.iter_mut().for_each(|x| *x = *x + 1); }
pub fn array_tup_a_rotate_right_1_1474(a: &mut [(i32, String); 4]) { a.rotate_right(1); }
pub fn array_own_for_x_in_a_iter_mut_x_1_1484(a: &mut [Own; 4]) { for x in a.iter_mut() { *x = Own::new(1, "a"); } }
pub fn array_tup_a_sort_unstable_by_x_y_let_n_1494(a: &mut [(i32, String); 4]) { a.sort_unstable_by(|x, y| { let n = x.0 as i64; let x = y; n.cmp(&(x.0 as i64)) }); }
pub fn array_arr_a_sort_unstable_1504(a: &mut [[u8; 2]; 4]) { a.sort_unstable(); }
pub fn array_i32_a_0_0_1514(a: &mut [i32; 4]) { a[0] += 3; }
pub fn vec_own_a_push_2_1524(a: &mut Vec<Own>) { a.push(Own::new(2, "b")); }
pub fn vec_pair_a_pop_here_1534(_n: i32) -> (Option<Pair>, Vec<Pair>) { #[allow(unused_mut)] let mut a: Vec<Pair> = vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = { a.pop() }; (r, a) }
pub fn vec_i32_a_remove_1_here_1544(_n: i32) -> (i32, Vec<i32>) { #[allow(unused_mut)] let mut a: Vec<i32> = vec![3, 1, 2, 1]; let r = { a.remove(1) }; (r, a) }
pub fn vec_f64_a_swap_remove_0_here_1554(_n: i32) -> (f64, Vec<f64>) { #[allow(unused_mut)] let mut a: Vec<f64> = vec![3.5, 1.0, 2.25, 1.0]; let r = { a.swap_remove(0) }; (r, a) }
pub fn vec_boxed_a_clear_here_1564(_n: i32) -> ((), Vec<Box<Own>>) { #[allow(unused_mut)] let mut a: Vec<Box<Own>> = vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]; let r = { a.clear(); }; (r, a) }
pub fn vec_kind_a_retain_x_p_1574(a: &mut Vec<Kind>) { a.retain(|x| !matches!(x, Kind::One)); }
pub fn vec_opt_a_drain_count_1584(a: &mut Vec<Option<String>>) -> usize { a.drain(..).count() }
pub fn vec_own_a_drain_1_3_collect_vec_in_1594(h: &mut Holder<Vec<Own>>) -> Vec<Own> { h.x.drain(1..3).collect::<Vec<_>>() }
pub fn vec_tup_a_extend_vec_1_2_1604(a: &mut Vec<(i32, String)>) { a.extend(vec![(1, "a".to_string()), (2, "b".to_string())]); }
pub fn vec_string_a_extend_1_in_1614(h: &mut Holder<Vec<String>>) { h.x.extend(["a".to_string()]); }
pub fn vec_f64_a_extend_std_iter_once_0_in_1624(h: &mut Holder<Vec<f64>>) { h.x.extend(std::iter::once(3.5)); }
pub fn vec_i32_a_split_off_2_1634(a: &mut Vec<i32>) -> Vec<i32> { a.split_off(2) }
pub fn vec_kind_a_dedup_by_key_x_k_here_1644(_n: i32) -> ((), Vec<Kind>) { #[allow(unused_mut)] let mut a: Vec<Kind> = vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]; let r = { a.dedup_by_key(|x| x.size()); }; (r, a) }
pub fn vec_opt_a_reserve_10_here_1654(_n: i32) -> ((), Vec<Option<String>>) { #[allow(unused_mut)] let mut a: Vec<Option<String>> = vec![Some("c".to_string()), None, Some("b".to_string()), None]; let r = { a.reserve(10); }; (r, a) }
pub fn vec_text_a_shrink_to_fit_1664(a: &mut Vec<&'static str>) { a.shrink_to_fit(); }
pub fn vec_tup_while_let_some_x_a_pop_let_x_1674(a: &mut Vec<(i32, String)>) { while let Some(x) = a.pop() { let x = &x; if x.0 > 1 { break; } } }
pub fn vec_string_std_mem_take_mut_a_len_in_1684(h: &mut Holder<Vec<String>>) -> usize { std::mem::take(&mut *(&mut h.x)).len() }
pub fn vec_pair_a_vec_1_1694(a: &mut Vec<Pair>) { *a = vec![Pair(1, 2)]; }
pub fn vec_i32_a_iter_position_x_p_map_i_a__in_1704(h: &mut Holder<Vec<i32>>) -> Option<i32> { h.x.iter().position(|x| *x > 1).map(|i| h.x.remove(i)) }
pub fn vec_kind_let_mut_b_vec_0_std_mem_swap_in_1714(h: &mut Holder<Vec<Kind>>) -> Vec<Kind> { { let mut b = vec![Kind::Two(3)]; std::mem::swap(&mut *(&mut h.x), &mut b); b } }
pub fn vec_usize_a_resize_6_2_1724(a: &mut Vec<usize>) { a.resize(6, 2); }
pub fn vec_char_a_extend_a_clone_into_iter_t_here_1734(_n: i32) -> ((), Vec<char>) { #[allow(unused_mut)] let mut a: Vec<char> = vec!['c', 'a', 'ß', 'a']; let r = { a.extend(a.clone().into_iter().take(1)); }; (r, a) }
pub fn vec_pair_a_push_a_0_clone_here_1744(_n: i32) -> ((), Vec<Pair>) { #[allow(unused_mut)] let mut a: Vec<Pair> = vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = { a.push(a[0].clone()); }; (r, a) }
pub fn vec_rc_a_dedup_1754(a: &mut Vec<Rc<Own>>) { a.dedup(); }
pub fn vec_dur_a_sort_a_dedup_1764(a: &mut Vec<Duration>) { { a.sort(); a.dedup(); } }
pub fn vec_f64_a_extend_0_1_in_1774(h: &mut Holder<Vec<f64>>) { h.x.extend(&[3.5, 1.0]); }
pub fn vec_tup_if_a_capacity_4_a_push_1_in_1784(h: &mut Holder<Vec<(i32, String)>>) { if h.x.capacity() >= 4 { h.x.push((1, "a".to_string())); } }
pub fn vec_kind_a_into_iter_next_1794(a: Vec<Kind>) -> Option<Kind> { a.into_iter().next() }
pub fn vec_i32_a_into_iter_nth_1_1804(a: Vec<i32>) -> Option<i32> { a.into_iter().nth(1) }
pub fn vec_pair_a_into_iter_filter_x_p_colle_here_1814(_n: i32) -> Vec<Pair> { #[allow(unused_mut)] let mut a: Vec<Pair> = vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; a.into_iter().filter(|x| x.0 > 1).collect::<Vec<_>>() }
pub fn vec_own_a_into_iter_partition_vec____here_1824(_n: i32) -> (Vec<Own>, Vec<Own>) { #[allow(unused_mut)] let mut a: Vec<Own> = vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; a.into_iter().partition::<Vec<_>, _>(|x| x.n > 1) }
pub fn vec_opt_a_into_iter_map_x_1_x_unzip__here_1834(_n: i32) -> (Vec<i32>, Vec<Option<String>>) { #[allow(unused_mut)] let mut a: Vec<Option<String>> = vec![Some("c".to_string()), None, Some("b".to_string()), None]; a.into_iter().map(|x| (1, x)).unzip::<i32, Option<String>, Vec<_>, Vec<_>>() }
pub fn vec_f64_a_into_iter_find_x_p_1844(a: Vec<f64>) -> Option<f64> { a.into_iter().find(|x| *x > 1.0) }
pub fn vec_string_a_into_iter_map_x_some_x_col_1854(a: Vec<String>) -> Option<Vec<String>> { a.into_iter().map(|x| Some(x)).collect::<Option<Vec<String>>>() }
pub fn vec_opt_a_into_iter_max_by_key_x_k_1864(a: Vec<Option<String>>) -> Option<Option<String>> { a.into_iter().max_by_key(|x| x.iter().count() as i64) }
pub fn vec_kind_a_into_iter_map_box_new_coll_1874(a: Vec<Kind>) -> Vec<Box<Kind>> { a.into_iter().map(Box::new).collect::<Vec<_>>() }
pub fn vec_i32_a_into_boxed_slice_1884(a: Vec<i32>) -> Box<[i32]> { a.into_boxed_slice() }
pub fn vec_pair_vecdeque_from_a_1894(a: Vec<Pair>) -> VecDeque<Pair> { VecDeque::from(a) }
pub fn vec_own_let_mut_l_vec_with_capacity__1904(a: Vec<Own>) -> Vec<Own> { { let mut l = Vec::with_capacity(a.len()); for x in a { l.insert(0, x); } l } }
pub fn vec_opt_let_mut_it_a_into_iter_peeka_here_1914(_n: i32) -> i32 { #[allow(unused_mut)] let mut a: Vec<Option<String>> = vec![Some("c".to_string()), None, Some("b".to_string()), None]; { let mut it = a.into_iter().peekable(); let mut n = 0; while let Some(x) = it.next() { if it.peek().is_some() { n += 1; } } n } }
pub fn vec_own_a_into_iter_collect_btreeset_1924(a: Vec<Own>) -> BTreeSet<Own> { a.into_iter().collect::<BTreeSet<_>>() }
pub fn vec_list_a_into_iter_collect_binaryhe_1934(a: Vec<Vec<i32>>) -> Vec<Vec<i32>> { a.into_iter().collect::<BinaryHeap<_>>().into_sorted_vec() }
pub fn vec_tup_a_into_iter_collect_hashset__1944(a: Vec<(i32, String)>) -> usize { a.into_iter().collect::<HashSet<_>>().len() }
pub fn vec_usize_a_into_iter_sum_t_1954(a: Vec<usize>) -> usize { a.into_iter().sum::<usize>() }
pub fn vec_string_a_into_iter_map_x_x_to_upper_1964(a: Vec<String>) -> String { a.into_iter().map(|x| x.to_uppercase()).collect::<Vec<_>>().join(", ") }
pub fn vec_char_a_0_1_2_3_here_1974(_n: i32) -> bool { #[allow(unused_mut)] let mut a: Vec<char> = vec!['c', 'a', 'ß', 'a']; a != ['c', 'a', 'ß', 'a'] }
pub fn vec_string_a_here_1984(_n: i32) -> Vec<String> { #[allow(unused_mut)] let mut a: Vec<String> = vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]; a }
pub fn vec_tup_a_1_here_1994(_n: i32) -> (Vec<(i32, String)>, i32) { #[allow(unused_mut)] let mut a: Vec<(i32, String)> = vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]; (a, 1) }
pub fn array_text_a_iter_map_x_k_sum_i64_here_2004(_n: i32) -> i64 { #[allow(unused_mut)] let mut a: [&'static str; 4] = ["cc", "a", "bé", "a"]; a.iter().map(|x| x.len() as i64).sum::<i64>() }
pub fn array_boxed_a_map_x_let_x_x_k_2014(a: [Box<Own>; 4]) -> [i64; 4] { a.map(|x| {let x = &x; x.n}) }
pub fn array_f64_let_x_y_a_y_x_here_2024(_n: i32) -> (f64, f64) { #[allow(unused_mut)] let mut a: [f64; 4] = [3.5, 1.0, 2.25, 1.0]; { let [x, y, ..] = a; (y, x) } }
pub fn array_string_a_len_2034(a: [String; 4]) -> usize { a.len() }
pub fn array_tup_vec_from_a_2044(a: [(i32, String); 4]) -> Vec<(i32, String)> { Vec::from(a) }
pub fn array_boxed_a_to_vec_here_2054(_n: i32) -> Vec<Box<Own>> { #[allow(unused_mut)] let mut a: [Box<Own>; 4] = [Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]; a.to_vec() }
pub fn array_char_a_1_1_1_1_2064(a: [char; 4]) -> bool { a < ['a', 'a', 'a', 'a'] }
pub fn array_own_a_2074(a: [Own; 4]) -> [Own; 4] { a }
pub fn deque_pair_a_len_here_2084(_n: i32) -> (usize, VecDeque<Pair>) { #[allow(unused_mut)] let mut a: VecDeque<Pair> = VecDeque::from(vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]); let r = { a.len() }; (r, a) }
pub fn deque_own_a_back_2094<'a>(a: &'a VecDeque<Own>) -> Option<&'a Own> { a.back() }
pub fn deque_tup_a_get_2_in_2104<'a>(h: &'a Holder<VecDeque<(i32, String)>>) -> Option<&'a (i32, String)> { h.x.get(2) }
pub fn deque_text_a_iter_map_x_k_collect_vec_2114(a: &VecDeque<&'static str>) -> Vec<i64> { a.iter().map(|x| x.len() as i64).collect::<Vec<_>>() }
pub fn deque_tup_a_iter_rev_next_2124<'a>(a: &'a VecDeque<(i32, String)>) -> Option<&'a (i32, String)> { a.iter().rev().next() }
pub fn deque_own_a_is_empty_in_2134(h: &Holder<VecDeque<Own>>) -> bool { h.x.is_empty() }
pub fn deque_pair_a_range_1_3_count_in_2144(h: &Holder<VecDeque<Pair>>) -> usize { h.x.range(1..3).count() }
pub fn deque_odd_a_contains_2_in_2154(h: &Holder<VecDeque<Odd>>) -> bool { h.x.contains(&Odd(2)) }
pub fn deque_arr_a_clone_in_2164(h: &Holder<VecDeque<[u8; 2]>>) -> VecDeque<[u8; 2]> { h.x.clone() }
pub fn deque_usize_a_iter_cloned_collect_vec_in_2174(h: &Holder<VecDeque<usize>>) -> Vec<usize> { h.x.iter().cloned().collect::<Vec<_>>() }
pub fn deque_i32_let_mut_n_0_for_x_in_a_n_n_2_in_2184(h: &Holder<VecDeque<i32>>) -> i64 { { let mut n = 0; for x in (&h.x) { n = n * 2 + *x as i64; } n } }
pub fn deque_f64_a_push_back_2_2195(a: &mut VecDeque<f64>) { a.push_back(2.25); }
pub fn deque_boxed_a_pop_front_2205(a: &mut VecDeque<Box<Own>>) -> Option<Box<Own>> { a.pop_front() }
pub fn deque_text_a_pop_back_in_2215(h: &mut Holder<VecDeque<&'static str>>) -> Option<&'static str> { h.x.pop_back() }
pub fn deque_tup_a_insert_1_0_in_2225(h: &mut Holder<VecDeque<(i32, String)>>) { h.x.insert(1, (3, "c".to_string())); }
pub fn deque_own_a_clear_2235(a: &mut VecDeque<Own>) { a.clear(); }
pub fn deque_pair_a_truncate_1_here_2245(_n: i32) -> ((), VecDeque<Pair>) { #[allow(unused_mut)] let mut a: VecDeque<Pair> = VecDeque::from(vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]); let r = { a.truncate(1); }; (r, a) }
pub fn deque_i32_a_rotate_left_1_here_2255(_n: i32) -> ((), VecDeque<i32>) { #[allow(unused_mut)] let mut a: VecDeque<i32> = VecDeque::from(vec![3, 1, 2, 1]); let r = { a.rotate_left(1); }; (r, a) }
pub fn deque_f64_a_swap_0_3_2265(a: &mut VecDeque<f64>) { a.swap(0, 3); }
pub fn deque_boxed_a_extend_0_1_2275(a: &mut VecDeque<Box<Own>>) { a.extend([Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a"))]); }
pub fn deque_text_a_drain_2_collect_vec_in_2285(h: &mut Holder<VecDeque<&'static str>>) -> Vec<&'static str> { h.x.drain(..2).collect::<Vec<_>>() }
pub fn deque_tup_a_append_mut_vecdeque_from_0_in_2295(h: &mut Holder<VecDeque<(i32, String)>>) { h.x.append(&mut VecDeque::from([(3, "c".to_string())])); }
pub fn deque_own_if_let_some_x_a_front_mut_x__2305(a: &mut VecDeque<Own>) { if let Some(x) = a.front_mut() { *x = Own::new(2, "b"); } }
pub fn deque_pair_if_let_some_x_a_back_mut_x_2_here_2315(_n: i32) -> ((), VecDeque<Pair>) { #[allow(unused_mut)] let mut a: VecDeque<Pair> = VecDeque::from(vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]); let r = { if let Some(x) = a.back_mut() { *x = Pair(2, 2); } }; (r, a) }
pub fn deque_i32_while_let_some_x_a_pop_front_here_2325(_n: i32) -> ((), VecDeque<i32>) { #[allow(unused_mut)] let mut a: VecDeque<i32> = VecDeque::from(vec![3, 1, 2, 1]); let r = { while let Some(x) = a.pop_front() { let x = &x; if !(*x > 1) { break; } } }; (r, a) }
pub fn deque_f64_std_mem_take_mut_a_here_2335(_n: i32) -> (VecDeque<f64>, VecDeque<f64>) { let mut v: VecDeque<f64> = VecDeque::from(vec![3.5, 1.0, 2.25, 1.0]); let r = { let a = &mut v; std::mem::take(&mut *a) }; (r, v) }
pub fn deque_boxed_a_into_iter_collect_vec_here_2345(_n: i32) -> Vec<Box<Own>> { #[allow(unused_mut)] let mut a: VecDeque<Box<Own>> = VecDeque::from(vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]); a.into_iter().collect::<Vec<_>>() }
pub fn deque_pair_vec_from_a_2355(a: VecDeque<Pair>) -> Vec<Pair> { Vec::from(a) }
pub fn deque_string_let_mut_l_vec_for_x_in_a_l_p_here_2365(_n: i32) -> Vec<String> { #[allow(unused_mut)] let mut a: VecDeque<String> = VecDeque::from(vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]); { let mut l = vec![]; for x in a { l.push(x); } l } }
pub fn opt_tup_a_is_some_here_2375(_n: i32) -> (bool, Option<(i32, String)>) { #[allow(unused_mut)] let mut a: Option<(i32, String)> = Some((3, "c".to_string())); let r = { a.is_some() }; (r, a) }
pub fn opt_string_a_as_ref_map_x_k_here_2385(_n: i32) -> (Option<i64>, Option<String>) { #[allow(unused_mut)] let mut a: Option<String> = Some("cc".to_string()); let r = { a.as_ref().map(|x| x.len() as i64) }; (r, a) }
pub fn opt_pair_a_as_ref_map_or_1_x_k_2395(a: &Option<Pair>) -> i64 { a.as_ref().map_or(-1, |x| x.0 as i64) }
pub fn opt_i32_a_as_ref_2405<'a>(a: &'a Option<i32>) -> Option<&'a i32> { a.as_ref() }
pub fn opt_f64_a_iter_map_x_k_sum_i64_here_2415(_n: i32) -> (i64, Option<f64>) { #[allow(unused_mut)] let mut a: Option<f64> = Some(3.5); let r = { a.iter().map(|x| *x as i64).sum::<i64>() }; (r, a) }
pub fn opt_boxed_a_as_ref_filter_x_let_x_x_p__here_2425(_n: i32) -> (bool, Option<Box<Own>>) { #[allow(unused_mut)] let mut a: Option<Box<Own>> = Some(Box::new(Own::new(3, "c"))); let r = { a.as_ref().filter(|x| {let x = *x; x.n > 1}).is_some() }; (r, a) }
pub fn opt_kind_a_as_ref_ok_or_none_is_ok_2435(a: &Option<Kind>) -> bool { a.as_ref().ok_or("none").is_ok() }
pub fn opt_opt_match_a_some_x_k_none_1_2445(a: &Option<Option<String>>) -> i64 { match a { Some(x) => x.iter().count() as i64, None => -1 } }
pub fn opt_own_if_let_some_x_a_k_else_1_in_2455(h: &Holder<Option<Own>>) -> i64 { if let Some(x) = (&h.x) { x.n } else { -1 } }
pub fn opt_pair_a_as_ref_zip_some_1_is_some_in_2465(h: &Holder<Option<Pair>>) -> bool { h.x.as_ref().zip(Some(1)).is_some() }
pub fn opt_string_let_some_x_a_else_return_1_k_in_2476(h: &Holder<Option<String>>) -> i64 { { let Some(x) = (&h.x) else { return -1 }; x.len() as i64 } }
pub fn opt_char_a_clone_2489(a: &Option<char>) -> Option<char> { a.clone() }
pub fn opt_pair_a_clone_unwrap_or_1_in_2499(h: &Holder<Option<Pair>>) -> Pair { h.x.clone().unwrap_or(Pair(1, 2)) }
pub fn opt_u8_a_clone_unwrap_or_default_2509(a: &Option<u8>) -> u8 { a.clone().unwrap_or_default() }
pub fn opt_pair_a_unwrap_or_1_here_2519(_n: i32) -> (Pair, Option<Pair>) { #[allow(unused_mut)] let mut a: Option<Pair> = Some(Pair(3, 1)); let r = { a.unwrap_or(Pair(1, 2)) }; (r, a) }
pub fn opt_list_a_some_0_here_2529(_n: i32) -> (bool, Option<Vec<i32>>) { let mut v: Option<Vec<i32>> = Some(vec![3, 1]); let r = { let a = &v; *a == Some(vec![3, 1]) }; (r, v) }
pub fn opt_i32_a_as_ref_some_1_2539(a: &Option<i32>) -> bool { a.as_ref() == Some(&1) }
pub fn opt_odd_a_none_here_2550(_n: i32) -> (bool, Option<Odd>) { let mut v: Option<Odd> = Some(Odd(3)); let r = { let a = &v; *a > None }; (r, v) }
pub fn none_opt_a_as_ref_map_x_k_here_2561(_n: i32) -> (Option<i64>, Option<Option<String>>) { #[allow(unused_mut)] let mut a: Option<Option<String>> = None; let r = { a.as_ref().map(|x| x.iter().count() as i64) }; (r, a) }
pub fn none_kind_a_as_ref_filter_x_let_x_x_p__here_2572(_n: i32) -> (bool, Option<Kind>) { #[allow(unused_mut)] let mut a: Option<Kind> = None; let r = { a.as_ref().filter(|x| {let x = *x; !matches!(x, Kind::One)}).is_some() }; (r, a) }
pub fn none_i32_matches_a_some_x_if_p_2583(a: &Option<i32>) -> bool { matches!(a, Some(x) if *x > 1) }
pub fn none_u64_a_clone_unwrap_or_default_2595(a: &Option<u64>) -> u64 { a.clone().unwrap_or_default() }
pub fn none_list_a_cmp_some_2_2605(a: &Option<Vec<i32>>) -> Ordering { a.cmp(&Some(vec![2, 2, 2])) }
pub fn opt_pair_a_replace_1_2615(a: &mut Option<Pair>) -> Option<Pair> { a.replace(Pair(1, 2)) }
pub fn opt_i32_a_insert_2_in_2625(h: &mut Holder<Option<i32>>) { h.x.insert(2); }
pub fn opt_kind_a_get_or_insert_1_in_2635(h: &mut Holder<Option<Kind>>) { h.x.get_or_insert(Kind::One); }
pub fn opt_boxed_a_none_2645(a: &mut Option<Box<Own>>) { *a = None; }
pub fn opt_text_a_some_1_here_2655(_n: i32) -> ((), Option<&'static str>) { let mut v: Option<&'static str> = Some("cc"); let r = { let a = &mut v; *a = Some("a"); }; (r, v) }
pub fn opt_tup_if_let_some_x_a_as_mut_x_2_here_2665(_n: i32) -> ((), Option<(i32, String)>) { #[allow(unused_mut)] let mut a: Option<(i32, String)> = Some((3, "c".to_string())); let r = { if let Some(x) = a.as_mut() { *x = (2, "b".to_string()); } }; (r, a) }
pub fn opt_own_if_let_some_x_mut_a_x_2_2675(a: &mut Option<Own>) { if let Some(x) = &mut *a { *x = Own::new(2, "b"); } }
pub fn opt_pair_a_iter_mut_for_each_x_x_1_here_2685(_n: i32) -> ((), Option<Pair>) { #[allow(unused_mut)] let mut a: Option<Pair> = Some(Pair(3, 1)); let r = { a.iter_mut().for_each(|x| *x = Pair(1, 2)); }; (r, a) }
pub fn opt_string_match_a_some_x_x_1_none_a_so_2695(a: &mut Option<String>) { match a { Some(x) => *x = "a".to_string(), None => *a = Some("bé".to_string()) } }
pub fn opt_f64_a_take_if_x_let_x_x_p_is_som_2705(a: &mut Option<f64>) -> bool { a.take_if(|x| {let x = &*x; *x > 1.0}).is_some() }
pub fn opt_boxed_std_mem_replace_mut_a_none_in_2715(h: &mut Holder<Option<Box<Own>>>) -> Option<Box<Own>> { std::mem::replace(&mut *(&mut h.x), None) }
pub fn opt_text_if_a_is_none_a_some_1_in_2725(h: &mut Holder<Option<&'static str>>) { if h.x.is_none() { *(&mut h.x) = Some("a"); } }
pub fn none_boxed_a_none_here_2737(_n: i32) -> ((), Option<Box<Own>>) { let mut v: Option<Box<Own>> = None; let r = { let a = &mut v; *a = None; }; (r, v) }
pub fn none_f64_a_iter_mut_for_each_x_x_1_2748(a: &mut Option<f64>) { a.iter_mut().for_each(|x| *x = 1.0); }
pub fn none_i32_if_a_is_none_a_some_1_here_2759(_n: i32) -> ((), Option<i32>) { let mut v: Option<i32> = None; let r = { let a = &mut v; if a.is_none() { *a = Some(1); } }; (r, v) }
pub fn opt_tup_a_map_x_x_1_2769(a: Option<(i32, String)>) -> Option<((i32, String), i32)> { a.map(|x| (x, 1)) }
pub fn opt_text_a_and_then_x_if_let_x_x_p_so_2779(a: Option<&'static str>) -> Option<&'static str> { a.and_then(|x| if {let x = &x; x.len() > 1} { Some(x) } else { None }) }
pub fn opt_boxed_a_or_some_1_here_2789(_n: i32) -> Option<Box<Own>> { #[allow(unused_mut)] let mut a: Option<Box<Own>> = Some(Box::new(Own::new(3, "c"))); a.or(Some(Box::new(Own::new(1, "a")))) }
pub fn opt_f64_a_and_some_5_here_2799(_n: i32) -> Option<i32> { #[allow(unused_mut)] let mut a: Option<f64> = Some(3.5); a.and(Some(5)) }
pub fn opt_string_a_ok_or_none_to_string_here_2809(_n: i32) -> Result<String, String> { #[allow(unused_mut)] let mut a: Option<String> = Some("cc".to_string()); a.ok_or("none".to_string()) }
pub fn opt_opt_a_zip_some_1_2819(a: Option<Option<String>>) -> Option<(Option<String>, Option<String>)> { a.zip(Some(None)) }
pub fn opt_kind_a_is_some_and_x_let_x_x_p_2829(a: Option<Kind>) -> bool { a.is_some_and(|x| {let x = &x; !matches!(x, Kind::One)}) }
pub fn opt_i32_a_map_or_1_x_let_x_x_k_2839(a: Option<i32>) -> i64 { a.map_or(-1, |x| {let x = &x; *x as i64}) }
pub fn opt_pair_match_a_some_x_if_let_x_x_p__2849(a: Option<Pair>) -> Option<Pair> { match a { Some(x) if {let x = &x; x.0 > 1} => Some(x), _ => None } }
pub fn opt_own_some_a_flatten_2859(a: Option<Own>) -> Option<Own> { Some(a).flatten() }
pub fn opt_odd_a_unwrap_or_default_2869(a: Option<Odd>) -> Odd { a.unwrap_or_default() }
pub fn opt_boxed_a_2879(a: Option<Box<Own>>) -> Option<Box<Own>> { a }
pub fn none_kind_a_and_then_x_if_let_x_x_p_so_here_2890(_n: i32) -> Option<Kind> { #[allow(unused_mut)] let mut a: Option<Kind> = None; a.and_then(|x| if {let x = &x; !matches!(x, Kind::One)} { Some(x) } else { None }) }
pub fn none_i32_a_ok_or_none_to_string_2901(a: Option<i32>) -> Result<i32, String> { a.ok_or("none".to_string()) }
pub fn none_pair_a_map_or_1_x_let_x_x_k_2912(a: Option<Pair>) -> i64 { a.map_or(-1, |x| {let x = &x; x.0 as i64}) }
pub fn none_string_a_inspect_x_let___k_here_2923(_n: i32) -> Option<String> { #[allow(unused_mut)] let mut a: Option<String> = None; a.inspect(|x| { let _ = x.len() as i64; }) }
pub fn opt_f64_a_unwrap_here_2933(_n: i32) -> f64 { #[allow(unused_mut)] let mut a: Option<f64> = Some(3.5); a.unwrap() }
pub fn opt_string_a_expect_one_2943(a: Option<String>) -> String { a.expect("one") }
pub fn ok_pair_a_is_ok_in_2953(h: &Holder<Result<Pair, String>>) -> bool { h.x.is_ok() }
pub fn ok_string_a_as_ref_ok_map_x_k_here_2963(_n: i32) -> (Option<i64>, Result<String, String>) { #[allow(unused_mut)] let mut a: Result<String, String> = Ok("cc".to_string()); let r = { a.as_ref().ok().map(|x| x.len() as i64) }; (r, a) }
pub fn ok_pair_a_iter_count_in_2973(h: &Holder<Result<Pair, String>>) -> usize { h.x.iter().count() }
pub fn ok_string_if_let_err_e_a_e_len_else_0_here_2983(_n: i32) -> (usize, Result<String, String>) { let mut v: Result<String, String> = Ok("cc".to_string()); let r = { let a = &v; if let Err(e) = a { e.len() } else { 0 } }; (r, v) }
pub fn ok_string_a_ok_0_2994(a: &Result<String, String>) -> bool { *a == Ok("cc".to_string()) }
pub fn ok_boxed_a_map_x_x_1_3004(a: Result<Box<Own>, String>) -> Result<(Box<Own>, i32), String> { a.map(|x| (x, 1)) }
pub fn ok_pair_a_or_else_e_if_e_len_9_err_e_3014(a: Result<Pair, String>) -> Result<Pair, String> { a.or_else(|e| if e.len() > 9 { Err(e) } else { Ok(Pair(1, 2)) }) }
pub fn ok_text_a_map_or_else_e_e_len_as_i64_3024(a: Result<&'static str, String>) -> i64 { a.map_or_else(|e| e.len() as i64, |x| {let x = &x; x.len() as i64}) }
pub fn ok_boxed_ok_a_here_3034(_n: i32) -> Result<Box<Own>, Box<dyn std::error::Error>> { #[allow(unused_mut)] let mut a: Result<Box<Own>, String> = Ok(Box::new(Own::new(3, "c"))); Ok(a?) }
pub fn ok_tup_a_or_ok_1_3044(a: Result<(i32, String), String>) -> Result<(i32, String), String> { a.or(Ok((1, "a".to_string()))) }
pub fn ok_string_a_here_3054(_n: i32) -> Result<String, String> { #[allow(unused_mut)] let mut a: Result<String, String> = Ok("cc".to_string()); a }
pub fn err_tup_a_as_ref_map_x_k_unwrap_or_1_3064(a: &Result<(i32, String), String>) -> i64 { a.as_ref().map(|x| x.0 as i64).unwrap_or(-1) }
pub fn err_own_a_as_ref_err_map_e_e_len_3074(a: &Result<Own, String>) -> Option<usize> { a.as_ref().err().map(|e| e.len()) }
pub fn err_tup_match_a_ok_x_k_err_e_e_len_a_3084(a: &Result<(i32, String), String>) -> i64 { match a { Ok(x) => x.0 as i64, Err(e) => e.len() as i64 } }
pub fn err_own_format_a_3094(a: &Result<Own, String>) -> String { format!("{a:?}") }
pub fn err_kind_a_ok_3105(a: Result<Kind, String>) -> Option<Kind> { a.ok() }
pub fn err_string_a_and_then_x_if_let_x_x_p_ok_3115(a: Result<String, String>) -> Result<String, String> { a.and_then(|x| if {let x = &x; x.len() > 1} { Ok(x) } else { Err("small".to_string()) }) }
pub fn err_opt_a_unwrap_or_else___1_3125(a: Result<Option<String>, String>) -> Option<String> { a.unwrap_or_else(|_| None) }
pub fn err_f64_ok_a_here_3135(_n: i32) -> Result<f64, String> { #[allow(unused_mut)] let mut a: Result<f64, String> = Err("bad".to_string()); Ok(a?) }
pub fn err_own_let_x_a_map_err_e_e_ok_x_3145(a: Result<Own, String>) -> Result<Own, String> { { let x = a.map_err(|e| e + "!")?; Ok(x) } }
pub fn err_boxed_a_unwrap_or_default_here_3155(_n: i32) -> Box<Own> { #[allow(unused_mut)] let mut a: Result<Box<Own>, String> = Err("bad".to_string()); a.unwrap_or_default() }
pub fn ok_kind_a_unwrap_here_3165(_n: i32) -> Kind { #[allow(unused_mut)] let mut a: Result<Kind, String> = Ok(Kind::Two(3)); a.unwrap() }
pub fn err_i32_a_unwrap_err_3175(a: Result<i32, String>) -> String { a.unwrap_err() }
pub fn ok_f64_if_let_ok_x_a_x_1_in_3185(h: &mut Holder<Result<f64, String>>) { if let Ok(x) = (&mut h.x) { *x = 1.0; } }
pub fn ok_boxed_a_err_x_into_in_3195(h: &mut Holder<Result<Box<Own>, String>>) { *(&mut h.x) = Err("x".into()); }
pub fn ok_text_a_as_mut_map_x_x_2_is_ok_in_3205(h: &mut Holder<Result<&'static str, String>>) -> bool { h.x.as_mut().map(|x| *x = "bé").is_ok() }
pub fn ok_opt_if_let_err_e_a_e_push_3216(a: &mut Result<Option<String>, String>) { if let Err(e) = a { e.push('!'); } }
pub fn hmap_own_a_is_empty_3226(a: &HashMap<String, Own>) -> bool { a.is_empty() }
pub fn hmap_tup_a_get_b_3236<'a>(a: &'a HashMap<String, (i32, String)>) -> Option<&'a (i32, String)> { a.get("b") }
pub fn hmap_string_a_contains_key_b_here_3246(_n: i32) -> (bool, HashMap<String, String>) { #[allow(unused_mut)] let mut a: HashMap<String, String> = HashMap::from([("a".to_string(), "cc".to_string()), ("b".to_string(), "a".to_string()), ("c".to_string(), "bé".to_string()), ("d".to_string(), "a".to_string())]); let r = { a.contains_key("b") }; (r, a) }
pub fn hmap_pair_a_b_in_3256<'a>(h: &'a Holder<HashMap<String, Pair>>) -> &'a Pair { &h.x["b"] }
pub fn hmap_string_a_values_map_x_k_sum_i64_3266(a: &HashMap<String, String>) -> i64 { a.values().map(|x| x.len() as i64).sum::<i64>() }
pub fn hmap_f64_a_keys_count_here_3276(_n: i32) -> (usize, HashMap<String, f64>) { #[allow(unused_mut)] let mut a: HashMap<String, f64> = HashMap::from([("a".to_string(), 3.5), ("b".to_string(), 1.0), ("c".to_string(), 2.25), ("d".to_string(), 1.0)]); let r = { a.keys().count() }; (r, a) }
pub fn hmap_boxed_a_iter_filter___x_let_x_x_p__here_3286(_n: i32) -> (usize, HashMap<String, Box<Own>>) { #[allow(unused_mut)] let mut a: HashMap<String, Box<Own>> = HashMap::from([("a".to_string(), Box::new(Own::new(3, "c"))), ("b".to_string(), Box::new(Own::new(1, "a"))), ("c".to_string(), Box::new(Own::new(2, "b"))), ("d".to_string(), Box::new(Own::new(1, "a")))]); let r = { a.iter().filter(|(_, x)| {let x = *x; x.n > 1}).count() }; (r, a) }
pub fn hmap_kind_a_values_any_x_p_3296(a: &HashMap<String, Kind>) -> bool { a.values().any(|x| !matches!(x, Kind::One)) }
pub fn hmap_opt_a_iter_max_by_key___x_let_x__3306(a: &HashMap<String, Option<String>>) -> bool { a.iter().max_by_key(|(_, x)| {let x = *x; x.iter().count() as i64}).is_some() }
pub fn hmap_own_let_mut_l_vec___a_keys_clone_in_3316(h: &Holder<HashMap<String, Own>>) -> usize { { let mut l: Vec<_> = h.x.keys().cloned().collect(); l.sort(); l.len() } }
pub fn hmap_pair_let_mut_l_vec___a_iter_colle_in_3326(h: &Holder<HashMap<String, Pair>>) -> usize { { let mut l: Vec<_> = h.x.iter().collect(); l.sort_by(|x, y| x.0.cmp(y.0)); l.len() } }
pub fn hmap_string_let_mut_n_0_for_x_in_a_value_3336(a: &HashMap<String, String>) -> i64 { { let mut n = 0; for x in a.values() { n += x.len() as i64; } n } }
pub fn hmap_f64_if_let_some_x_a_get_b_k_else_here_3346(_n: i32) -> (i64, HashMap<String, f64>) { #[allow(unused_mut)] let mut a: HashMap<String, f64> = HashMap::from([("a".to_string(), 3.5), ("b".to_string(), 1.0), ("c".to_string(), 2.25), ("d".to_string(), 1.0)]); let r = { if let Some(x) = a.get("b") { *x as i64 } else { 0 } }; (r, a) }
pub fn hmap_f64_a_get_b_cloned_here_3356(_n: i32) -> (Option<f64>, HashMap<String, f64>) { #[allow(unused_mut)] let mut a: HashMap<String, f64> = HashMap::from([("a".to_string(), 3.5), ("b".to_string(), 1.0), ("c".to_string(), 2.25), ("d".to_string(), 1.0)]); let r = { a.get("b").cloned() }; (r, a) }
pub fn hmap_own_a_values_cloned_collect_vec__3366(a: &HashMap<String, Own>) -> usize { a.values().cloned().collect::<Vec<_>>().len() }
pub fn hmap_i32_a_a_clone_3376(a: &HashMap<String, i32>) -> bool { *a == a.clone() }
pub fn hmap_list_a_values_filter_x_x_1_count_in_3386(h: &Holder<HashMap<String, Vec<i32>>>) -> usize { h.x.values().filter(|x| **x == vec![1]).count() }
pub fn hmap_opt_a_insert_new_to_string_2_in_3396(h: &mut Holder<HashMap<String, Option<String>>>) -> Option<Option<String>> { h.x.insert("new".to_string(), Some("b".to_string())) }
pub fn hmap_text_a_remove_b_3406(a: &mut HashMap<String, &'static str>) -> Option<&'static str> { a.remove("b") }
pub fn hmap_tup_a_remove_z_is_none_here_3416(_n: i32) -> (bool, HashMap<String, (i32, String)>) { #[allow(unused_mut)] let mut a: HashMap<String, (i32, String)> = HashMap::from([("a".to_string(), (3, "c".to_string())), ("b".to_string(), (1, "a".to_string())), ("c".to_string(), (2, "b".to_string())), ("d".to_string(), (1, "a".to_string()))]); let r = { a.remove("z").is_none() }; (r, a) }
pub fn hmap_string_a_retain___x_let_x_x_p_here_3426(_n: i32) -> ((), HashMap<String, String>) { #[allow(unused_mut)] let mut a: HashMap<String, String> = HashMap::from([("a".to_string(), "cc".to_string()), ("b".to_string(), "a".to_string()), ("c".to_string(), "bé".to_string()), ("d".to_string(), "a".to_string())]); let r = { a.retain(|_, x| {let x = &*x; x.len() > 1}); }; (r, a) }
pub fn hmap_pair_a_entry_new_to_string_or_ins_3436(a: &mut HashMap<String, Pair>) { a.entry("new".to_string()).or_insert(Pair(1, 2)); }
pub fn hmap_i32_a_entry_new_to_string_or_ins_3446(a: &mut HashMap<String, i32>) { a.entry("new".to_string()).or_insert_with(|| 1); }
pub fn hmap_kind_a_entry_b_to_string_or_inser_in_3456(h: &mut Holder<HashMap<String, Kind>>) { *h.x.entry("b".to_string()).or_insert(Kind::One) = Kind::Two(3); }
pub fn hmap_opt_a_entry_b_to_string_and_modi_in_3466(h: &mut Holder<HashMap<String, Option<String>>>) { h.x.entry("b".to_string()).and_modify(|x| *x = Some("c".to_string())).or_insert(None); }
pub fn hmap_text_for_x_in_a_values_mut_x_1_3476(a: &mut HashMap<String, &'static str>) { for x in a.values_mut() { *x = "a"; } }
pub fn hmap_tup_for___x_in_a_iter_mut_x_1_here_3486(_n: i32) -> ((), HashMap<String, (i32, String)>) { #[allow(unused_mut)] let mut a: HashMap<String, (i32, String)> = HashMap::from([("a".to_string(), (3, "c".to_string())), ("b".to_string(), (1, "a".to_string())), ("c".to_string(), (2, "b".to_string())), ("d".to_string(), (1, "a".to_string()))]); let r = { for (_, x) in a.iter_mut() { *x = (1, "a".to_string()); } }; (r, a) }
pub fn hmap_string_a_remove_entry_b_is_some_here_3496(_n: i32) -> (bool, HashMap<String, String>) { #[allow(unused_mut)] let mut a: HashMap<String, String> = HashMap::from([("a".to_string(), "cc".to_string()), ("b".to_string(), "a".to_string()), ("c".to_string(), "bé".to_string()), ("d".to_string(), "a".to_string())]); let r = { a.remove_entry("b").is_some() }; (r, a) }
pub fn hmap_pair_std_mem_take_mut_a_len_3506(a: &mut HashMap<String, Pair>) -> usize { std::mem::take(&mut *a).len() }
pub fn hmap_i32_if_a_contains_key_z_a_insert_3516(a: &mut HashMap<String, i32>) { if !a.contains_key("z") { a.insert("new".to_string(), 3); } }
pub fn hmap_dur_a_entry_new_to_string_or_def_in_3526(h: &mut Holder<HashMap<String, Duration>>) { h.x.entry("new".to_string()).or_default(); }
pub fn hmap_f64_a_entry_b_to_string_or_inser_in_3536(h: &mut Holder<HashMap<String, f64>>) { *h.x.entry("b".to_string()).or_insert(1.0) += 2.25; }
pub fn hmap_kind_a_into_iter_map___x_let_x_x__3546(a: HashMap<String, Kind>) -> i64 { a.into_iter().map(|(_, x)| {let x = &x; x.size()}).sum::<i64>() }
pub fn hmap_string_a_into_iter_filter___x_p_col_3556(a: HashMap<String, String>) -> HashMap<String, String> { a.into_iter().filter(|(_, x)| x.len() > 1).collect::<HashMap<String, String>>() }
pub fn bmap_tup_a_len_here_3566(_n: i32) -> (usize, BTreeMap<i32, (i32, String)>) { #[allow(unused_mut)] let mut a: BTreeMap<i32, (i32, String)> = BTreeMap::from([(4, (3, "c".to_string())), (1, (1, "a".to_string())), (3, (2, "b".to_string())), (2, (1, "a".to_string()))]); let r = { a.len() }; (r, a) }
pub fn bmap_own_a_get_1_3576<'a>(a: &'a BTreeMap<i32, Own>) -> Option<&'a Own> { a.get(&1) }
pub fn bmap_pair_a_get_9_is_none_in_3586(h: &Holder<BTreeMap<i32, Pair>>) -> bool { h.x.get(&9).is_none() }
pub fn bmap_string_a_1_in_3596<'a>(h: &'a Holder<BTreeMap<i32, String>>) -> &'a String { &h.x[&1] }
pub fn bmap_pair_a_values_map_x_k_sum_i64_3606(a: &BTreeMap<i32, Pair>) -> i64 { a.values().map(|x| x.0 as i64).sum::<i64>() }
pub fn bmap_i32_a_keys_count_in_3616(h: &Holder<BTreeMap<i32, i32>>) -> usize { h.x.keys().count() }
pub fn bmap_kind_a_iter_map___x_k_max_in_3626(h: &Holder<BTreeMap<i32, Kind>>) -> Option<i64> { h.x.iter().map(|(_, x)| x.size()).max() }
pub fn bmap_boxed_a_values_any_x_p_3636(a: &BTreeMap<i32, Box<Own>>) -> bool { a.values().any(|x| x.n > 1) }
pub fn bmap_text_a_get_key_value_1_is_some_here_3646(_n: i32) -> (bool, BTreeMap<i32, &'static str>) { #[allow(unused_mut)] let mut a: BTreeMap<i32, &'static str> = BTreeMap::from([(4, "cc"), (1, "a"), (3, "bé"), (2, "a")]); let r = { a.get_key_value(&1).is_some() }; (r, a) }
pub fn bmap_tup_let_mut_l_vec___a_keys_clone_here_3656(_n: i32) -> (usize, BTreeMap<i32, (i32, String)>) { #[allow(unused_mut)] let mut a: BTreeMap<i32, (i32, String)> = BTreeMap::from([(4, (3, "c".to_string())), (1, (1, "a".to_string())), (3, (2, "b".to_string())), (2, (1, "a".to_string()))]); let r = { { let mut l: Vec<_> = a.keys().cloned().collect(); l.sort(); l.len() } }; (r, a) }
pub fn bmap_own_let_mut_l_vec___a_iter_colle_3666(a: &BTreeMap<i32, Own>) -> usize { { let mut l: Vec<_> = a.iter().collect(); l.sort_by(|x, y| x.0.cmp(y.0)); l.len() } }
pub fn bmap_pair_let_mut_n_0_for_x_in_a_value_3676(a: &BTreeMap<i32, Pair>) -> i64 { { let mut n = 0; for x in a.values() { n += x.0 as i64; } n } }
pub fn bmap_i32_if_let_some_x_a_get_1_k_else_in_3686(h: &Holder<BTreeMap<i32, i32>>) -> i64 { if let Some(x) = h.x.get(&1) { *x as i64 } else { 0 } }
pub fn bmap_odd_a_clone_in_3696(h: &Holder<BTreeMap<i32, Odd>>) -> BTreeMap<i32, Odd> { h.x.clone() }
pub fn bmap_rc_a_values_cloned_collect_vec__3706(a: &BTreeMap<i32, Rc<Own>>) -> usize { a.values().cloned().collect::<Vec<_>>().len() }
pub fn bmap_dur_a_get_1_some_1_here_3716(_n: i32) -> (bool, BTreeMap<i32, Duration>) { #[allow(unused_mut)] let mut a: BTreeMap<i32, Duration> = BTreeMap::from([(4, Duration::from_millis(3)), (1, Duration::from_millis(1)), (3, Duration::from_millis(2)), (2, Duration::from_millis(1))]); let r = { a.get(&1) == Some(&Duration::from_millis(1)) }; (r, a) }
pub fn bmap_i32_a_values_filter_x_x_1_count_here_3726(_n: i32) -> (usize, BTreeMap<i32, i32>) { #[allow(unused_mut)] let mut a: BTreeMap<i32, i32> = BTreeMap::from([(4, 3), (1, 1), (3, 2), (2, 1)]); let r = { a.values().filter(|x| **x == 1).count() }; (r, a) }
pub fn bmap_kind_a_insert_7_2_3736(a: &mut BTreeMap<i32, Kind>) -> Option<Kind> { a.insert(7, Kind::Named { a: 2, b: "b".to_string() }) }
pub fn bmap_opt_a_remove_1_here_3747(_n: i32) -> (Option<Option<String>>, BTreeMap<i32, Option<String>>) { #[allow(unused_mut)] let mut a: BTreeMap<i32, Option<String>> = BTreeMap::from([(4, Some("c".to_string())), (1, None), (3, Some("b".to_string())), (2, None)]); let r = { a.remove(&1) }; (r, a) }
pub fn bmap_text_a_remove_9_is_none_3757(a: &mut BTreeMap<i32, &'static str>) -> bool { a.remove(&9).is_none() }
pub fn bmap_tup_a_retain___x_let_x_x_p_3767(a: &mut BTreeMap<i32, (i32, String)>) { a.retain(|_, x| {let x = &*x; x.0 > 1}); }
pub fn bmap_string_a_entry_7_or_insert_1_in_3777(h: &mut Holder<BTreeMap<i32, String>>) { h.x.entry(7).or_insert("a".to_string()); }
pub fn bmap_pair_a_entry_7_or_insert_with_1_3788(a: &mut BTreeMap<i32, Pair>) { a.entry(7).or_insert_with(|| Pair(1, 2)); }
pub fn bmap_i32_a_entry_1_or_insert_1_0_in_3798(h: &mut Holder<BTreeMap<i32, i32>>) { *h.x.entry(1).or_insert(1) = 3; }
pub fn bmap_kind_a_entry_1_and_modify_x_x_0_o_in_3808(h: &mut Holder<BTreeMap<i32, Kind>>) { h.x.entry(1).and_modify(|x| *x = Kind::Two(3)).or_insert(Kind::One); }
pub fn bmap_boxed_for_x_in_a_values_mut_x_1_3818(a: &mut BTreeMap<i32, Box<Own>>) { for x in a.values_mut() { *x = Box::new(Own::new(1, "a")); } }
pub fn bmap_text_for___x_in_a_iter_mut_x_1_here_3828(_n: i32) -> ((), BTreeMap<i32, &'static str>) { #[allow(unused_mut)] let mut a: BTreeMap<i32, &'static str> = BTreeMap::from([(4, "cc"), (1, "a"), (3, "bé"), (2, "a")]); let r = { for (_, x) in a.iter_mut() { *x = "a"; } }; (r, a) }
pub fn bmap_tup_a_remove_entry_1_is_some_here_3838(_n: i32) -> (bool, BTreeMap<i32, (i32, String)>) { #[allow(unused_mut)] let mut a: BTreeMap<i32, (i32, String)> = BTreeMap::from([(4, (3, "c".to_string())), (1, (1, "a".to_string())), (3, (2, "b".to_string())), (2, (1, "a".to_string()))]); let r = { a.remove_entry(&1).is_some() }; (r, a) }
pub fn bmap_own_std_mem_take_mut_a_len_3848(a: &mut BTreeMap<i32, Own>) -> usize { std::mem::take(&mut *a).len() }
pub fn bmap_pair_if_a_contains_key_9_a_insert_3858(a: &mut BTreeMap<i32, Pair>) { if !a.contains_key(&9) { a.insert(7, Pair(3, 1)); } }
pub fn bmap_usize_a_entry_7_or_default_in_3868(h: &mut Holder<BTreeMap<i32, usize>>) { h.x.entry(7).or_default(); }
pub fn bmap_usize_a_entry_1_or_insert_1_2_in_3878(h: &mut Holder<BTreeMap<i32, usize>>) { *h.x.entry(1).or_insert(1) += 2; }
pub fn bmap_i32_a_into_iter_map___x_let_x_x__3888(a: BTreeMap<i32, i32>) -> i64 { a.into_iter().map(|(_, x)| {let x = &x; *x as i64}).sum::<i64>() }
pub fn bmap_tup_a_into_iter_filter___x_p_col_3898(a: BTreeMap<i32, (i32, String)>) -> BTreeMap<i32, (i32, String)> { a.into_iter().filter(|(_, x)| x.0 > 1).collect::<BTreeMap<i32, (i32, String)>>() }
pub fn bmap_text_a_first_key_value_map_k_x_k__3908(a: &BTreeMap<i32, &'static str>) -> Option<i64> { a.first_key_value().map(|(k, x)| *k as i64 * (x.len() as i64)) }
pub fn bmap_tup_a_range_2_map___x_k_collect__3918(a: &BTreeMap<i32, (i32, String)>) -> Vec<i64> { a.range(2..).map(|(_, x)| x.0 as i64).collect::<Vec<_>>() }
pub fn bmap_string_a_range_3_next_back_map_k____in_3928(h: &Holder<BTreeMap<i32, String>>) -> Option<i32> { h.x.range(..=3).next_back().map(|(k, _)| *k) }
pub fn bmap_f64_a_iter_map_k_x_k_as_i64_k_co_in_3938(h: &Holder<BTreeMap<i32, f64>>) -> Vec<i64> { h.x.iter().map(|(k, x)| *k as i64 + *x as i64).collect::<Vec<_>>() }
pub fn bmap_i32_a_keys_copied_collect_vec_3948(a: &BTreeMap<i32, i32>) -> Vec<i32> { a.keys().copied().collect::<Vec<_>>() }
pub fn bmap_f64_a_pop_first_3958(a: &mut BTreeMap<i32, f64>) -> Option<(i32, f64)> { a.pop_first() }
pub fn bmap_boxed_a_pop_last_in_3968(h: &mut Holder<BTreeMap<i32, Box<Own>>>) -> Option<(i32, Box<Own>)> { h.x.pop_last() }
pub fn bmap_kind_a_first_entry_map_e_e_key_3978(a: &mut BTreeMap<i32, Kind>) -> Option<i32> { a.first_entry().map(|e| *e.key()) }
pub fn bmap_opt_a_append_mut_btreemap_from_9_in_3988(h: &mut Holder<BTreeMap<i32, Option<String>>>) { h.x.append(&mut BTreeMap::from([(9, Some("c".to_string()))])); }
pub fn bmap_kind_a_into_values_collect_vec_3998(a: BTreeMap<i32, Kind>) -> Vec<Kind> { a.into_values().collect::<Vec<_>>() }
pub fn bmap_i32_a_into_iter_next_4008(a: BTreeMap<i32, i32>) -> Option<(i32, i32)> { a.into_iter().next() }
pub fn run(t: &mut Told) {
    t.one("c0::vec_string_a_len_3", || { let mut p0: Vec<String> = vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]; let r = format!("{:?}", { vec_string_a_len_3(&p0) }); r });
    t.one("c0::vec_f64_a_is_empty_here_13", || { let r = format!("{:?}", { vec_f64_a_is_empty_here_13(1) }); r });
    t.one("c0::vec_string_a_last_23", || { let mut p0: Vec<String> = vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]; let r = format!("{:?}", { vec_string_a_last_23(&p0) }); r });
    t.one("c0::vec_pair_a_get_9_is_none_in_33", || { let mut p0: Holder<Vec<Pair>> = Holder { id: 7, x: vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)], name: "h".to_string() }; let r = format!("{:?}", { vec_pair_a_get_9_is_none_in_33(&p0) }); r });
    t.one("c0::vec_i32_a_get_1_3_map_x_x_len_in_43", || { let mut p0: Holder<Vec<i32>> = Holder { id: 7, x: vec![3, 1, 2, 1], name: "h".to_string() }; let r = format!("{:?}", { vec_i32_a_get_1_3_map_x_x_len_in_43(&p0) }); r });
    t.one("c0::vec_pair_a_1_3_in_53", || { let mut p0: Holder<Vec<Pair>> = Holder { id: 7, x: vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)], name: "h".to_string() }; let r = format!("{:?}", { vec_pair_a_1_3_in_53(&p0) }); r });
    t.one("c0::vec_own_a_1_in_63", || { let mut p0: Holder<Vec<Own>> = Holder { id: 7, x: vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")], name: "h".to_string() }; let r = format!("{:?}", { vec_own_a_1_in_63(&p0) }); r });
    t.one("c0::vec_opt_a_in_73", || { let mut p0: Holder<Vec<Option<String>>> = Holder { id: 7, x: vec![Some("c".to_string()), None, Some("b".to_string()), None], name: "h".to_string() }; let r = format!("{:?}", { vec_opt_a_in_73(&p0) }); r });
    t.one("c0::vec_kind_a_split_last_map_x_r_r_len_x_in_83", || { let mut p0: Holder<Vec<Kind>> = Holder { id: 7, x: vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One], name: "h".to_string() }; let r = format!("{:?}", { vec_kind_a_split_last_map_x_r_r_len_x_in_83(&p0) }); r });
    t.one("c0::vec_i32_a_iter_count_93", || { let mut p0: Vec<i32> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_i32_a_iter_count_93(&p0) }); r });
    t.one("c0::vec_kind_a_iter_rposition_x_p_103", || { let mut p0: Vec<Kind> = vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]; let r = format!("{:?}", { vec_kind_a_iter_rposition_x_p_103(&p0) }); r });
    t.one("c0::vec_opt_a_iter_any_x_p_in_113", || { let mut p0: Holder<Vec<Option<String>>> = Holder { id: 7, x: vec![Some("c".to_string()), None, Some("b".to_string()), None], name: "h".to_string() }; let r = format!("{:?}", { vec_opt_a_iter_any_x_p_in_113(&p0) }); r });
    t.one("c0::vec_own_a_iter_all_x_p_in_123", || { let mut p0: Holder<Vec<Own>> = Holder { id: 7, x: vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")], name: "h".to_string() }; let r = format!("{:?}", { vec_own_a_iter_all_x_p_in_123(&p0) }); r });
    t.one("c0::vec_opt_a_iter_filter_x_let_x_x_p_co_133", || { let mut p0: Vec<Option<String>> = vec![Some("c".to_string()), None, Some("b".to_string()), None]; let r = format!("{:?}", { vec_opt_a_iter_filter_x_let_x_x_p_co_133(&p0) }); r });
    t.one("c0::vec_own_a_iter_map_x_k_sum_i64_143", || { let mut p0: Vec<Own> = vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; let r = format!("{:?}", { vec_own_a_iter_map_x_k_sum_i64_143(&p0) }); r });
    t.one("c0::vec_pair_a_iter_map_x_k_max_in_153", || { let mut p0: Holder<Vec<Pair>> = Holder { id: 7, x: vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)], name: "h".to_string() }; let r = format!("{:?}", { vec_pair_a_iter_map_x_k_max_in_153(&p0) }); r });
    t.one("c0::vec_i32_a_iter_map_x_k_min_in_163", || { let mut p0: Holder<Vec<i32>> = Holder { id: 7, x: vec![3, 1, 2, 1], name: "h".to_string() }; let r = format!("{:?}", { vec_i32_a_iter_map_x_k_min_in_163(&p0) }); r });
    t.one("c0::vec_f64_a_iter_rev_map_x_k_collect_v_173", || { let mut p0: Vec<f64> = vec![3.5, 1.0, 2.25, 1.0]; let r = format!("{:?}", { vec_f64_a_iter_rev_map_x_k_collect_v_173(&p0) }); r });
    t.one("c0::vec_boxed_a_iter_enumerate_map_i_x_i_a_here_183", || { let r = format!("{:?}", { vec_boxed_a_iter_enumerate_map_i_x_i_a_here_183(1) }); r });
    t.one("c0::vec_kind_a_iter_take_2_collect_vec_193", || { let mut p0: Vec<Kind> = vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]; let r = format!("{:?}", { vec_kind_a_iter_take_2_collect_vec_193(&p0) }); r });
    t.one("c0::vec_opt_a_iter_take_while_x_let_x_x__in_203", || { let mut p0: Holder<Vec<Option<String>>> = Holder { id: 7, x: vec![Some("c".to_string()), None, Some("b".to_string()), None], name: "h".to_string() }; let r = format!("{:?}", { vec_opt_a_iter_take_while_x_let_x_x__in_203(&p0) }); r });
    t.one("c0::vec_text_a_iter_map_while_x_if_p_some_213", || { let mut p0: Vec<&'static str> = vec!["cc", "a", "bé", "a"]; let r = format!("{:?}", { vec_text_a_iter_map_while_x_if_p_some_213(&p0) }); r });
    t.one("c0::vec_tup_a_iter_filter_map_x_if_p_som_here_223", || { let r = format!("{:?}", { vec_tup_a_iter_filter_map_x_if_p_som_here_223(1) }); r });
    t.one("c0::vec_string_a_iter_zip_a_iter_skip_1_map_here_233", || { let r = format!("{:?}", { vec_string_a_iter_zip_a_iter_skip_1_map_here_233(1) }); r });
    t.one("c0::vec_pair_a_iter_chain_a_iter_count_243", || { let mut p0: Vec<Pair> = vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = format!("{:?}", { vec_pair_a_iter_chain_a_iter_count_243(&p0) }); r });
    t.one("c0::vec_i32_a_iter_try_fold_0i64_n_x_if__253", || { let mut p0: Vec<i32> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_i32_a_iter_try_fold_0i64_n_x_if__253(&p0) }); r });
    t.one("c0::vec_kind_a_iter_scan_0i64_n_x_n_k_som_in_263", || { let mut p0: Holder<Vec<Kind>> = Holder { id: 7, x: vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One], name: "h".to_string() }; let r = format!("{:?}", { vec_kind_a_iter_scan_0i64_n_x_n_k_som_in_263(&p0) }); r });
    t.one("c0::vec_i32_a_iter_min_by_key_x_let_x_x__273", || { let mut p0: Vec<i32> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_i32_a_iter_min_by_key_x_let_x_x__273(&p0) }); r });
    t.one("c0::vec_pair_a_iter_last_283", || { let mut p0: Vec<Pair> = vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = format!("{:?}", { vec_pair_a_iter_last_283(&p0) }); r });
    t.one("c0::vec_own_a_iter_next_293", || { let mut p0: Vec<Own> = vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; let r = format!("{:?}", { vec_own_a_iter_next_293(&p0) }); r });
    t.one("c0::vec_tup_a_iter_inspect___count_here_303", || { let r = format!("{:?}", { vec_tup_a_iter_inspect___count_here_303(1) }); r });
    t.one("c0::vec_own_a_iter_peekable_peek_map_x_l_313", || { let mut p0: Vec<Own> = vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; let r = format!("{:?}", { vec_own_a_iter_peekable_peek_map_x_l_313(&p0) }); r });
    t.one("c0::vec_pair_a_windows_2_map_w_let_x_w_1__323", || { let mut p0: Vec<Pair> = vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = format!("{:?}", { vec_pair_a_windows_2_map_w_let_x_w_1__323(&p0) }); r });
    t.one("c0::vec_i32_a_chunks_3_map_c_c_len_colle_in_333", || { let mut p0: Holder<Vec<i32>> = Holder { id: 7, x: vec![3, 1, 2, 1], name: "h".to_string() }; let r = format!("{:?}", { vec_i32_a_chunks_3_map_c_c_len_colle_in_333(&p0) }); r });
    t.one("c0::vec_kind_a_chunks_exact_2_map_c_let_x_in_343", || { let mut p0: Holder<Vec<Kind>> = Holder { id: 7, x: vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One], name: "h".to_string() }; let r = format!("{:?}", { vec_kind_a_chunks_exact_2_map_c_let_x_in_343(&p0) }); r });
    t.one("c0::vec_boxed_a_split_x_p_map_c_c_len_coll_353", || { let mut p0: Vec<Box<Own>> = vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]; let r = format!("{:?}", { vec_boxed_a_split_x_p_map_c_c_len_coll_353(&p0) }); r });
    t.one("c0::vec_text_a_binary_search_by_x_k_cmp_2_here_363", || { let r = format!("{:?}", { vec_text_a_binary_search_by_x_k_cmp_2_here_363(1) }); r });
    t.one("c0::vec_tup_a_partition_point_x_p_here_373", || { let r = format!("{:?}", { vec_tup_a_partition_point_x_p_here_373(1) }); r });
    t.one("c0::vec_own_a_is_sorted_by_key_x_k_383", || { let mut p0: Vec<Own> = vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; let r = format!("{:?}", { vec_own_a_is_sorted_by_key_x_k_383(&p0) }); r });
    t.one("c0::vec_u64_a_first_cloned_393", || { let mut p0: Vec<u64> = vec![3, 18446744073709551615, 2, 1]; let r = format!("{:?}", { vec_u64_a_first_cloned_393(&p0) }); r });
    t.one("c0::vec_string_a_last_cloned_unwrap_in_403", || { let mut p0: Holder<Vec<String>> = Holder { id: 7, x: vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()], name: "h".to_string() }; let r = format!("{:?}", { vec_string_a_last_cloned_unwrap_in_403(&p0) }); r });
    t.one("c0::vec_odd_a_iter_cloned_collect_vec_413", || { let mut p0: Vec<Odd> = vec![Odd(3), Odd(-1), Odd(2), Odd(1)]; let r = format!("{:?}", { vec_odd_a_iter_cloned_collect_vec_413(&p0) }); r });
    t.one("c0::vec_boxed_a_iter_cloned_rev_collect_ve_in_423", || { let mut p0: Holder<Vec<Box<Own>>> = Holder { id: 7, x: vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))], name: "h".to_string() }; let r = format!("{:?}", { vec_boxed_a_iter_cloned_rev_collect_ve_in_423(&p0) }); r });
    t.one("c0::vec_i32_a_1_to_vec_in_433", || { let mut p0: Holder<Vec<i32>> = Holder { id: 7, x: vec![3, 1, 2, 1], name: "h".to_string() }; let r = format!("{:?}", { vec_i32_a_1_to_vec_in_433(&p0) }); r });
    t.one("c0::vec_u8_a_0_443", || { let mut p0: Vec<u8> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_u8_a_0_443(&p0) }); r });
    t.one("c0::vec_bool_a_iter_copied_collect_vec_here_453", || { let r = format!("{:?}", { vec_bool_a_iter_copied_collect_vec_here_453(1) }); r });
    t.one("c0::vec_arr_a_iter_copied_last_unwrap_here_463", || { let r = format!("{:?}", { vec_arr_a_iter_copied_last_unwrap_here_463(1) }); r });
    t.one("c0::vec_usize_a_contains_2_473", || { let mut p0: Vec<usize> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_usize_a_contains_2_473(&p0) }); r });
    t.one("c0::vec_char_a_ends_with_0_1_483", || { let mut p0: Vec<char> = vec!['c', 'a', 'ß', 'a']; let r = format!("{:?}", { vec_char_a_ends_with_0_1_483(&p0) }); r });
    t.one("c0::vec_pair_a_iter_position_x_x_2_in_493", || { let mut p0: Holder<Vec<Pair>> = Holder { id: 7, x: vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)], name: "h".to_string() }; let r = format!("{:?}", { vec_pair_a_iter_position_x_x_2_in_493(&p0) }); r });
    t.one("c0::vec_list_a_1_a_3_504", || { let mut p0: Vec<Vec<i32>> = vec![vec![3, 1], vec![1], vec![2, 2, 2], vec![1]]; let r = format!("{:?}", { vec_list_a_1_a_3_504(&p0) }); r });
    t.one("c0::vec_dur_a_2_a_2_in_514", || { let mut p0: Holder<Vec<Duration>> = Holder { id: 7, x: vec![Duration::from_millis(3), Duration::from_millis(1), Duration::from_millis(2), Duration::from_millis(1)], name: "h".to_string() }; let r = format!("{:?}", { vec_dur_a_2_a_2_in_514(&p0) }); r });
    t.one("c0::vec_u64_a_iter_eq_a_iter_in_524", || { let mut p0: Holder<Vec<u64>> = Holder { id: 7, x: vec![3, 18446744073709551615, 2, 1], name: "h".to_string() }; let r = format!("{:?}", { vec_u64_a_iter_eq_a_iter_in_524(&p0) }); r });
    t.one("c0::vec_char_a_iter_min_in_534", || { let mut p0: Holder<Vec<char>> = Holder { id: 7, x: vec!['c', 'a', 'ß', 'a'], name: "h".to_string() }; let r = format!("{:?}", { vec_char_a_iter_min_in_534(&p0) }); r });
    t.one("c0::vec_kind_a_0_a_1_544", || { let mut p0: Vec<Kind> = vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]; let r = format!("{:?}", { vec_kind_a_0_a_1_544(&p0) }); r });
    t.one("c0::vec_list_a_0_cmp_a_2_here_554", || { let r = format!("{:?}", { vec_list_a_0_cmp_a_2_here_554(1) }); r });
    t.one("c0::vec_i32_a_iter_cmp_a_iter_rev_in_564", || { let mut p0: Holder<Vec<i32>> = Holder { id: 7, x: vec![3, 1, 2, 1], name: "h".to_string() }; let r = format!("{:?}", { vec_i32_a_iter_cmp_a_iter_rev_in_564(&p0) }); r });
    t.one("c0::vec_char_a_iter_collect_btreeset___le_here_574", || { let r = format!("{:?}", { vec_char_a_iter_collect_btreeset___le_here_574(1) }); r });
    t.one("c0::vec_usize_a_iter_max_by_x_y_x_partial__in_584", || { let mut p0: Holder<Vec<usize>> = Holder { id: 7, x: vec![3, 1, 2, 1], name: "h".to_string() }; let r = format!("{:?}", { vec_usize_a_iter_max_by_x_y_x_partial__in_584(&p0) }); r });
    t.one("c0::vec_string_a_0_a_2_594", || { let mut p0: Vec<String> = vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]; let r = format!("{:?}", { vec_string_a_0_a_2_594(&p0) }); r });
    t.one("c0::vec_usize_a_iter_collect_hashset___len_here_604", || { let r = format!("{:?}", { vec_usize_a_iter_collect_hashset___len_here_604(1) }); r });
    t.one("c0::vec_i32_a_iter_sum_t_here_614", || { let r = format!("{:?}", { vec_i32_a_iter_sum_t_here_614(1) }); r });
    t.one("c0::vec_u8_a_iter_copied_sum_t_624", || { let mut p0: Vec<u8> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_u8_a_iter_copied_sum_t_624(&p0) }); r });
    t.one("c0::vec_i32_a_iter_map_x_x_to_string_col_634", || { let mut p0: Vec<i32> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_i32_a_iter_map_x_x_to_string_col_634(&p0) }); r });
    t.one("c0::vec_f64_a_iter_map_x_format_x_4_coll_in_644", || { let mut p0: Holder<Vec<f64>> = Holder { id: 7, x: vec![3.5, 1.0, 2.25, 1.0], name: "h".to_string() }; let r = format!("{:?}", { vec_f64_a_iter_map_x_format_x_4_coll_in_644(&p0) }); r });
    t.one("c0::vec_string_a_concat_654", || { let mut p0: Vec<String> = vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]; let r = format!("{:?}", { vec_string_a_concat_654(&p0) }); r });
    t.one("c0::vec_pair_format_a_iter_map_x_k_collec_here_664", || { let r = format!("{:?}", { vec_pair_format_a_iter_map_x_k_collec_here_664(1) }); r });
    t.one("c0::vec_string_let_mut_n_0_for_x_in_a_iter__674", || { let mut p0: Vec<String> = vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]; let r = format!("{:?}", { vec_string_let_mut_n_0_for_x_in_a_iter__674(&p0) }); r });
    t.one("c0::vec_f64_let_mut_i_0_let_mut_n_0_whil_684", || { let mut p0: Vec<f64> = vec![3.5, 1.0, 2.25, 1.0]; let r = format!("{:?}", { vec_f64_let_mut_i_0_let_mut_n_0_whil_684(&p0) }); r });
    t.one("c0::vec_boxed_match_a_x___k_1___2_in_694", || { let mut p0: Holder<Vec<Box<Own>>> = Holder { id: 7, x: vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))], name: "h".to_string() }; let r = format!("{:?}", { vec_boxed_match_a_x___k_1___2_in_694(&p0) }); r });
    t.one("c0::vec_text_if_let_x_y_rest_a_k_rest_len_in_704", || { let mut p0: Holder<Vec<&'static str>> = Holder { id: 7, x: vec!["cc", "a", "bé", "a"], name: "h".to_string() }; let r = format!("{:?}", { vec_text_if_let_x_y_rest_a_k_rest_len_in_704(&p0) }); r });
    t.one("c0::array_boxed_a_get_1_in_714", || { let mut p0: Holder<[Box<Own>; 4]> = Holder { id: 7, x: [Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))], name: "h".to_string() }; let r = format!("{:?}", { array_boxed_a_get_1_in_714(&p0) }); r });
    t.one("c0::array_f64_a_1_in_724", || { let mut p0: Holder<[f64; 4]> = Holder { id: 7, x: [3.5, 1.0, 2.25, 1.0], name: "h".to_string() }; let r = format!("{:?}", { array_f64_a_1_in_724(&p0) }); r });
    t.one("c0::array_string_a_iter_count_in_734", || { let mut p0: Holder<[String; 4]> = Holder { id: 7, x: ["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()], name: "h".to_string() }; let r = format!("{:?}", { array_string_a_iter_count_in_734(&p0) }); r });
    t.one("c0::array_pair_a_iter_filter_x_let_x_x_p_co_here_744", || { let r = format!("{:?}", { array_pair_a_iter_filter_x_let_x_x_p_co_here_744(1) }); r });
    t.one("c0::array_string_a_iter_map_x_k_min_in_754", || { let mut p0: Holder<[String; 4]> = Holder { id: 7, x: ["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()], name: "h".to_string() }; let r = format!("{:?}", { array_string_a_iter_map_x_k_min_in_754(&p0) }); r });
    t.one("c0::array_pair_a_iter_take_while_x_let_x_x__here_764", || { let r = format!("{:?}", { array_pair_a_iter_take_while_x_let_x_x__here_764(1) }); r });
    t.one("c0::array_string_a_iter_flat_map_x_vec_k_2_co_in_774", || { let mut p0: Holder<[String; 4]> = Holder { id: 7, x: ["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()], name: "h".to_string() }; let r = format!("{:?}", { array_string_a_iter_flat_map_x_vec_k_2_co_in_774(&p0) }); r });
    t.one("c0::array_tup_a_iter_partition_vec_t___x_l_784", || { let mut p0: [(i32, String); 4] = [(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]; let r = format!("{:?}", { array_tup_a_iter_partition_vec_t___x_l_784(&p0) }); r });
    t.one("c0::array_text_a_iter_next_back_in_794", || { let mut p0: Holder<[&'static str; 4]> = Holder { id: 7, x: ["cc", "a", "bé", "a"], name: "h".to_string() }; let r = format!("{:?}", { array_text_a_iter_next_back_in_794(&p0) }); r });
    t.one("c0::array_opt_a_chunks_exact_2_map_c_let_x_here_804", || { let r = format!("{:?}", { array_opt_a_chunks_exact_2_map_c_let_x_here_804(1) }); r });
    t.one("c0::array_text_a_binary_search_by_key_2_x_k_in_814", || { let mut p0: Holder<[&'static str; 4]> = Holder { id: 7, x: ["cc", "a", "bé", "a"], name: "h".to_string() }; let r = format!("{:?}", { array_text_a_binary_search_by_key_2_x_k_in_814(&p0) }); r });
    t.one("c0::array_char_a_2_clone_here_824", || { let r = format!("{:?}", { array_char_a_2_clone_here_824(1) }); r });
    t.one("c0::array_u8_a_iter_copied_collect_vec_834", || { let mut p0: [u8; 4] = [3, 1, 2, 1]; let r = format!("{:?}", { array_u8_a_iter_copied_collect_vec_834(&p0) }); r });
    t.one("c0::array_bool_a_starts_with_0_844", || { let mut p0: [bool; 4] = [true, false, true, false]; let r = format!("{:?}", { array_bool_a_starts_with_0_844(&p0) }); r });
    t.one("c0::array_pair_a_iter_eq_a_iter_854", || { let mut p0: [Pair; 4] = [Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = format!("{:?}", { array_pair_a_iter_eq_a_iter_854(&p0) }); r });
    t.one("c0::array_odd_a_0_a_1_in_864", || { let mut p0: Holder<[Odd; 4]> = Holder { id: 7, x: [Odd(3), Odd(-1), Odd(2), Odd(1)], name: "h".to_string() }; let r = format!("{:?}", { array_odd_a_0_a_1_in_864(&p0) }); r });
    t.one("c0::array_kind_a_0_a_2_874", || { let mut p0: [Kind; 4] = [Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]; let r = format!("{:?}", { array_kind_a_0_a_2_874(&p0) }); r });
    t.one("c0::array_usize_a_iter_copied_sum_t_884", || { let mut p0: [usize; 4] = [3, 1, 2, 1]; let r = format!("{:?}", { array_usize_a_iter_copied_sum_t_884(&p0) }); r });
    t.one("c0::array_pair_format_a_894", || { let mut p0: [Pair; 4] = [Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = format!("{:?}", { array_pair_format_a_894(&p0) }); r });
    t.one("c0::array_string_let_mut_i_0_let_mut_n_0_whil_904", || { let mut p0: [String; 4] = ["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]; let r = format!("{:?}", { array_string_let_mut_i_0_let_mut_n_0_whil_904(&p0) }); r });
    t.one("c0::slice_opt_a_first_914", || { let r = format!("{:?}", { slice_opt_a_first_914(&[Some("c".to_string()), None, Some("b".to_string()), None]) }); r });
    t.one("c0::slice_opt_a_1_924", || { let r = format!("{:?}", { slice_opt_a_1_924(&[Some("c".to_string()), None, Some("b".to_string()), None]) }); r });
    t.one("c0::slice_opt_a_934", || { let r = format!("{:?}", { slice_opt_a_934(&[Some("c".to_string()), None, Some("b".to_string()), None]) }); r });
    t.one("c0::slice_opt_a_iter_position_x_p_944", || { let r = format!("{:?}", { slice_opt_a_iter_position_x_p_944(&[Some("c".to_string()), None, Some("b".to_string()), None]) }); r });
    t.one("c0::slice_opt_a_iter_filter_x_let_x_x_p_co_954", || { let r = format!("{:?}", { slice_opt_a_iter_filter_x_let_x_x_p_co_954(&[Some("c".to_string()), None, Some("b".to_string()), None]) }); r });
    t.one("c0::slice_opt_a_iter_map_x_k_product_i64_964", || { let r = format!("{:?}", { slice_opt_a_iter_map_x_k_product_i64_964(&[Some("c".to_string()), None, Some("b".to_string()), None]) }); r });
    t.one("c0::slice_opt_a_iter_take_while_x_let_x_x__974", || { let r = format!("{:?}", { slice_opt_a_iter_take_while_x_let_x_x__974(&[Some("c".to_string()), None, Some("b".to_string()), None]) }); r });
    t.one("c0::slice_opt_a_iter_zip_a_iter_skip_1_map_984", || { let r = format!("{:?}", { slice_opt_a_iter_zip_a_iter_skip_1_map_984(&[Some("c".to_string()), None, Some("b".to_string()), None]) }); r });
    t.one("c0::slice_opt_a_iter_partition_vec_t___x_l_994", || { let r = format!("{:?}", { slice_opt_a_iter_partition_vec_t___x_l_994(&[Some("c".to_string()), None, Some("b".to_string()), None]) }); r });
    t.one("c0::slice_opt_a_iter_next_1004", || { let r = format!("{:?}", { slice_opt_a_iter_next_1004(&[Some("c".to_string()), None, Some("b".to_string()), None]) }); r });
    t.one("c0::slice_opt_a_windows_2_map_w_let_x_w_1__1014", || { let r = format!("{:?}", { slice_opt_a_windows_2_map_w_let_x_w_1__1014(&[Some("c".to_string()), None, Some("b".to_string()), None]) }); r });
    t.one("c0::slice_opt_a_binary_search_by_x_k_cmp_2_1024", || { let r = format!("{:?}", { slice_opt_a_binary_search_by_x_k_cmp_2_1024(&[Some("c".to_string()), None, Some("b".to_string()), None]) }); r });
    t.one("c0::slice_opt_a_first_cloned_1034", || { let r = format!("{:?}", { slice_opt_a_first_cloned_1034(&[Some("c".to_string()), None, Some("b".to_string()), None]) }); r });
    t.one("c0::slice_f64_a_1_to_vec_1044", || { let r = format!("{:?}", { slice_f64_a_1_to_vec_1044(&[3.5, 1.0, 2.25, 1.0]) }); r });
    t.one("c0::slice_i32_a_iter_copied_last_unwrap_1054", || { let r = format!("{:?}", { slice_i32_a_iter_copied_last_unwrap_1054(&[3, 1, 2, 1]) }); r });
    t.one("c0::slice_i32_a_iter_filter_x_x_1_count_1064", || { let r = format!("{:?}", { slice_i32_a_iter_filter_x_x_1_count_1064(&[3, 1, 2, 1]) }); r });
    t.one("c0::slice_dur_a_iter_min_1074", || { let r = format!("{:?}", { slice_dur_a_iter_min_1074(&[Duration::from_millis(3), Duration::from_millis(1), Duration::from_millis(2), Duration::from_millis(1)]) }); r });
    t.one("c0::slice_pair_a_iter_cmp_a_iter_rev_1084", || { let r = format!("{:?}", { slice_pair_a_iter_cmp_a_iter_rev_1084(&[Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]) }); r });
    t.one("c0::slice_rc_a_0_a_2_1094", || { let r = format!("{:?}", { slice_rc_a_0_a_2_1094(&[Rc::new(Own::new(3, "c")), Rc::new(Own::new(1, "a")), Rc::new(Own::new(2, "b")), Rc::new(Own::new(1, "a"))]) }); r });
    t.one("c0::slice_f64_a_iter_product_t_1104", || { let r = format!("{:?}", { slice_f64_a_iter_product_t_1104(&[3.5, 1.0, 2.25, 1.0]) }); r });
    t.one("c0::slice_pair_format_a_1114", || { let r = format!("{:?}", { slice_pair_format_a_1114(&[Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]) }); r });
    t.one("c0::slice_pair_match_a_x___k_1___2_1124", || { let r = format!("{:?}", { slice_pair_match_a_x___k_1___2_1124(&[Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]) }); r });
    t.one("c0::vec_own_a_reverse_in_1134", || { let mut p0: Holder<Vec<Own>> = Holder { id: 7, x: vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")], name: "h".to_string() }; let r = format!("{:?}", { vec_own_a_reverse_in_1134(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_tup_a_rotate_left_1_1144", || { let mut p0: Vec<(i32, String)> = vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]; let r = format!("{:?}", { vec_tup_a_rotate_left_1_1144(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_string_a_rotate_right_1_here_1154", || { let r = format!("{:?}", { vec_string_a_rotate_right_1_here_1154(1) }); r });
    t.one("c0::vec_f64_a_0_2_reverse_here_1164", || { let r = format!("{:?}", { vec_f64_a_0_2_reverse_here_1164(1) }); r });
    t.one("c0::vec_i32_a_first_mut_map_x_x_2_is_som_1174", || { let mut p0: Vec<i32> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_i32_a_first_mut_map_x_x_2_is_som_1174(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_kind_if_let_some_x_a_get_mut_1_x__1184", || { let mut p0: Vec<Kind> = vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]; let r = format!("{:?}", { vec_kind_if_let_some_x_a_get_mut_1_x__1184(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_opt_for_x_in_a_iter_mut_x_1_in_1194", || { let mut p0: Holder<Vec<Option<String>>> = Holder { id: 7, x: vec![Some("c".to_string()), None, Some("b".to_string()), None], name: "h".to_string() }; let r = format!("{:?}", { vec_opt_for_x_in_a_iter_mut_x_1_in_1194(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_own_for_i_x_in_a_iter_mut_enumer_in_1204", || { let mut p0: Holder<Vec<Own>> = Holder { id: 7, x: vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")], name: "h".to_string() }; let r = format!("{:?}", { vec_own_for_i_x_in_a_iter_mut_enumer_in_1204(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_tup_a_iter_mut_filter_x_let_x_x__1214", || { let mut p0: Vec<(i32, String)> = vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]; let r = format!("{:?}", { vec_tup_a_iter_mut_filter_x_let_x_x__1214(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_string_a_sort_by_x_y_k_cmp_let_x_y__here_1224", || { let r = format!("{:?}", { vec_string_a_sort_by_x_y_k_cmp_let_x_y__here_1224(1) }); r });
    t.one("c0::vec_f64_a_sort_by_key_x_reverse_k_here_1234", || { let r = format!("{:?}", { vec_f64_a_sort_by_key_x_reverse_k_here_1234(1) }); r });
    t.one("c0::vec_i32_a_sort_by_cached_key_x_k_1244", || { let mut p0: Vec<i32> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_i32_a_sort_by_cached_key_x_k_1244(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_kind_a_sort_unstable_by_x_y_let_n_1254", || { let mut p0: Vec<Kind> = vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]; let r = format!("{:?}", { vec_kind_a_sort_unstable_by_x_y_let_n_1254(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_opt_let_l_r_a_split_at_mut_2_std_in_1264", || { let mut p0: Holder<Vec<Option<String>>> = Holder { id: 7, x: vec![Some("c".to_string()), None, Some("b".to_string()), None], name: "h".to_string() }; let r = format!("{:?}", { vec_opt_let_l_r_a_split_at_mut_2_std_in_1264(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_own_std_mem_replace_mut_a_0_1_in_1274", || { let mut p0: Holder<Vec<Own>> = Holder { id: 7, x: vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")], name: "h".to_string() }; let r = format!("{:?}", { vec_own_std_mem_replace_mut_a_0_1_in_1274(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_tup_a_split_first_mut_map_x_r_x__1284", || { let mut p0: Vec<(i32, String)> = vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]; let r = format!("{:?}", { vec_tup_a_split_first_mut_map_x_r_x__1284(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_arr_a_sort_here_1294", || { let r = format!("{:?}", { vec_arr_a_sort_here_1294(1) }); r });
    t.one("c0::vec_usize_a_sort_by_x_y_y_cmp_x_here_1304", || { let r = format!("{:?}", { vec_usize_a_sort_by_x_y_y_cmp_x_here_1304(1) }); r });
    t.one("c0::vec_text_a_sort_a_binary_search_2_1314", || { let mut p0: Vec<&'static str> = vec!["cc", "a", "bé", "a"]; let r = format!("{:?}", { vec_text_a_sort_a_binary_search_2_1314(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_text_a_fill_2_1324", || { let mut p0: Vec<&'static str> = vec!["cc", "a", "bé", "a"]; let r = format!("{:?}", { vec_text_a_fill_2_1324(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_odd_a_clone_from_slice_1_1_0_0_in_1334", || { let mut p0: Holder<Vec<Odd>> = Holder { id: 7, x: vec![Odd(3), Odd(-1), Odd(2), Odd(1)], name: "h".to_string() }; let r = format!("{:?}", { vec_odd_a_clone_from_slice_1_1_0_0_in_1334(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_f64_a_copy_from_slice_1_1_0_0_in_1344", || { let mut p0: Holder<Vec<f64>> = Holder { id: 7, x: vec![3.5, 1.0, 2.25, 1.0], name: "h".to_string() }; let r = format!("{:?}", { vec_f64_a_copy_from_slice_1_1_0_0_in_1344(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_u8_std_mem_take_mut_a_0_1354", || { let mut p0: Vec<u8> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_u8_std_mem_take_mut_a_0_1354(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_f64_a_0_0_here_1364", || { let r = format!("{:?}", { vec_f64_a_0_0_here_1364(1) }); r });
    t.one("c0::vec_f64_a_iter_mut_for_each_x_x_x_1_here_1374", || { let r = format!("{:?}", { vec_f64_a_iter_mut_for_each_x_x_x_1_here_1374(1) }); r });
    t.one("c0::vec_pair_if_a_0_a_1_a_swap_0_1_1384", || { let mut p0: Vec<Pair> = vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = format!("{:?}", { vec_pair_if_a_0_a_1_a_swap_0_1_1384(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::slice_boxed_a_reverse_1394", || { let r = format!("{:?}", { slice_boxed_a_reverse_1394(&mut [Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]) }); r });
    t.one("c0::slice_boxed_a_0_2_reverse_1404", || { let r = format!("{:?}", { slice_boxed_a_0_2_reverse_1404(&mut [Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]) }); r });
    t.one("c0::slice_boxed_for_i_x_in_a_iter_mut_enumer_1414", || { let r = format!("{:?}", { slice_boxed_for_i_x_in_a_iter_mut_enumer_1414(&mut [Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]) }); r });
    t.one("c0::slice_boxed_a_sort_by_key_x_reverse_k_1424", || { let r = format!("{:?}", { slice_boxed_a_sort_by_key_x_reverse_k_1424(&mut [Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]) }); r });
    t.one("c0::slice_boxed_std_mem_replace_mut_a_0_1_1434", || { let r = format!("{:?}", { slice_boxed_std_mem_replace_mut_a_0_1_1434(&mut [Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]) }); r });
    t.one("c0::slice_tup_a_sort_by_x_y_y_cmp_x_1444", || { let r = format!("{:?}", { slice_tup_a_sort_by_x_y_y_cmp_x_1444(&mut [(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]) }); r });
    t.one("c0::slice_pair_a_copy_from_slice_1_1_0_0_1454", || { let r = format!("{:?}", { slice_pair_a_copy_from_slice_1_1_0_0_1454(&mut [Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]) }); r });
    t.one("c0::slice_usize_a_iter_mut_for_each_x_x_x_1_1464", || { let r = format!("{:?}", { slice_usize_a_iter_mut_for_each_x_x_x_1_1464(&mut [3, 1, 2, 1]) }); r });
    t.one("c0::array_tup_a_rotate_right_1_1474", || { let mut p0: [(i32, String); 4] = [(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]; let r = format!("{:?}", { array_tup_a_rotate_right_1_1474(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::array_own_for_x_in_a_iter_mut_x_1_1484", || { let mut p0: [Own; 4] = [Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; let r = format!("{:?}", { array_own_for_x_in_a_iter_mut_x_1_1484(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::array_tup_a_sort_unstable_by_x_y_let_n_1494", || { let mut p0: [(i32, String); 4] = [(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]; let r = format!("{:?}", { array_tup_a_sort_unstable_by_x_y_let_n_1494(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::array_arr_a_sort_unstable_1504", || { let mut p0: [[u8; 2]; 4] = [[3, 1], [1, 0], [2, 9], [1, 0]]; let r = format!("{:?}", { array_arr_a_sort_unstable_1504(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::array_i32_a_0_0_1514", || { let mut p0: [i32; 4] = [3, 1, 2, 1]; let r = format!("{:?}", { array_i32_a_0_0_1514(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_own_a_push_2_1524", || { let mut p0: Vec<Own> = vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]; let r = format!("{:?}", { vec_own_a_push_2_1524(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_pair_a_pop_here_1534", || { let r = format!("{:?}", { vec_pair_a_pop_here_1534(1) }); r });
    t.one("c0::vec_i32_a_remove_1_here_1544", || { let r = format!("{:?}", { vec_i32_a_remove_1_here_1544(1) }); r });
    t.one("c0::vec_f64_a_swap_remove_0_here_1554", || { let r = format!("{:?}", { vec_f64_a_swap_remove_0_here_1554(1) }); r });
    t.one("c0::vec_boxed_a_clear_here_1564", || { let r = format!("{:?}", { vec_boxed_a_clear_here_1564(1) }); r });
    t.one("c0::vec_kind_a_retain_x_p_1574", || { let mut p0: Vec<Kind> = vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]; let r = format!("{:?}", { vec_kind_a_retain_x_p_1574(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_opt_a_drain_count_1584", || { let mut p0: Vec<Option<String>> = vec![Some("c".to_string()), None, Some("b".to_string()), None]; let r = format!("{:?}", { vec_opt_a_drain_count_1584(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_own_a_drain_1_3_collect_vec_in_1594", || { let mut p0: Holder<Vec<Own>> = Holder { id: 7, x: vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")], name: "h".to_string() }; let r = format!("{:?}", { vec_own_a_drain_1_3_collect_vec_in_1594(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_tup_a_extend_vec_1_2_1604", || { let mut p0: Vec<(i32, String)> = vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]; let r = format!("{:?}", { vec_tup_a_extend_vec_1_2_1604(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_string_a_extend_1_in_1614", || { let mut p0: Holder<Vec<String>> = Holder { id: 7, x: vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()], name: "h".to_string() }; let r = format!("{:?}", { vec_string_a_extend_1_in_1614(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_f64_a_extend_std_iter_once_0_in_1624", || { let mut p0: Holder<Vec<f64>> = Holder { id: 7, x: vec![3.5, 1.0, 2.25, 1.0], name: "h".to_string() }; let r = format!("{:?}", { vec_f64_a_extend_std_iter_once_0_in_1624(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_i32_a_split_off_2_1634", || { let mut p0: Vec<i32> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_i32_a_split_off_2_1634(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_kind_a_dedup_by_key_x_k_here_1644", || { let r = format!("{:?}", { vec_kind_a_dedup_by_key_x_k_here_1644(1) }); r });
    t.one("c0::vec_opt_a_reserve_10_here_1654", || { let r = format!("{:?}", { vec_opt_a_reserve_10_here_1654(1) }); r });
    t.one("c0::vec_text_a_shrink_to_fit_1664", || { let mut p0: Vec<&'static str> = vec!["cc", "a", "bé", "a"]; let r = format!("{:?}", { vec_text_a_shrink_to_fit_1664(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_tup_while_let_some_x_a_pop_let_x_1674", || { let mut p0: Vec<(i32, String)> = vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]; let r = format!("{:?}", { vec_tup_while_let_some_x_a_pop_let_x_1674(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_string_std_mem_take_mut_a_len_in_1684", || { let mut p0: Holder<Vec<String>> = Holder { id: 7, x: vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()], name: "h".to_string() }; let r = format!("{:?}", { vec_string_std_mem_take_mut_a_len_in_1684(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_pair_a_vec_1_1694", || { let mut p0: Vec<Pair> = vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]; let r = format!("{:?}", { vec_pair_a_vec_1_1694(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_i32_a_iter_position_x_p_map_i_a__in_1704", || { let mut p0: Holder<Vec<i32>> = Holder { id: 7, x: vec![3, 1, 2, 1], name: "h".to_string() }; let r = format!("{:?}", { vec_i32_a_iter_position_x_p_map_i_a__in_1704(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_kind_let_mut_b_vec_0_std_mem_swap_in_1714", || { let mut p0: Holder<Vec<Kind>> = Holder { id: 7, x: vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One], name: "h".to_string() }; let r = format!("{:?}", { vec_kind_let_mut_b_vec_0_std_mem_swap_in_1714(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_usize_a_resize_6_2_1724", || { let mut p0: Vec<usize> = vec![3, 1, 2, 1]; let r = format!("{:?}", { vec_usize_a_resize_6_2_1724(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_char_a_extend_a_clone_into_iter_t_here_1734", || { let r = format!("{:?}", { vec_char_a_extend_a_clone_into_iter_t_here_1734(1) }); r });
    t.one("c0::vec_pair_a_push_a_0_clone_here_1744", || { let r = format!("{:?}", { vec_pair_a_push_a_0_clone_here_1744(1) }); r });
    t.one("c0::vec_rc_a_dedup_1754", || { let mut p0: Vec<Rc<Own>> = vec![Rc::new(Own::new(3, "c")), Rc::new(Own::new(1, "a")), Rc::new(Own::new(2, "b")), Rc::new(Own::new(1, "a"))]; let r = format!("{:?}", { vec_rc_a_dedup_1754(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_dur_a_sort_a_dedup_1764", || { let mut p0: Vec<Duration> = vec![Duration::from_millis(3), Duration::from_millis(1), Duration::from_millis(2), Duration::from_millis(1)]; let r = format!("{:?}", { vec_dur_a_sort_a_dedup_1764(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_f64_a_extend_0_1_in_1774", || { let mut p0: Holder<Vec<f64>> = Holder { id: 7, x: vec![3.5, 1.0, 2.25, 1.0], name: "h".to_string() }; let r = format!("{:?}", { vec_f64_a_extend_0_1_in_1774(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_tup_if_a_capacity_4_a_push_1_in_1784", || { let mut p0: Holder<Vec<(i32, String)>> = Holder { id: 7, x: vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())], name: "h".to_string() }; let r = format!("{:?}", { vec_tup_if_a_capacity_4_a_push_1_in_1784(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::vec_kind_a_into_iter_next_1794", || { let r = format!("{:?}", { vec_kind_a_into_iter_next_1794(vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]) }); r });
    t.one("c0::vec_i32_a_into_iter_nth_1_1804", || { let r = format!("{:?}", { vec_i32_a_into_iter_nth_1_1804(vec![3, 1, 2, 1]) }); r });
    t.one("c0::vec_pair_a_into_iter_filter_x_p_colle_here_1814", || { let r = format!("{:?}", { vec_pair_a_into_iter_filter_x_p_colle_here_1814(1) }); r });
    t.one("c0::vec_own_a_into_iter_partition_vec____here_1824", || { let r = format!("{:?}", { vec_own_a_into_iter_partition_vec____here_1824(1) }); r });
    t.one("c0::vec_opt_a_into_iter_map_x_1_x_unzip__here_1834", || { let r = format!("{:?}", { vec_opt_a_into_iter_map_x_1_x_unzip__here_1834(1) }); r });
    t.one("c0::vec_f64_a_into_iter_find_x_p_1844", || { let r = format!("{:?}", { vec_f64_a_into_iter_find_x_p_1844(vec![3.5, 1.0, 2.25, 1.0]) }); r });
    t.one("c0::vec_string_a_into_iter_map_x_some_x_col_1854", || { let r = format!("{:?}", { vec_string_a_into_iter_map_x_some_x_col_1854(vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]) }); r });
    t.one("c0::vec_opt_a_into_iter_max_by_key_x_k_1864", || { let r = format!("{:?}", { vec_opt_a_into_iter_max_by_key_x_k_1864(vec![Some("c".to_string()), None, Some("b".to_string()), None]) }); r });
    t.one("c0::vec_kind_a_into_iter_map_box_new_coll_1874", || { let r = format!("{:?}", { vec_kind_a_into_iter_map_box_new_coll_1874(vec![Kind::Two(3), Kind::One, Kind::Named { a: 2, b: "b".to_string() }, Kind::One]) }); r });
    t.one("c0::vec_i32_a_into_boxed_slice_1884", || { let r = format!("{:?}", { vec_i32_a_into_boxed_slice_1884(vec![3, 1, 2, 1]) }); r });
    t.one("c0::vec_pair_vecdeque_from_a_1894", || { let r = format!("{:?}", { vec_pair_vecdeque_from_a_1894(vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]) }); r });
    t.one("c0::vec_own_let_mut_l_vec_with_capacity__1904", || { let r = format!("{:?}", { vec_own_let_mut_l_vec_with_capacity__1904(vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]) }); r });
    t.one("c0::vec_opt_let_mut_it_a_into_iter_peeka_here_1914", || { let r = format!("{:?}", { vec_opt_let_mut_it_a_into_iter_peeka_here_1914(1) }); r });
    t.one("c0::vec_own_a_into_iter_collect_btreeset_1924", || { let r = format!("{:?}", { vec_own_a_into_iter_collect_btreeset_1924(vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]) }); r });
    t.one("c0::vec_list_a_into_iter_collect_binaryhe_1934", || { let r = format!("{:?}", { vec_list_a_into_iter_collect_binaryhe_1934(vec![vec![3, 1], vec![1], vec![2, 2, 2], vec![1]]) }); r });
    t.one("c0::vec_tup_a_into_iter_collect_hashset__1944", || { let r = format!("{:?}", { vec_tup_a_into_iter_collect_hashset__1944(vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]) }); r });
    t.one("c0::vec_usize_a_into_iter_sum_t_1954", || { let r = format!("{:?}", { vec_usize_a_into_iter_sum_t_1954(vec![3, 1, 2, 1]) }); r });
    t.one("c0::vec_string_a_into_iter_map_x_x_to_upper_1964", || { let r = format!("{:?}", { vec_string_a_into_iter_map_x_x_to_upper_1964(vec!["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]) }); r });
    t.one("c0::vec_char_a_0_1_2_3_here_1974", || { let r = format!("{:?}", { vec_char_a_0_1_2_3_here_1974(1) }); r });
    t.one("c0::vec_string_a_here_1984", || { let r = format!("{:?}", { vec_string_a_here_1984(1) }); r });
    t.one("c0::vec_tup_a_1_here_1994", || { let r = format!("{:?}", { vec_tup_a_1_here_1994(1) }); r });
    t.one("c0::array_text_a_iter_map_x_k_sum_i64_here_2004", || { let r = format!("{:?}", { array_text_a_iter_map_x_k_sum_i64_here_2004(1) }); r });
    t.one("c0::array_boxed_a_map_x_let_x_x_k_2014", || { let r = format!("{:?}", { array_boxed_a_map_x_let_x_x_k_2014([Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]) }); r });
    t.one("c0::array_f64_let_x_y_a_y_x_here_2024", || { let r = format!("{:?}", { array_f64_let_x_y_a_y_x_here_2024(1) }); r });
    t.one("c0::array_string_a_len_2034", || { let r = format!("{:?}", { array_string_a_len_2034(["cc".to_string(), "a".to_string(), "bé".to_string(), "a".to_string()]) }); r });
    t.one("c0::array_tup_vec_from_a_2044", || { let r = format!("{:?}", { array_tup_vec_from_a_2044([(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]) }); r });
    t.one("c0::array_boxed_a_to_vec_here_2054", || { let r = format!("{:?}", { array_boxed_a_to_vec_here_2054(1) }); r });
    t.one("c0::array_char_a_1_1_1_1_2064", || { let r = format!("{:?}", { array_char_a_1_1_1_1_2064(['c', 'a', 'ß', 'a']) }); r });
    t.one("c0::array_own_a_2074", || { let r = format!("{:?}", { array_own_a_2074([Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]) }); r });
    t.one("c0::deque_pair_a_len_here_2084", || { let r = format!("{:?}", { deque_pair_a_len_here_2084(1) }); r });
    t.one("c0::deque_own_a_back_2094", || { let mut p0: VecDeque<Own> = VecDeque::from(vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]); let r = format!("{:?}", { deque_own_a_back_2094(&p0) }); r });
    t.one("c0::deque_tup_a_get_2_in_2104", || { let mut p0: Holder<VecDeque<(i32, String)>> = Holder { id: 7, x: VecDeque::from(vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]), name: "h".to_string() }; let r = format!("{:?}", { deque_tup_a_get_2_in_2104(&p0) }); r });
    t.one("c0::deque_text_a_iter_map_x_k_collect_vec_2114", || { let mut p0: VecDeque<&'static str> = VecDeque::from(vec!["cc", "a", "bé", "a"]); let r = format!("{:?}", { deque_text_a_iter_map_x_k_collect_vec_2114(&p0) }); r });
    t.one("c0::deque_tup_a_iter_rev_next_2124", || { let mut p0: VecDeque<(i32, String)> = VecDeque::from(vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]); let r = format!("{:?}", { deque_tup_a_iter_rev_next_2124(&p0) }); r });
    t.one("c0::deque_own_a_is_empty_in_2134", || { let mut p0: Holder<VecDeque<Own>> = Holder { id: 7, x: VecDeque::from(vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]), name: "h".to_string() }; let r = format!("{:?}", { deque_own_a_is_empty_in_2134(&p0) }); r });
    t.one("c0::deque_pair_a_range_1_3_count_in_2144", || { let mut p0: Holder<VecDeque<Pair>> = Holder { id: 7, x: VecDeque::from(vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)]), name: "h".to_string() }; let r = format!("{:?}", { deque_pair_a_range_1_3_count_in_2144(&p0) }); r });
    t.one("c0::deque_odd_a_contains_2_in_2154", || { let mut p0: Holder<VecDeque<Odd>> = Holder { id: 7, x: VecDeque::from(vec![Odd(3), Odd(-1), Odd(2), Odd(1)]), name: "h".to_string() }; let r = format!("{:?}", { deque_odd_a_contains_2_in_2154(&p0) }); r });
    t.one("c0::deque_arr_a_clone_in_2164", || { let mut p0: Holder<VecDeque<[u8; 2]>> = Holder { id: 7, x: VecDeque::from(vec![[3, 1], [1, 0], [2, 9], [1, 0]]), name: "h".to_string() }; let r = format!("{:?}", { deque_arr_a_clone_in_2164(&p0) }); r });
    t.one("c0::deque_usize_a_iter_cloned_collect_vec_in_2174", || { let mut p0: Holder<VecDeque<usize>> = Holder { id: 7, x: VecDeque::from(vec![3, 1, 2, 1]), name: "h".to_string() }; let r = format!("{:?}", { deque_usize_a_iter_cloned_collect_vec_in_2174(&p0) }); r });
    t.one("c0::deque_i32_let_mut_n_0_for_x_in_a_n_n_2_in_2184", || { let mut p0: Holder<VecDeque<i32>> = Holder { id: 7, x: VecDeque::from(vec![3, 1, 2, 1]), name: "h".to_string() }; let r = format!("{:?}", { deque_i32_let_mut_n_0_for_x_in_a_n_n_2_in_2184(&p0) }); r });
    t.one("c0::deque_f64_a_push_back_2_2195", || { let mut p0: VecDeque<f64> = VecDeque::from(vec![3.5, 1.0, 2.25, 1.0]); let r = format!("{:?}", { deque_f64_a_push_back_2_2195(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_boxed_a_pop_front_2205", || { let mut p0: VecDeque<Box<Own>> = VecDeque::from(vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]); let r = format!("{:?}", { deque_boxed_a_pop_front_2205(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_text_a_pop_back_in_2215", || { let mut p0: Holder<VecDeque<&'static str>> = Holder { id: 7, x: VecDeque::from(vec!["cc", "a", "bé", "a"]), name: "h".to_string() }; let r = format!("{:?}", { deque_text_a_pop_back_in_2215(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_tup_a_insert_1_0_in_2225", || { let mut p0: Holder<VecDeque<(i32, String)>> = Holder { id: 7, x: VecDeque::from(vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]), name: "h".to_string() }; let r = format!("{:?}", { deque_tup_a_insert_1_0_in_2225(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_own_a_clear_2235", || { let mut p0: VecDeque<Own> = VecDeque::from(vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]); let r = format!("{:?}", { deque_own_a_clear_2235(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_pair_a_truncate_1_here_2245", || { let r = format!("{:?}", { deque_pair_a_truncate_1_here_2245(1) }); r });
    t.one("c0::deque_i32_a_rotate_left_1_here_2255", || { let r = format!("{:?}", { deque_i32_a_rotate_left_1_here_2255(1) }); r });
    t.one("c0::deque_f64_a_swap_0_3_2265", || { let mut p0: VecDeque<f64> = VecDeque::from(vec![3.5, 1.0, 2.25, 1.0]); let r = format!("{:?}", { deque_f64_a_swap_0_3_2265(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_boxed_a_extend_0_1_2275", || { let mut p0: VecDeque<Box<Own>> = VecDeque::from(vec![Box::new(Own::new(3, "c")), Box::new(Own::new(1, "a")), Box::new(Own::new(2, "b")), Box::new(Own::new(1, "a"))]); let r = format!("{:?}", { deque_boxed_a_extend_0_1_2275(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_text_a_drain_2_collect_vec_in_2285", || { let mut p0: Holder<VecDeque<&'static str>> = Holder { id: 7, x: VecDeque::from(vec!["cc", "a", "bé", "a"]), name: "h".to_string() }; let r = format!("{:?}", { deque_text_a_drain_2_collect_vec_in_2285(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_tup_a_append_mut_vecdeque_from_0_in_2295", || { let mut p0: Holder<VecDeque<(i32, String)>> = Holder { id: 7, x: VecDeque::from(vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string()), (1, "a".to_string())]), name: "h".to_string() }; let r = format!("{:?}", { deque_tup_a_append_mut_vecdeque_from_0_in_2295(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_own_if_let_some_x_a_front_mut_x__2305", || { let mut p0: VecDeque<Own> = VecDeque::from(vec![Own::new(3, "c"), Own::new(1, "a"), Own::new(2, "b"), Own::new(1, "a")]); let r = format!("{:?}", { deque_own_if_let_some_x_a_front_mut_x__2305(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::deque_pair_if_let_some_x_a_back_mut_x_2_here_2315", || { let r = format!("{:?}", { deque_pair_if_let_some_x_a_back_mut_x_2_here_2315(1) }); r });
    t.one("c0::deque_i32_while_let_some_x_a_pop_front_here_2325", || { let r = format!("{:?}", { deque_i32_while_let_some_x_a_pop_front_here_2325(1) }); r });
    t.one("c0::deque_f64_std_mem_take_mut_a_here_2335", || { let r = format!("{:?}", { deque_f64_std_mem_take_mut_a_here_2335(1) }); r });
    t.one("c0::deque_boxed_a_into_iter_collect_vec_here_2345", || { let r = format!("{:?}", { deque_boxed_a_into_iter_collect_vec_here_2345(1) }); r });
    t.one("c0::deque_pair_vec_from_a_2355", || { let r = format!("{:?}", { deque_pair_vec_from_a_2355(VecDeque::from(vec![Pair(3, 1), Pair(1, 2), Pair(2, 2), Pair(1, 2)])) }); r });
    t.one("c0::deque_string_let_mut_l_vec_for_x_in_a_l_p_here_2365", || { let r = format!("{:?}", { deque_string_let_mut_l_vec_for_x_in_a_l_p_here_2365(1) }); r });
    t.one("c0::opt_tup_a_is_some_here_2375", || { let r = format!("{:?}", { opt_tup_a_is_some_here_2375(1) }); r });
    t.one("c0::opt_string_a_as_ref_map_x_k_here_2385", || { let r = format!("{:?}", { opt_string_a_as_ref_map_x_k_here_2385(1) }); r });
    t.one("c0::opt_pair_a_as_ref_map_or_1_x_k_2395", || { let mut p0: Option<Pair> = Some(Pair(3, 1)); let r = format!("{:?}", { opt_pair_a_as_ref_map_or_1_x_k_2395(&p0) }); r });
    t.one("c0::opt_i32_a_as_ref_2405", || { let mut p0: Option<i32> = Some(3); let r = format!("{:?}", { opt_i32_a_as_ref_2405(&p0) }); r });
    t.one("c0::opt_f64_a_iter_map_x_k_sum_i64_here_2415", || { let r = format!("{:?}", { opt_f64_a_iter_map_x_k_sum_i64_here_2415(1) }); r });
    t.one("c0::opt_boxed_a_as_ref_filter_x_let_x_x_p__here_2425", || { let r = format!("{:?}", { opt_boxed_a_as_ref_filter_x_let_x_x_p__here_2425(1) }); r });
    t.one("c0::opt_kind_a_as_ref_ok_or_none_is_ok_2435", || { let mut p0: Option<Kind> = Some(Kind::Two(3)); let r = format!("{:?}", { opt_kind_a_as_ref_ok_or_none_is_ok_2435(&p0) }); r });
    t.one("c0::opt_opt_match_a_some_x_k_none_1_2445", || { let mut p0: Option<Option<String>> = Some(Some("c".to_string())); let r = format!("{:?}", { opt_opt_match_a_some_x_k_none_1_2445(&p0) }); r });
    t.one("c0::opt_own_if_let_some_x_a_k_else_1_in_2455", || { let mut p0: Holder<Option<Own>> = Holder { id: 7, x: Some(Own::new(3, "c")), name: "h".to_string() }; let r = format!("{:?}", { opt_own_if_let_some_x_a_k_else_1_in_2455(&p0) }); r });
    t.one("c0::opt_pair_a_as_ref_zip_some_1_is_some_in_2465", || { let mut p0: Holder<Option<Pair>> = Holder { id: 7, x: Some(Pair(3, 1)), name: "h".to_string() }; let r = format!("{:?}", { opt_pair_a_as_ref_zip_some_1_is_some_in_2465(&p0) }); r });
    t.one("c0::opt_string_let_some_x_a_else_return_1_k_in_2476", || { let mut p0: Holder<Option<String>> = Holder { id: 7, x: Some("cc".to_string()), name: "h".to_string() }; let r = format!("{:?}", { opt_string_let_some_x_a_else_return_1_k_in_2476(&p0) }); r });
    t.one("c0::opt_char_a_clone_2489", || { let mut p0: Option<char> = Some('c'); let r = format!("{:?}", { opt_char_a_clone_2489(&p0) }); r });
    t.one("c0::opt_pair_a_clone_unwrap_or_1_in_2499", || { let mut p0: Holder<Option<Pair>> = Holder { id: 7, x: Some(Pair(3, 1)), name: "h".to_string() }; let r = format!("{:?}", { opt_pair_a_clone_unwrap_or_1_in_2499(&p0) }); r });
    t.one("c0::opt_u8_a_clone_unwrap_or_default_2509", || { let mut p0: Option<u8> = Some(3); let r = format!("{:?}", { opt_u8_a_clone_unwrap_or_default_2509(&p0) }); r });
    t.one("c0::opt_pair_a_unwrap_or_1_here_2519", || { let r = format!("{:?}", { opt_pair_a_unwrap_or_1_here_2519(1) }); r });
    t.one("c0::opt_list_a_some_0_here_2529", || { let r = format!("{:?}", { opt_list_a_some_0_here_2529(1) }); r });
    t.one("c0::opt_i32_a_as_ref_some_1_2539", || { let mut p0: Option<i32> = Some(3); let r = format!("{:?}", { opt_i32_a_as_ref_some_1_2539(&p0) }); r });
    t.one("c0::opt_odd_a_none_here_2550", || { let r = format!("{:?}", { opt_odd_a_none_here_2550(1) }); r });
    t.one("c0::none_opt_a_as_ref_map_x_k_here_2561", || { let r = format!("{:?}", { none_opt_a_as_ref_map_x_k_here_2561(1) }); r });
    t.one("c0::none_kind_a_as_ref_filter_x_let_x_x_p__here_2572", || { let r = format!("{:?}", { none_kind_a_as_ref_filter_x_let_x_x_p__here_2572(1) }); r });
    t.one("c0::none_i32_matches_a_some_x_if_p_2583", || { let mut p0: Option<i32> = None; let r = format!("{:?}", { none_i32_matches_a_some_x_if_p_2583(&p0) }); r });
    t.one("c0::none_u64_a_clone_unwrap_or_default_2595", || { let mut p0: Option<u64> = None; let r = format!("{:?}", { none_u64_a_clone_unwrap_or_default_2595(&p0) }); r });
    t.one("c0::none_list_a_cmp_some_2_2605", || { let mut p0: Option<Vec<i32>> = None; let r = format!("{:?}", { none_list_a_cmp_some_2_2605(&p0) }); r });
    t.one("c0::opt_pair_a_replace_1_2615", || { let mut p0: Option<Pair> = Some(Pair(3, 1)); let r = format!("{:?}", { opt_pair_a_replace_1_2615(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::opt_i32_a_insert_2_in_2625", || { let mut p0: Holder<Option<i32>> = Holder { id: 7, x: Some(3), name: "h".to_string() }; let r = format!("{:?}", { opt_i32_a_insert_2_in_2625(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::opt_kind_a_get_or_insert_1_in_2635", || { let mut p0: Holder<Option<Kind>> = Holder { id: 7, x: Some(Kind::Two(3)), name: "h".to_string() }; let r = format!("{:?}", { opt_kind_a_get_or_insert_1_in_2635(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::opt_boxed_a_none_2645", || { let mut p0: Option<Box<Own>> = Some(Box::new(Own::new(3, "c"))); let r = format!("{:?}", { opt_boxed_a_none_2645(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::opt_text_a_some_1_here_2655", || { let r = format!("{:?}", { opt_text_a_some_1_here_2655(1) }); r });
    t.one("c0::opt_tup_if_let_some_x_a_as_mut_x_2_here_2665", || { let r = format!("{:?}", { opt_tup_if_let_some_x_a_as_mut_x_2_here_2665(1) }); r });
    t.one("c0::opt_own_if_let_some_x_mut_a_x_2_2675", || { let mut p0: Option<Own> = Some(Own::new(3, "c")); let r = format!("{:?}", { opt_own_if_let_some_x_mut_a_x_2_2675(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::opt_pair_a_iter_mut_for_each_x_x_1_here_2685", || { let r = format!("{:?}", { opt_pair_a_iter_mut_for_each_x_x_1_here_2685(1) }); r });
    t.one("c0::opt_string_match_a_some_x_x_1_none_a_so_2695", || { let mut p0: Option<String> = Some("cc".to_string()); let r = format!("{:?}", { opt_string_match_a_some_x_x_1_none_a_so_2695(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::opt_f64_a_take_if_x_let_x_x_p_is_som_2705", || { let mut p0: Option<f64> = Some(3.5); let r = format!("{:?}", { opt_f64_a_take_if_x_let_x_x_p_is_som_2705(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::opt_boxed_std_mem_replace_mut_a_none_in_2715", || { let mut p0: Holder<Option<Box<Own>>> = Holder { id: 7, x: Some(Box::new(Own::new(3, "c"))), name: "h".to_string() }; let r = format!("{:?}", { opt_boxed_std_mem_replace_mut_a_none_in_2715(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::opt_text_if_a_is_none_a_some_1_in_2725", || { let mut p0: Holder<Option<&'static str>> = Holder { id: 7, x: Some("cc"), name: "h".to_string() }; let r = format!("{:?}", { opt_text_if_a_is_none_a_some_1_in_2725(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::none_boxed_a_none_here_2737", || { let r = format!("{:?}", { none_boxed_a_none_here_2737(1) }); r });
    t.one("c0::none_f64_a_iter_mut_for_each_x_x_1_2748", || { let mut p0: Option<f64> = None; let r = format!("{:?}", { none_f64_a_iter_mut_for_each_x_x_1_2748(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::none_i32_if_a_is_none_a_some_1_here_2759", || { let r = format!("{:?}", { none_i32_if_a_is_none_a_some_1_here_2759(1) }); r });
    t.one("c0::opt_tup_a_map_x_x_1_2769", || { let r = format!("{:?}", { opt_tup_a_map_x_x_1_2769(Some((3, "c".to_string()))) }); r });
    t.one("c0::opt_text_a_and_then_x_if_let_x_x_p_so_2779", || { let r = format!("{:?}", { opt_text_a_and_then_x_if_let_x_x_p_so_2779(Some("cc")) }); r });
    t.one("c0::opt_boxed_a_or_some_1_here_2789", || { let r = format!("{:?}", { opt_boxed_a_or_some_1_here_2789(1) }); r });
    t.one("c0::opt_f64_a_and_some_5_here_2799", || { let r = format!("{:?}", { opt_f64_a_and_some_5_here_2799(1) }); r });
    t.one("c0::opt_string_a_ok_or_none_to_string_here_2809", || { let r = format!("{:?}", { opt_string_a_ok_or_none_to_string_here_2809(1) }); r });
    t.one("c0::opt_opt_a_zip_some_1_2819", || { let r = format!("{:?}", { opt_opt_a_zip_some_1_2819(Some(Some("c".to_string()))) }); r });
    t.one("c0::opt_kind_a_is_some_and_x_let_x_x_p_2829", || { let r = format!("{:?}", { opt_kind_a_is_some_and_x_let_x_x_p_2829(Some(Kind::Two(3))) }); r });
    t.one("c0::opt_i32_a_map_or_1_x_let_x_x_k_2839", || { let r = format!("{:?}", { opt_i32_a_map_or_1_x_let_x_x_k_2839(Some(3)) }); r });
    t.one("c0::opt_pair_match_a_some_x_if_let_x_x_p__2849", || { let r = format!("{:?}", { opt_pair_match_a_some_x_if_let_x_x_p__2849(Some(Pair(3, 1))) }); r });
    t.one("c0::opt_own_some_a_flatten_2859", || { let r = format!("{:?}", { opt_own_some_a_flatten_2859(Some(Own::new(3, "c"))) }); r });
    t.one("c0::opt_odd_a_unwrap_or_default_2869", || { let r = format!("{:?}", { opt_odd_a_unwrap_or_default_2869(Some(Odd(3))) }); r });
    t.one("c0::opt_boxed_a_2879", || { let r = format!("{:?}", { opt_boxed_a_2879(Some(Box::new(Own::new(3, "c")))) }); r });
    t.one("c0::none_kind_a_and_then_x_if_let_x_x_p_so_here_2890", || { let r = format!("{:?}", { none_kind_a_and_then_x_if_let_x_x_p_so_here_2890(1) }); r });
    t.one("c0::none_i32_a_ok_or_none_to_string_2901", || { let r = format!("{:?}", { none_i32_a_ok_or_none_to_string_2901(None) }); r });
    t.one("c0::none_pair_a_map_or_1_x_let_x_x_k_2912", || { let r = format!("{:?}", { none_pair_a_map_or_1_x_let_x_x_k_2912(None) }); r });
    t.one("c0::none_string_a_inspect_x_let___k_here_2923", || { let r = format!("{:?}", { none_string_a_inspect_x_let___k_here_2923(1) }); r });
    t.one("c0::opt_f64_a_unwrap_here_2933", || { let r = format!("{:?}", { opt_f64_a_unwrap_here_2933(1) }); r });
    t.one("c0::opt_string_a_expect_one_2943", || { let r = format!("{:?}", { opt_string_a_expect_one_2943(Some("cc".to_string())) }); r });
    t.one("c0::ok_pair_a_is_ok_in_2953", || { let mut p0: Holder<Result<Pair, String>> = Holder { id: 7, x: Ok(Pair(3, 1)), name: "h".to_string() }; let r = format!("{:?}", { ok_pair_a_is_ok_in_2953(&p0) }); r });
    t.one("c0::ok_string_a_as_ref_ok_map_x_k_here_2963", || { let r = format!("{:?}", { ok_string_a_as_ref_ok_map_x_k_here_2963(1) }); r });
    t.one("c0::ok_pair_a_iter_count_in_2973", || { let mut p0: Holder<Result<Pair, String>> = Holder { id: 7, x: Ok(Pair(3, 1)), name: "h".to_string() }; let r = format!("{:?}", { ok_pair_a_iter_count_in_2973(&p0) }); r });
    t.one("c0::ok_string_if_let_err_e_a_e_len_else_0_here_2983", || { let r = format!("{:?}", { ok_string_if_let_err_e_a_e_len_else_0_here_2983(1) }); r });
    t.one("c0::ok_string_a_ok_0_2994", || { let mut p0: Result<String, String> = Ok("cc".to_string()); let r = format!("{:?}", { ok_string_a_ok_0_2994(&p0) }); r });
    t.one("c0::ok_boxed_a_map_x_x_1_3004", || { let r = format!("{:?}", { ok_boxed_a_map_x_x_1_3004(Ok(Box::new(Own::new(3, "c")))) }); r });
    t.one("c0::ok_pair_a_or_else_e_if_e_len_9_err_e_3014", || { let r = format!("{:?}", { ok_pair_a_or_else_e_if_e_len_9_err_e_3014(Ok(Pair(3, 1))) }); r });
    t.one("c0::ok_text_a_map_or_else_e_e_len_as_i64_3024", || { let r = format!("{:?}", { ok_text_a_map_or_else_e_e_len_as_i64_3024(Ok("cc")) }); r });
    t.one("c0::ok_boxed_ok_a_here_3034", || { let r = format!("{:?}", { ok_boxed_ok_a_here_3034(1) }); r });
    t.one("c0::ok_tup_a_or_ok_1_3044", || { let r = format!("{:?}", { ok_tup_a_or_ok_1_3044(Ok((3, "c".to_string()))) }); r });
    t.one("c0::ok_string_a_here_3054", || { let r = format!("{:?}", { ok_string_a_here_3054(1) }); r });
    t.one("c0::err_tup_a_as_ref_map_x_k_unwrap_or_1_3064", || { let mut p0: Result<(i32, String), String> = Err("bad".to_string()); let r = format!("{:?}", { err_tup_a_as_ref_map_x_k_unwrap_or_1_3064(&p0) }); r });
    t.one("c0::err_own_a_as_ref_err_map_e_e_len_3074", || { let mut p0: Result<Own, String> = Err("bad".to_string()); let r = format!("{:?}", { err_own_a_as_ref_err_map_e_e_len_3074(&p0) }); r });
    t.one("c0::err_tup_match_a_ok_x_k_err_e_e_len_a_3084", || { let mut p0: Result<(i32, String), String> = Err("bad".to_string()); let r = format!("{:?}", { err_tup_match_a_ok_x_k_err_e_e_len_a_3084(&p0) }); r });
    t.one("c0::err_own_format_a_3094", || { let mut p0: Result<Own, String> = Err("bad".to_string()); let r = format!("{:?}", { err_own_format_a_3094(&p0) }); r });
    t.one("c0::err_kind_a_ok_3105", || { let r = format!("{:?}", { err_kind_a_ok_3105(Err("bad".to_string())) }); r });
    t.one("c0::err_string_a_and_then_x_if_let_x_x_p_ok_3115", || { let r = format!("{:?}", { err_string_a_and_then_x_if_let_x_x_p_ok_3115(Err("bad".to_string())) }); r });
    t.one("c0::err_opt_a_unwrap_or_else___1_3125", || { let r = format!("{:?}", { err_opt_a_unwrap_or_else___1_3125(Err("bad".to_string())) }); r });
    t.one("c0::err_f64_ok_a_here_3135", || { let r = format!("{:?}", { err_f64_ok_a_here_3135(1) }); r });
    t.one("c0::err_own_let_x_a_map_err_e_e_ok_x_3145", || { let r = format!("{:?}", { err_own_let_x_a_map_err_e_e_ok_x_3145(Err("bad".to_string())) }); r });
    t.one("c0::err_boxed_a_unwrap_or_default_here_3155", || { let r = format!("{:?}", { err_boxed_a_unwrap_or_default_here_3155(1) }); r });
    t.one("c0::ok_kind_a_unwrap_here_3165", || { let r = format!("{:?}", { ok_kind_a_unwrap_here_3165(1) }); r });
    t.one("c0::err_i32_a_unwrap_err_3175", || { let r = format!("{:?}", { err_i32_a_unwrap_err_3175(Err("bad".to_string())) }); r });
    t.one("c0::ok_f64_if_let_ok_x_a_x_1_in_3185", || { let mut p0: Holder<Result<f64, String>> = Holder { id: 7, x: Ok(3.5), name: "h".to_string() }; let r = format!("{:?}", { ok_f64_if_let_ok_x_a_x_1_in_3185(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::ok_boxed_a_err_x_into_in_3195", || { let mut p0: Holder<Result<Box<Own>, String>> = Holder { id: 7, x: Ok(Box::new(Own::new(3, "c"))), name: "h".to_string() }; let r = format!("{:?}", { ok_boxed_a_err_x_into_in_3195(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::ok_text_a_as_mut_map_x_x_2_is_ok_in_3205", || { let mut p0: Holder<Result<&'static str, String>> = Holder { id: 7, x: Ok("cc"), name: "h".to_string() }; let r = format!("{:?}", { ok_text_a_as_mut_map_x_x_2_is_ok_in_3205(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::ok_opt_if_let_err_e_a_e_push_3216", || { let mut p0: Result<Option<String>, String> = Ok(Some("c".to_string())); let r = format!("{:?}", { ok_opt_if_let_err_e_a_e_push_3216(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::hmap_own_a_is_empty_3226", || { let mut p0: HashMap<String, Own> = HashMap::from([("a".to_string(), Own::new(3, "c")), ("b".to_string(), Own::new(1, "a")), ("c".to_string(), Own::new(2, "b")), ("d".to_string(), Own::new(1, "a"))]); let r = format!("{:?}", { hmap_own_a_is_empty_3226(&p0) }); r });
    t.one("c0::hmap_tup_a_get_b_3236", || { let mut p0: HashMap<String, (i32, String)> = HashMap::from([("a".to_string(), (3, "c".to_string())), ("b".to_string(), (1, "a".to_string())), ("c".to_string(), (2, "b".to_string())), ("d".to_string(), (1, "a".to_string()))]); let r = format!("{:?}", { hmap_tup_a_get_b_3236(&p0) }); r });
    t.one("c0::hmap_string_a_contains_key_b_here_3246", || { let r = format!("{:?}", { hmap_string_a_contains_key_b_here_3246(1) }); r });
    t.one("c0::hmap_pair_a_b_in_3256", || { let mut p0: Holder<HashMap<String, Pair>> = Holder { id: 7, x: HashMap::from([("a".to_string(), Pair(3, 1)), ("b".to_string(), Pair(1, 2)), ("c".to_string(), Pair(2, 2)), ("d".to_string(), Pair(1, 2))]), name: "h".to_string() }; let r = format!("{:?}", { hmap_pair_a_b_in_3256(&p0) }); r });
    t.one("c0::hmap_string_a_values_map_x_k_sum_i64_3266", || { let mut p0: HashMap<String, String> = HashMap::from([("a".to_string(), "cc".to_string()), ("b".to_string(), "a".to_string()), ("c".to_string(), "bé".to_string()), ("d".to_string(), "a".to_string())]); let r = format!("{:?}", { hmap_string_a_values_map_x_k_sum_i64_3266(&p0) }); r });
    t.one("c0::hmap_f64_a_keys_count_here_3276", || { let r = format!("{:?}", { hmap_f64_a_keys_count_here_3276(1) }); r });
    t.one("c0::hmap_boxed_a_iter_filter___x_let_x_x_p__here_3286", || { let r = format!("{:?}", { hmap_boxed_a_iter_filter___x_let_x_x_p__here_3286(1) }); r });
    t.one("c0::hmap_kind_a_values_any_x_p_3296", || { let mut p0: HashMap<String, Kind> = HashMap::from([("a".to_string(), Kind::Two(3)), ("b".to_string(), Kind::One), ("c".to_string(), Kind::Named { a: 2, b: "b".to_string() }), ("d".to_string(), Kind::One)]); let r = format!("{:?}", { hmap_kind_a_values_any_x_p_3296(&p0) }); r });
    t.one("c0::hmap_opt_a_iter_max_by_key___x_let_x__3306", || { let mut p0: HashMap<String, Option<String>> = HashMap::from([("a".to_string(), Some("c".to_string())), ("b".to_string(), None), ("c".to_string(), Some("b".to_string())), ("d".to_string(), None)]); let r = format!("{:?}", { hmap_opt_a_iter_max_by_key___x_let_x__3306(&p0) }); r });
    t.one("c0::hmap_own_let_mut_l_vec___a_keys_clone_in_3316", || { let mut p0: Holder<HashMap<String, Own>> = Holder { id: 7, x: HashMap::from([("a".to_string(), Own::new(3, "c")), ("b".to_string(), Own::new(1, "a")), ("c".to_string(), Own::new(2, "b")), ("d".to_string(), Own::new(1, "a"))]), name: "h".to_string() }; let r = format!("{:?}", { hmap_own_let_mut_l_vec___a_keys_clone_in_3316(&p0) }); r });
    t.one("c0::hmap_pair_let_mut_l_vec___a_iter_colle_in_3326", || { let mut p0: Holder<HashMap<String, Pair>> = Holder { id: 7, x: HashMap::from([("a".to_string(), Pair(3, 1)), ("b".to_string(), Pair(1, 2)), ("c".to_string(), Pair(2, 2)), ("d".to_string(), Pair(1, 2))]), name: "h".to_string() }; let r = format!("{:?}", { hmap_pair_let_mut_l_vec___a_iter_colle_in_3326(&p0) }); r });
    t.one("c0::hmap_string_let_mut_n_0_for_x_in_a_value_3336", || { let mut p0: HashMap<String, String> = HashMap::from([("a".to_string(), "cc".to_string()), ("b".to_string(), "a".to_string()), ("c".to_string(), "bé".to_string()), ("d".to_string(), "a".to_string())]); let r = format!("{:?}", { hmap_string_let_mut_n_0_for_x_in_a_value_3336(&p0) }); r });
    t.one("c0::hmap_f64_if_let_some_x_a_get_b_k_else_here_3346", || { let r = format!("{:?}", { hmap_f64_if_let_some_x_a_get_b_k_else_here_3346(1) }); r });
    t.one("c0::hmap_f64_a_get_b_cloned_here_3356", || { let r = format!("{:?}", { hmap_f64_a_get_b_cloned_here_3356(1) }); r });
    t.one("c0::hmap_own_a_values_cloned_collect_vec__3366", || { let mut p0: HashMap<String, Own> = HashMap::from([("a".to_string(), Own::new(3, "c")), ("b".to_string(), Own::new(1, "a")), ("c".to_string(), Own::new(2, "b")), ("d".to_string(), Own::new(1, "a"))]); let r = format!("{:?}", { hmap_own_a_values_cloned_collect_vec__3366(&p0) }); r });
    t.one("c0::hmap_i32_a_a_clone_3376", || { let mut p0: HashMap<String, i32> = HashMap::from([("a".to_string(), 3), ("b".to_string(), 1), ("c".to_string(), 2), ("d".to_string(), 1)]); let r = format!("{:?}", { hmap_i32_a_a_clone_3376(&p0) }); r });
    t.one("c0::hmap_list_a_values_filter_x_x_1_count_in_3386", || { let mut p0: Holder<HashMap<String, Vec<i32>>> = Holder { id: 7, x: HashMap::from([("a".to_string(), vec![3, 1]), ("b".to_string(), vec![1]), ("c".to_string(), vec![2, 2, 2]), ("d".to_string(), vec![1])]), name: "h".to_string() }; let r = format!("{:?}", { hmap_list_a_values_filter_x_x_1_count_in_3386(&p0) }); r });
    t.one("c0::hmap_opt_a_insert_new_to_string_2_in_3396", || { let mut p0: Holder<HashMap<String, Option<String>>> = Holder { id: 7, x: HashMap::from([("a".to_string(), Some("c".to_string())), ("b".to_string(), None), ("c".to_string(), Some("b".to_string())), ("d".to_string(), None)]), name: "h".to_string() }; let r = format!("{:?}", { hmap_opt_a_insert_new_to_string_2_in_3396(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::hmap_text_a_remove_b_3406", || { let mut p0: HashMap<String, &'static str> = HashMap::from([("a".to_string(), "cc"), ("b".to_string(), "a"), ("c".to_string(), "bé"), ("d".to_string(), "a")]); let r = format!("{:?}", { hmap_text_a_remove_b_3406(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::hmap_tup_a_remove_z_is_none_here_3416", || { let r = format!("{:?}", { hmap_tup_a_remove_z_is_none_here_3416(1) }); r });
    t.one("c0::hmap_string_a_retain___x_let_x_x_p_here_3426", || { let r = format!("{:?}", { hmap_string_a_retain___x_let_x_x_p_here_3426(1) }); r });
    t.one("c0::hmap_pair_a_entry_new_to_string_or_ins_3436", || { let mut p0: HashMap<String, Pair> = HashMap::from([("a".to_string(), Pair(3, 1)), ("b".to_string(), Pair(1, 2)), ("c".to_string(), Pair(2, 2)), ("d".to_string(), Pair(1, 2))]); let r = format!("{:?}", { hmap_pair_a_entry_new_to_string_or_ins_3436(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::hmap_i32_a_entry_new_to_string_or_ins_3446", || { let mut p0: HashMap<String, i32> = HashMap::from([("a".to_string(), 3), ("b".to_string(), 1), ("c".to_string(), 2), ("d".to_string(), 1)]); let r = format!("{:?}", { hmap_i32_a_entry_new_to_string_or_ins_3446(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::hmap_kind_a_entry_b_to_string_or_inser_in_3456", || { let mut p0: Holder<HashMap<String, Kind>> = Holder { id: 7, x: HashMap::from([("a".to_string(), Kind::Two(3)), ("b".to_string(), Kind::One), ("c".to_string(), Kind::Named { a: 2, b: "b".to_string() }), ("d".to_string(), Kind::One)]), name: "h".to_string() }; let r = format!("{:?}", { hmap_kind_a_entry_b_to_string_or_inser_in_3456(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::hmap_opt_a_entry_b_to_string_and_modi_in_3466", || { let mut p0: Holder<HashMap<String, Option<String>>> = Holder { id: 7, x: HashMap::from([("a".to_string(), Some("c".to_string())), ("b".to_string(), None), ("c".to_string(), Some("b".to_string())), ("d".to_string(), None)]), name: "h".to_string() }; let r = format!("{:?}", { hmap_opt_a_entry_b_to_string_and_modi_in_3466(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::hmap_text_for_x_in_a_values_mut_x_1_3476", || { let mut p0: HashMap<String, &'static str> = HashMap::from([("a".to_string(), "cc"), ("b".to_string(), "a"), ("c".to_string(), "bé"), ("d".to_string(), "a")]); let r = format!("{:?}", { hmap_text_for_x_in_a_values_mut_x_1_3476(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::hmap_tup_for___x_in_a_iter_mut_x_1_here_3486", || { let r = format!("{:?}", { hmap_tup_for___x_in_a_iter_mut_x_1_here_3486(1) }); r });
    t.one("c0::hmap_string_a_remove_entry_b_is_some_here_3496", || { let r = format!("{:?}", { hmap_string_a_remove_entry_b_is_some_here_3496(1) }); r });
    t.one("c0::hmap_pair_std_mem_take_mut_a_len_3506", || { let mut p0: HashMap<String, Pair> = HashMap::from([("a".to_string(), Pair(3, 1)), ("b".to_string(), Pair(1, 2)), ("c".to_string(), Pair(2, 2)), ("d".to_string(), Pair(1, 2))]); let r = format!("{:?}", { hmap_pair_std_mem_take_mut_a_len_3506(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::hmap_i32_if_a_contains_key_z_a_insert_3516", || { let mut p0: HashMap<String, i32> = HashMap::from([("a".to_string(), 3), ("b".to_string(), 1), ("c".to_string(), 2), ("d".to_string(), 1)]); let r = format!("{:?}", { hmap_i32_if_a_contains_key_z_a_insert_3516(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::hmap_dur_a_entry_new_to_string_or_def_in_3526", || { let mut p0: Holder<HashMap<String, Duration>> = Holder { id: 7, x: HashMap::from([("a".to_string(), Duration::from_millis(3)), ("b".to_string(), Duration::from_millis(1)), ("c".to_string(), Duration::from_millis(2)), ("d".to_string(), Duration::from_millis(1))]), name: "h".to_string() }; let r = format!("{:?}", { hmap_dur_a_entry_new_to_string_or_def_in_3526(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::hmap_f64_a_entry_b_to_string_or_inser_in_3536", || { let mut p0: Holder<HashMap<String, f64>> = Holder { id: 7, x: HashMap::from([("a".to_string(), 3.5), ("b".to_string(), 1.0), ("c".to_string(), 2.25), ("d".to_string(), 1.0)]), name: "h".to_string() }; let r = format!("{:?}", { hmap_f64_a_entry_b_to_string_or_inser_in_3536(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::hmap_kind_a_into_iter_map___x_let_x_x__3546", || { let r = format!("{:?}", { hmap_kind_a_into_iter_map___x_let_x_x__3546(HashMap::from([("a".to_string(), Kind::Two(3)), ("b".to_string(), Kind::One), ("c".to_string(), Kind::Named { a: 2, b: "b".to_string() }), ("d".to_string(), Kind::One)])) }); r });
    t.one("c0::hmap_string_a_into_iter_filter___x_p_col_3556", || { let r = format!("{:?}", { hmap_string_a_into_iter_filter___x_p_col_3556(HashMap::from([("a".to_string(), "cc".to_string()), ("b".to_string(), "a".to_string()), ("c".to_string(), "bé".to_string()), ("d".to_string(), "a".to_string())])) }); r });
    t.one("c0::bmap_tup_a_len_here_3566", || { let r = format!("{:?}", { bmap_tup_a_len_here_3566(1) }); r });
    t.one("c0::bmap_own_a_get_1_3576", || { let mut p0: BTreeMap<i32, Own> = BTreeMap::from([(4, Own::new(3, "c")), (1, Own::new(1, "a")), (3, Own::new(2, "b")), (2, Own::new(1, "a"))]); let r = format!("{:?}", { bmap_own_a_get_1_3576(&p0) }); r });
    t.one("c0::bmap_pair_a_get_9_is_none_in_3586", || { let mut p0: Holder<BTreeMap<i32, Pair>> = Holder { id: 7, x: BTreeMap::from([(4, Pair(3, 1)), (1, Pair(1, 2)), (3, Pair(2, 2)), (2, Pair(1, 2))]), name: "h".to_string() }; let r = format!("{:?}", { bmap_pair_a_get_9_is_none_in_3586(&p0) }); r });
    t.one("c0::bmap_string_a_1_in_3596", || { let mut p0: Holder<BTreeMap<i32, String>> = Holder { id: 7, x: BTreeMap::from([(4, "cc".to_string()), (1, "a".to_string()), (3, "bé".to_string()), (2, "a".to_string())]), name: "h".to_string() }; let r = format!("{:?}", { bmap_string_a_1_in_3596(&p0) }); r });
    t.one("c0::bmap_pair_a_values_map_x_k_sum_i64_3606", || { let mut p0: BTreeMap<i32, Pair> = BTreeMap::from([(4, Pair(3, 1)), (1, Pair(1, 2)), (3, Pair(2, 2)), (2, Pair(1, 2))]); let r = format!("{:?}", { bmap_pair_a_values_map_x_k_sum_i64_3606(&p0) }); r });
    t.one("c0::bmap_i32_a_keys_count_in_3616", || { let mut p0: Holder<BTreeMap<i32, i32>> = Holder { id: 7, x: BTreeMap::from([(4, 3), (1, 1), (3, 2), (2, 1)]), name: "h".to_string() }; let r = format!("{:?}", { bmap_i32_a_keys_count_in_3616(&p0) }); r });
    t.one("c0::bmap_kind_a_iter_map___x_k_max_in_3626", || { let mut p0: Holder<BTreeMap<i32, Kind>> = Holder { id: 7, x: BTreeMap::from([(4, Kind::Two(3)), (1, Kind::One), (3, Kind::Named { a: 2, b: "b".to_string() }), (2, Kind::One)]), name: "h".to_string() }; let r = format!("{:?}", { bmap_kind_a_iter_map___x_k_max_in_3626(&p0) }); r });
    t.one("c0::bmap_boxed_a_values_any_x_p_3636", || { let mut p0: BTreeMap<i32, Box<Own>> = BTreeMap::from([(4, Box::new(Own::new(3, "c"))), (1, Box::new(Own::new(1, "a"))), (3, Box::new(Own::new(2, "b"))), (2, Box::new(Own::new(1, "a")))]); let r = format!("{:?}", { bmap_boxed_a_values_any_x_p_3636(&p0) }); r });
    t.one("c0::bmap_text_a_get_key_value_1_is_some_here_3646", || { let r = format!("{:?}", { bmap_text_a_get_key_value_1_is_some_here_3646(1) }); r });
    t.one("c0::bmap_tup_let_mut_l_vec___a_keys_clone_here_3656", || { let r = format!("{:?}", { bmap_tup_let_mut_l_vec___a_keys_clone_here_3656(1) }); r });
    t.one("c0::bmap_own_let_mut_l_vec___a_iter_colle_3666", || { let mut p0: BTreeMap<i32, Own> = BTreeMap::from([(4, Own::new(3, "c")), (1, Own::new(1, "a")), (3, Own::new(2, "b")), (2, Own::new(1, "a"))]); let r = format!("{:?}", { bmap_own_let_mut_l_vec___a_iter_colle_3666(&p0) }); r });
    t.one("c0::bmap_pair_let_mut_n_0_for_x_in_a_value_3676", || { let mut p0: BTreeMap<i32, Pair> = BTreeMap::from([(4, Pair(3, 1)), (1, Pair(1, 2)), (3, Pair(2, 2)), (2, Pair(1, 2))]); let r = format!("{:?}", { bmap_pair_let_mut_n_0_for_x_in_a_value_3676(&p0) }); r });
    t.one("c0::bmap_i32_if_let_some_x_a_get_1_k_else_in_3686", || { let mut p0: Holder<BTreeMap<i32, i32>> = Holder { id: 7, x: BTreeMap::from([(4, 3), (1, 1), (3, 2), (2, 1)]), name: "h".to_string() }; let r = format!("{:?}", { bmap_i32_if_let_some_x_a_get_1_k_else_in_3686(&p0) }); r });
    t.one("c0::bmap_odd_a_clone_in_3696", || { let mut p0: Holder<BTreeMap<i32, Odd>> = Holder { id: 7, x: BTreeMap::from([(4, Odd(3)), (1, Odd(-1)), (3, Odd(2)), (2, Odd(1))]), name: "h".to_string() }; let r = format!("{:?}", { bmap_odd_a_clone_in_3696(&p0) }); r });
    t.one("c0::bmap_rc_a_values_cloned_collect_vec__3706", || { let mut p0: BTreeMap<i32, Rc<Own>> = BTreeMap::from([(4, Rc::new(Own::new(3, "c"))), (1, Rc::new(Own::new(1, "a"))), (3, Rc::new(Own::new(2, "b"))), (2, Rc::new(Own::new(1, "a")))]); let r = format!("{:?}", { bmap_rc_a_values_cloned_collect_vec__3706(&p0) }); r });
    t.one("c0::bmap_dur_a_get_1_some_1_here_3716", || { let r = format!("{:?}", { bmap_dur_a_get_1_some_1_here_3716(1) }); r });
    t.one("c0::bmap_i32_a_values_filter_x_x_1_count_here_3726", || { let r = format!("{:?}", { bmap_i32_a_values_filter_x_x_1_count_here_3726(1) }); r });
    t.one("c0::bmap_kind_a_insert_7_2_3736", || { let mut p0: BTreeMap<i32, Kind> = BTreeMap::from([(4, Kind::Two(3)), (1, Kind::One), (3, Kind::Named { a: 2, b: "b".to_string() }), (2, Kind::One)]); let r = format!("{:?}", { bmap_kind_a_insert_7_2_3736(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::bmap_opt_a_remove_1_here_3747", || { let r = format!("{:?}", { bmap_opt_a_remove_1_here_3747(1) }); r });
    t.one("c0::bmap_text_a_remove_9_is_none_3757", || { let mut p0: BTreeMap<i32, &'static str> = BTreeMap::from([(4, "cc"), (1, "a"), (3, "bé"), (2, "a")]); let r = format!("{:?}", { bmap_text_a_remove_9_is_none_3757(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::bmap_tup_a_retain___x_let_x_x_p_3767", || { let mut p0: BTreeMap<i32, (i32, String)> = BTreeMap::from([(4, (3, "c".to_string())), (1, (1, "a".to_string())), (3, (2, "b".to_string())), (2, (1, "a".to_string()))]); let r = format!("{:?}", { bmap_tup_a_retain___x_let_x_x_p_3767(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::bmap_string_a_entry_7_or_insert_1_in_3777", || { let mut p0: Holder<BTreeMap<i32, String>> = Holder { id: 7, x: BTreeMap::from([(4, "cc".to_string()), (1, "a".to_string()), (3, "bé".to_string()), (2, "a".to_string())]), name: "h".to_string() }; let r = format!("{:?}", { bmap_string_a_entry_7_or_insert_1_in_3777(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::bmap_pair_a_entry_7_or_insert_with_1_3788", || { let mut p0: BTreeMap<i32, Pair> = BTreeMap::from([(4, Pair(3, 1)), (1, Pair(1, 2)), (3, Pair(2, 2)), (2, Pair(1, 2))]); let r = format!("{:?}", { bmap_pair_a_entry_7_or_insert_with_1_3788(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::bmap_i32_a_entry_1_or_insert_1_0_in_3798", || { let mut p0: Holder<BTreeMap<i32, i32>> = Holder { id: 7, x: BTreeMap::from([(4, 3), (1, 1), (3, 2), (2, 1)]), name: "h".to_string() }; let r = format!("{:?}", { bmap_i32_a_entry_1_or_insert_1_0_in_3798(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::bmap_kind_a_entry_1_and_modify_x_x_0_o_in_3808", || { let mut p0: Holder<BTreeMap<i32, Kind>> = Holder { id: 7, x: BTreeMap::from([(4, Kind::Two(3)), (1, Kind::One), (3, Kind::Named { a: 2, b: "b".to_string() }), (2, Kind::One)]), name: "h".to_string() }; let r = format!("{:?}", { bmap_kind_a_entry_1_and_modify_x_x_0_o_in_3808(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::bmap_boxed_for_x_in_a_values_mut_x_1_3818", || { let mut p0: BTreeMap<i32, Box<Own>> = BTreeMap::from([(4, Box::new(Own::new(3, "c"))), (1, Box::new(Own::new(1, "a"))), (3, Box::new(Own::new(2, "b"))), (2, Box::new(Own::new(1, "a")))]); let r = format!("{:?}", { bmap_boxed_for_x_in_a_values_mut_x_1_3818(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::bmap_text_for___x_in_a_iter_mut_x_1_here_3828", || { let r = format!("{:?}", { bmap_text_for___x_in_a_iter_mut_x_1_here_3828(1) }); r });
    t.one("c0::bmap_tup_a_remove_entry_1_is_some_here_3838", || { let r = format!("{:?}", { bmap_tup_a_remove_entry_1_is_some_here_3838(1) }); r });
    t.one("c0::bmap_own_std_mem_take_mut_a_len_3848", || { let mut p0: BTreeMap<i32, Own> = BTreeMap::from([(4, Own::new(3, "c")), (1, Own::new(1, "a")), (3, Own::new(2, "b")), (2, Own::new(1, "a"))]); let r = format!("{:?}", { bmap_own_std_mem_take_mut_a_len_3848(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::bmap_pair_if_a_contains_key_9_a_insert_3858", || { let mut p0: BTreeMap<i32, Pair> = BTreeMap::from([(4, Pair(3, 1)), (1, Pair(1, 2)), (3, Pair(2, 2)), (2, Pair(1, 2))]); let r = format!("{:?}", { bmap_pair_if_a_contains_key_9_a_insert_3858(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::bmap_usize_a_entry_7_or_default_in_3868", || { let mut p0: Holder<BTreeMap<i32, usize>> = Holder { id: 7, x: BTreeMap::from([(4, 3), (1, 1), (3, 2), (2, 1)]), name: "h".to_string() }; let r = format!("{:?}", { bmap_usize_a_entry_7_or_default_in_3868(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::bmap_usize_a_entry_1_or_insert_1_2_in_3878", || { let mut p0: Holder<BTreeMap<i32, usize>> = Holder { id: 7, x: BTreeMap::from([(4, 3), (1, 1), (3, 2), (2, 1)]), name: "h".to_string() }; let r = format!("{:?}", { bmap_usize_a_entry_1_or_insert_1_2_in_3878(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::bmap_i32_a_into_iter_map___x_let_x_x__3888", || { let r = format!("{:?}", { bmap_i32_a_into_iter_map___x_let_x_x__3888(BTreeMap::from([(4, 3), (1, 1), (3, 2), (2, 1)])) }); r });
    t.one("c0::bmap_tup_a_into_iter_filter___x_p_col_3898", || { let r = format!("{:?}", { bmap_tup_a_into_iter_filter___x_p_col_3898(BTreeMap::from([(4, (3, "c".to_string())), (1, (1, "a".to_string())), (3, (2, "b".to_string())), (2, (1, "a".to_string()))])) }); r });
    t.one("c0::bmap_text_a_first_key_value_map_k_x_k__3908", || { let mut p0: BTreeMap<i32, &'static str> = BTreeMap::from([(4, "cc"), (1, "a"), (3, "bé"), (2, "a")]); let r = format!("{:?}", { bmap_text_a_first_key_value_map_k_x_k__3908(&p0) }); r });
    t.one("c0::bmap_tup_a_range_2_map___x_k_collect__3918", || { let mut p0: BTreeMap<i32, (i32, String)> = BTreeMap::from([(4, (3, "c".to_string())), (1, (1, "a".to_string())), (3, (2, "b".to_string())), (2, (1, "a".to_string()))]); let r = format!("{:?}", { bmap_tup_a_range_2_map___x_k_collect__3918(&p0) }); r });
    t.one("c0::bmap_string_a_range_3_next_back_map_k____in_3928", || { let mut p0: Holder<BTreeMap<i32, String>> = Holder { id: 7, x: BTreeMap::from([(4, "cc".to_string()), (1, "a".to_string()), (3, "bé".to_string()), (2, "a".to_string())]), name: "h".to_string() }; let r = format!("{:?}", { bmap_string_a_range_3_next_back_map_k____in_3928(&p0) }); r });
    t.one("c0::bmap_f64_a_iter_map_k_x_k_as_i64_k_co_in_3938", || { let mut p0: Holder<BTreeMap<i32, f64>> = Holder { id: 7, x: BTreeMap::from([(4, 3.5), (1, 1.0), (3, 2.25), (2, 1.0)]), name: "h".to_string() }; let r = format!("{:?}", { bmap_f64_a_iter_map_k_x_k_as_i64_k_co_in_3938(&p0) }); r });
    t.one("c0::bmap_i32_a_keys_copied_collect_vec_3948", || { let mut p0: BTreeMap<i32, i32> = BTreeMap::from([(4, 3), (1, 1), (3, 2), (2, 1)]); let r = format!("{:?}", { bmap_i32_a_keys_copied_collect_vec_3948(&p0) }); r });
    t.one("c0::bmap_f64_a_pop_first_3958", || { let mut p0: BTreeMap<i32, f64> = BTreeMap::from([(4, 3.5), (1, 1.0), (3, 2.25), (2, 1.0)]); let r = format!("{:?}", { bmap_f64_a_pop_first_3958(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::bmap_boxed_a_pop_last_in_3968", || { let mut p0: Holder<BTreeMap<i32, Box<Own>>> = Holder { id: 7, x: BTreeMap::from([(4, Box::new(Own::new(3, "c"))), (1, Box::new(Own::new(1, "a"))), (3, Box::new(Own::new(2, "b"))), (2, Box::new(Own::new(1, "a")))]), name: "h".to_string() }; let r = format!("{:?}", { bmap_boxed_a_pop_last_in_3968(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::bmap_kind_a_first_entry_map_e_e_key_3978", || { let mut p0: BTreeMap<i32, Kind> = BTreeMap::from([(4, Kind::Two(3)), (1, Kind::One), (3, Kind::Named { a: 2, b: "b".to_string() }), (2, Kind::One)]); let r = format!("{:?}", { bmap_kind_a_first_entry_map_e_e_key_3978(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::bmap_opt_a_append_mut_btreemap_from_9_in_3988", || { let mut p0: Holder<BTreeMap<i32, Option<String>>> = Holder { id: 7, x: BTreeMap::from([(4, Some("c".to_string())), (1, None), (3, Some("b".to_string())), (2, None)]), name: "h".to_string() }; let r = format!("{:?}", { bmap_opt_a_append_mut_btreemap_from_9_in_3988(&mut p0) }); r + &format!(" | {:?}", p0) });
    t.one("c0::bmap_kind_a_into_values_collect_vec_3998", || { let r = format!("{:?}", { bmap_kind_a_into_values_collect_vec_3998(BTreeMap::from([(4, Kind::Two(3)), (1, Kind::One), (3, Kind::Named { a: 2, b: "b".to_string() }), (2, Kind::One)])) }); r });
    t.one("c0::bmap_i32_a_into_iter_next_4008", || { let r = format!("{:?}", { bmap_i32_a_into_iter_next_4008(BTreeMap::from([(4, 3), (1, 1), (3, 2), (2, 1)])) }); r });
}
