//! A tree whose nodes are split and moved from one list to another, and changed right after that.
struct Node<T> { keys: Vec<T>, kids: Vec<Node<T>> }
struct Tree<T> { root: Node<T>, max: usize }
impl<T: Ord + Copy + std::fmt::Debug> Node<T> {
    fn new(keys: Vec<T>, kids: Option<Vec<Node<T>>>) -> Self { Node { keys, kids: match kids { Some(k) => k, None => Vec::new() } } }
    fn split(&mut self, at: usize, mid: usize) {
        let kid = &mut self.kids[at]; let key = kid.keys[mid];
        let keys = match kid.keys.split_off(mid).split_first() { Some((_, rest)) => rest.to_vec(), None => vec![] };
        let kids = if kid.kids.is_empty() { None } else { Some(kid.kids.split_off(mid + 1)) };
        let new = Node::new(keys, kids); self.keys.insert(at, key); self.kids.insert(at + 1, new);
    }
    fn put(&mut self, max: usize, key: T) {
        let mut i = self.keys.iter().filter(|k| **k < key).count();
        if self.kids.is_empty() { self.keys.insert(i, key); return; }
        if self.kids[i].keys.len() == max { self.split(i, (max - 1) / 2); if self.keys[i] < key { i += 1; } }
        self.kids[i].put(max, key);
    }
    fn show(&self) -> String { format!("{:?}{}", self.keys, self.kids.iter().map(|k| k.show()).collect::<Vec<_>>().join("")) }
}
impl<T: Ord + Copy + std::fmt::Debug> Tree<T> {
    fn insert(&mut self, key: T) {
        if self.root.keys.len() == self.max { let mut top = Node::new(vec![], None); std::mem::swap(&mut top, &mut self.root); self.root.kids.insert(0, top); self.root.split(0, (self.max - 1) / 2); }
        self.root.put(self.max, key);
    }
}
#[cfg(test)] mod tests { use super::*;
    fn all<T: Ord + Copy + std::fmt::Debug>(l: &[T]) -> String { let mut t = Tree { root: Node::new(vec![], None), max: 3 }; for k in l { t.insert(*k); } t.root.show() }
    #[test] fn t_grown() {
        assert_eq!(all(&[10, 20, 30, 5, 6, 7, 11, 12, 15]), "[10][6][5][7][20][11, 12, 15][30]"); assert_eq!(all(&["d", "a", "c", "b"]), "[\"c\"][\"a\", \"b\"][\"d\"]");
        let mut t = Tree { root: Node::new(vec![], None), max: 3 }; for k in 0..40 { t.insert(k * 7 % 40); } let mut n: Vec<u32> = t.root.show().split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty()).map(|s| s.parse().unwrap()).collect(); n.sort(); assert_eq!(n, (0..40).collect::<Vec<u32>>());
    }
}
