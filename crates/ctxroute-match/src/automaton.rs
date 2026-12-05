//! Every pattern of a rule set found in ONE pass over a text (Aho-Corasick over UTF-16 units),
//! instead of one `includes` per rule. WARNING: the answer MUST stay exactly `text.includes(p)`
//! for every non-empty pattern `p` (the engine's predicate, unit for unit); the empty pattern is
//! the caller's (it is in every text) and never enters the automaton.
//! Measured 2026-11-27 on the real corpus (12,728 rules): the per-rule scan cost 31 ms per
//! gesture on average and up to 177 ms on a long command; `select_equals_the_rule_by_rule_scan`
//! (tests/automaton.rs) holds the equivalence against the naive scan.

const NONE: u32 = u32::MAX;

/// The compiled automaton, flat (one allocation per array, never one per node).
pub(crate) struct Automaton {
    /// Children of node `n` are `labels/targets[first[n]..first[n + 1]]`, sorted by label.
    first: Vec<u32>,
    labels: Vec<u16>,
    targets: Vec<u32>,
    fail: Vec<u32>,
    /// The pattern ending exactly at this node, or NONE.
    out: Vec<u32>,
    /// The nearest proper suffix node that ends a pattern, or NONE.
    dict: Vec<u32>,
}

impl Automaton {
    /// `patterns` are distinct and non-empty; pattern `i` is reported as `i`.
    pub(crate) fn build(patterns: &[&[u16]]) -> Self {
        let mut children: Vec<Vec<(u16, u32)>> = vec![Vec::new()];
        let mut out = vec![NONE];
        for (id, p) in patterns.iter().enumerate() {
            let mut node = 0usize;
            for &u in *p {
                node = match children[node].iter().find(|(l, _)| *l == u) {
                    Some(&(_, t)) => t as usize,
                    None => {
                        let t = children.len();
                        children[node].push((u, t as u32));
                        children.push(Vec::new());
                        out.push(NONE);
                        t
                    }
                };
            }
            out[node] = id as u32;
        }
        for c in &mut children {
            c.sort_unstable_by_key(|&(l, _)| l);
        }
        let mut first = Vec::with_capacity(children.len() + 1);
        let (mut labels, mut targets) = (Vec::new(), Vec::new());
        for c in &children {
            first.push(labels.len() as u32);
            labels.extend(c.iter().map(|&(l, _)| l));
            targets.extend(c.iter().map(|&(_, t)| t));
        }
        first.push(labels.len() as u32);
        drop(children);
        let n = out.len();
        let mut a = Self { first, labels, targets, fail: vec![0; n], out, dict: vec![NONE; n] };
        // Breadth first: a node's failure link is computed from shallower nodes only.
        let mut queue = std::collections::VecDeque::from([0u32]);
        while let Some(v) = queue.pop_front() {
            let (lo, hi) = a.span(v);
            for k in lo..hi {
                let (u, c) = (a.labels[k], a.targets[k]);
                let f = if v == 0 { 0 } else { a.step(a.fail[v as usize], u) };
                a.fail[c as usize] = f;
                a.dict[c as usize] = if a.out[f as usize] != NONE { f } else { a.dict[f as usize] };
                queue.push_back(c);
            }
        }
        a
    }

    fn span(&self, node: u32) -> (usize, usize) {
        (self.first[node as usize] as usize, self.first[node as usize + 1] as usize)
    }

    fn child(&self, node: u32, u: u16) -> Option<u32> {
        let (lo, hi) = self.span(node);
        self.labels[lo..hi].binary_search(&u).ok().map(|i| self.targets[lo + i])
    }

    fn step(&self, mut node: u32, u: u16) -> u32 {
        loop {
            if let Some(c) = self.child(node, u) {
                return c;
            }
            if node == 0 {
                return 0;
            }
            node = self.fail[node as usize];
        }
    }

    /// Marks in `found` every pattern occurring in `text`.
    pub(crate) fn scan(&self, text: &[u16], found: &mut [bool]) {
        let mut s = 0;
        for &u in text {
            s = self.step(s, u);
            let mut n = if self.out[s as usize] != NONE { s } else { self.dict[s as usize] };
            while n != NONE {
                let p = self.out[n as usize] as usize;
                // A pattern already found was found at this same node, and its whole suffix
                // chain with it: nothing further down is new.
                if found[p] {
                    break;
                }
                found[p] = true;
                n = self.dict[n as usize];
            }
        }
    }
}
