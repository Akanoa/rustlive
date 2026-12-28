//! What started over in real projects, although nothing in it is unusual: lists of lists that go to compiled code
//! again and again, and change in between.
pub fn reach(g: &[Vec<usize>], from: usize, to: usize, by: &mut [usize]) -> bool {
    let mut seen = vec![false; g.len()]; let mut todo = vec![from]; seen[from] = true;
    while let Some(u) = todo.pop() { for v in 0..g.len() { if !seen[v] && g[u][v] > 0 { by[v] = u; if v == to { return true; } seen[v] = true; todo.push(v); } } }
    false
}
pub fn most(graph: &[Vec<usize>], from: usize, to: usize) -> Result<usize, String> {
    if graph.is_empty() { return Err("nothing".into()); }
    let mut rest = graph.to_owned(); let mut by = vec![usize::MAX; graph.len()]; let mut all = 0;
    while reach(&rest, from, to, &mut by) {
        let mut n = usize::MAX; let mut at = to;
        while at != from { let p = by[at]; n = n.min(rest[p][at]); at = p; }
        at = to; while at != from { let p = by[at]; rest[p][at] -= n; rest[at][p] += n; at = p; }
        all += n;
    }
    Ok(all)
}
pub fn total(g: &[Vec<usize>]) -> usize { g.iter().map(|x| x.iter().sum::<usize>()).sum() }
pub fn a1(g: &[Vec<usize>]) -> usize { let mut r = g.to_owned(); let mut n = total(&r); r[0][1] -= 1; n += total(&r); n }
pub fn a2(g: &[Vec<usize>]) -> usize { let mut r = g.to_owned(); let n = total(&r); let m = n.min(r[0][1]); m + total(&r) + r[1][0] }
pub fn a3(g: &[Vec<usize>]) -> usize { let mut r = g.to_owned(); r[0][1] -= 1; let n = total(&r); r[1][0] += 5; n + total(&r) + r[1][0] }
pub fn a4(g: &[Vec<usize>]) -> usize { let r = g.to_vec(); let mut n = 0; while n < 40 { n += total(&r); n += r[0][1]; } n }
#[derive(Debug, PartialEq, Clone)] pub enum Tree { Leaf { label: f64, n: usize }, Split { at: f64, l: Box<Tree>, r: Box<Tree> } }
pub fn common(l: &[f64]) -> f64 { let mut l = l.to_vec(); l.sort_by(|a, b| a.partial_cmp(b).unwrap()); l[l.len() / 2] }
pub fn best(d: &[(Vec<f64>, f64)], cols: &[usize]) -> Option<(usize, f64)> { let c = *cols.first()?; let mut l: Vec<f64> = d.iter().map(|x| x.0[c]).collect(); l.sort_by(|a, b| a.partial_cmp(b).unwrap()); let m = l[l.len() / 2]; if l[0] < m { Some((c, m)) } else { None } }
pub fn grow(d: &[(Vec<f64>, f64)], cols: &[usize], deep: usize) -> Tree {
    let labels: Vec<f64> = d.iter().map(|(_, l)| *l).collect();
    let mut n = 0; for i in 0..labels.len() { let mut new = true; for j in 0..i { if (labels[i] - labels[j]).abs() < 1e-10 { new = false; break; } } if new { n += 1; } }
    if n == 1 || deep == 0 || cols.is_empty() { let label = common(&labels); return Tree::Leaf { label, n: d.len() }; }
    if let Some((c, at)) = best(d, cols) {
        let mut l = Vec::new(); let mut r = Vec::new();
        for (x, y) in d { if x[c] < at { l.push((x.clone(), *y)); } else { r.push((x.clone(), *y)); } }
        if l.is_empty() || r.is_empty() { return Tree::Leaf { label: common(&labels), n: d.len() }; }
        return Tree::Split { at, l: Box::new(grow(&l, cols, deep - 1)), r: Box::new(grow(&r, cols, deep - 1)) };
    }
    Tree::Leaf { label: common(&labels), n: d.len() }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn t_most() { let g = vec![vec![0, 16, 13, 0], vec![0, 0, 10, 12], vec![0, 4, 0, 14], vec![0, 0, 0, 0]]; assert_eq!(most(&g, 0, 3), Ok(26)); assert!(most(&[], 0, 0).is_err()); }
    #[test] fn t_grow() { let d = vec![(vec![1.0, 2.0], 0.0), (vec![2.0, 1.0], 0.0), (vec![7.0, 2.0], 1.0), (vec![8.0, 3.0], 1.0)];
        assert_eq!(grow(&d, &[0], 3), Tree::Split { at: 7.0, l: Box::new(Tree::Leaf { label: 0.0, n: 2 }), r: Box::new(Tree::Leaf { label: 1.0, n: 2 }) }); }
    #[test] fn t_a() { let g = vec![vec![1, 6], vec![2, 3]]; assert_eq!((a1(&g), a2(&g), a3(&g), a4(&g)), (23, 20, 34, 54)); }
}
