//! The lift-out tray's pockets as sets of squares. The model stores a joined
//! pocket as blocks: [column, row, columns wide, rows deep], with four more
//! numbers for each further block of an L, T or other shape.
pub type Square = (i64, i64); // column, row, counted from the front left
pub type Shape = Vec<Square>;

pub fn touching(a: Square, b: Square) -> bool {
    (a.0 - b.0).abs() + (a.1 - b.1).abs() == 1
}
/// Every pocket of a grid, back row first.
pub fn pockets(cols: i64, rows: i64, merges: &[Vec<i64>]) -> Vec<Shape> {
    let owns = |m: &[i64], q: Square| m.chunks_exact(4).any(|b| q.0 >= b[0] && q.0 < b[0] + b[2] && q.1 >= b[1] && q.1 < b[1] + b[3]);
    let mut left: Vec<Square> = (0..rows).rev().flat_map(|r| (0..cols).map(move |c| (c, r))).collect();
    let mut out = Vec::new();
    while !left.is_empty() {
        let mut p = vec![left.remove(0)];
        let mut i = 0;
        while i < p.len() {
            let (c, r) = p[i];
            for n in [(c + 1, r), (c - 1, r), (c, r + 1), (c, r - 1)] {
                if let Some(k) = left.iter().position(|q| *q == n) {
                    if merges.iter().any(|m| owns(m, p[i]) && owns(m, n)) { p.push(left.remove(k)); }
                }
            }
            i += 1;
        }
        out.push(p);
    }
    out
}
/// A pocket's squares as few full-width blocks, front to back, in one row of numbers.
pub fn blocks(p: &[Square]) -> Vec<i64> {
    let mut sorted = p.to_vec();
    sorted.sort_by_key(|q| (q.1, q.0));
    let mut runs: Vec<[i64; 4]> = Vec::new();
    for (c, r) in sorted {
        match runs.last_mut() {
            Some(l) if l[1] == r && l[0] + l[2] == c => l[2] += 1,
            _ => runs.push([c, r, 1, 1]),
        }
    }
    let mut out: Vec<[i64; 4]> = Vec::new();
    for b in runs {
        match out.iter_mut().find(|o| o[0] == b[0] && o[2] == b[2] && o[1] + o[3] == b[1]) {
            Some(o) => o[3] += 1,
            None => out.push(b),
        }
    }
    out.concat()
}
/// The merges that describe these pockets.
pub fn merges(all: &[Shape]) -> Vec<Vec<i64>> {
    all.iter().filter(|p| p.len() > 1).map(|p| blocks(p)).collect()
}
/// Joins every pocket that owns one of these squares.
pub fn join(all: &[Shape], squares: &[Square]) -> Vec<Shape> {
    let hit = |p: &&Shape| squares.iter().any(|q| p.contains(q));
    let mut out: Vec<Shape> = all.iter().filter(|p| !hit(p)).cloned().collect();
    let joined: Shape = all.iter().filter(hit).flatten().copied().collect();
    if !joined.is_empty() { out.push(joined); }
    out
}
/// Adds a square to a dragged path, filling in any it skipped so the path stays
/// connected. Corners turn through a pocket already in the path, not a new one.
pub fn visit(all: &[Shape], path: &mut Vec<Square>, to: Square) {
    let Some(&(mut c, mut r)) = path.last() else { return path.push(to) };
    while (c, r) != to {
        let (nc, nr) = (c + (to.0 - c).signum(), r + (to.1 - r).signum());
        let has = |n: Square| path.iter().any(|q| all.iter().any(|p| p.contains(q) && p.contains(&n)));
        if nc != c && (nr == r || has((nc, r)) || !has((c, nr))) { c = nc } else { r = nr }
        path.push((c, r));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn joins_and_splits() {
        let all = pockets(4, 3, &[vec![0, 0, 1, 3]]);
        assert_eq!(all.len(), 10);
        // An L from the joined column plus two squares beside its foot.
        let l = join(&all, &[(0, 0), (1, 0), (2, 0)]);
        let m = merges(&l);
        assert_eq!(m, vec![vec![0, 0, 3, 1, 0, 1, 1, 2]]);
        let back = pockets(4, 3, &m);
        assert_eq!(back.len(), 8);
        assert_eq!(back.iter().map(Vec::len).max(), Some(5));
    }
    #[test]
    fn a_diagonal_drag_stays_in_touched_pockets() {
        let all = pockets(3, 3, &[vec![0, 0, 2, 1]]);
        let mut path = vec![(0, 0)];
        visit(&all, &mut path, (1, 1));
        assert_eq!(path, vec![(0, 0), (1, 0), (1, 1)]);
    }
}
