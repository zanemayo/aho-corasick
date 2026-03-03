use std::collections::{HashMap, VecDeque};

// --- Arena pattern ---------------------------------------------------------
//
// The borrow checker won't let you hold &mut references to two different nodes
// at the same time, so a naive `children: Vec<Box<Node>>` with raw child
// pointers is off the table.
//
// The fix: give every node a plain usize index.  All "pointers" are just
// numbers into a Vec<Node> that we own.  No lifetimes, no Rc/RefCell, no
// unsafe — the borrow checker is completely happy because indexing a Vec only
// borrows for the duration of that one expression.
// ---------------------------------------------------------------------------

struct Node {
    // Each outgoing edge is a (char → node-index) pair.
    children: HashMap<char, usize>,
    // Failure link: the longest proper suffix of this node's path-label
    // that is also a prefix of some pattern.  Points back toward the root
    // when no such suffix exists.
    fail: usize,
    // All patterns that end exactly here, plus those "inherited" through the
    // failure link chain (so we never need to chase the chain during search).
    output: Vec<String>,
}

impl Node {
    fn new() -> Self {
        Node {
            children: HashMap::new(),
            fail: 0,
            output: Vec::new(),
        }
    }
}

pub struct AhoCorasick {
    // nodes[0] is always the root.
    nodes: Vec<Node>,
}

impl AhoCorasick {
    /// Build an automaton from a set of patterns.
    pub fn new(patterns: &[&str]) -> Self {
        let mut ac = AhoCorasick {
            nodes: vec![Node::new()],
        };
        for &pat in patterns {
            ac.insert(pat);
        }
        ac.build_failure_links();
        ac
    }

    // ------------------------------------------------------------------
    // Phase 1: build the trie
    // ------------------------------------------------------------------

    fn insert(&mut self, pattern: &str) {
        let mut cur = 0; // start at root
        for ch in pattern.chars() {
            if !self.nodes[cur].children.contains_key(&ch) {
                let new_idx = self.nodes.len();
                self.nodes.push(Node::new());
                self.nodes[cur].children.insert(ch, new_idx);
            }
            cur = self.nodes[cur].children[&ch];
        }
        self.nodes[cur].output.push(pattern.to_string());
    }

    // ------------------------------------------------------------------
    // Phase 2: compute failure links (BFS over the trie)
    //
    // For a node v reached from its parent u via character c:
    //
    //   fail[v] = the node reached by following fail links from u until
    //             we find a node that has an outgoing edge for c
    //             (or we hit the root).
    //
    // We process nodes in BFS order so that fail[u] is already computed
    // when we need it to compute fail[v].
    //
    // Key borrow-checker note: we can't do
    //   for (c, v) in &self.nodes[u].children { ... self.nodes[v].fail = ... }
    // because the outer borrow of nodes[u].children conflicts with the
    // inner mutable borrow of nodes[v].
    //
    // Solution: snapshot the child list into a temporary Vec first.
    // ------------------------------------------------------------------

    fn build_failure_links(&mut self) {
        let mut queue = VecDeque::new();

        // All depth-1 nodes (direct children of root) fail straight back to root.
        // Collect indices first to avoid a simultaneous &/&mut borrow of self.nodes.
        let depth1: Vec<usize> = self.nodes[0].children.values().copied().collect();
        for v in depth1 {
            self.nodes[v].fail = 0;
            queue.push_back(v);
        }

        while let Some(u) = queue.pop_front() {
            // Snapshot children — same trick as above.
            let children: Vec<(char, usize)> = self.nodes[u]
                .children
                .iter()
                .map(|(&c, &v)| (c, v))
                .collect();

            for (c, v) in children {
                queue.push_back(v);

                // Walk the fail-link chain of u to find the longest suffix
                // of (path to u) + c that is a prefix of some pattern.
                let mut f = self.nodes[u].fail;
                self.nodes[v].fail = loop {
                    if let Some(&t) = self.nodes[f].children.get(&c) {
                        break t; // found a matching transition
                    }
                    if f == 0 {
                        break 0; // nothing matched — fall back to root
                    }
                    f = self.nodes[f].fail;
                };

                // Inherit output from the fail state so that during search
                // we never need to follow the chain — all matches are already
                // stored on the current node.
                let fail_idx = self.nodes[v].fail;
                let inherited: Vec<String> = self.nodes[fail_idx].output.clone();
                self.nodes[v].output.extend(inherited);
            }
        }
    }

    // ------------------------------------------------------------------
    // Phase 3: search
    //
    // Walk through the text one character at a time.  At each step, try
    // to follow the outgoing edge for the current character.  If none
    // exists, follow failure links until one does (or we're at root).
    // Then report all patterns stored on the current node.
    // ------------------------------------------------------------------

    /// Returns all matches as `(start_index, pattern)` pairs.
    /// The index is a character position (not a byte offset).
    pub fn search<'a>(&'a self, text: &str) -> Vec<(usize, &'a str)> {
        let mut matches = Vec::new();
        let mut cur = 0;

        for (i, ch) in text.chars().enumerate() {
            // Transition, following failure links on miss.
            cur = loop {
                if let Some(&next) = self.nodes[cur].children.get(&ch) {
                    break next;
                }
                if cur == 0 {
                    break 0; // stay at root
                }
                cur = self.nodes[cur].fail;
            };

            // Every pattern stored here ends at position i.
            for pattern in &self.nodes[cur].output {
                let start = i + 1 - pattern.chars().count();
                matches.push((start, pattern.as_str()));
            }
        }

        matches
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classic_ushers() {
        // The textbook example from the original 1975 paper.
        let ac = AhoCorasick::new(&["he", "she", "his", "hers"]);
        let mut found: Vec<(usize, &str)> = ac.search("ushers");
        found.sort();
        // "she" at 1, "he" at 2, "hers" at 2
        assert_eq!(
            found,
            vec![(1, "she"), (2, "he"), (2, "hers")]
        );
    }

    #[test]
    fn test_no_match() {
        let ac = AhoCorasick::new(&["xyz", "abc"]);
        assert!(ac.search("hello world").is_empty());
    }

    #[test]
    fn test_overlapping_same_char() {
        // All three patterns must be found inside "aaa".
        let ac = AhoCorasick::new(&["a", "aa", "aaa"]);
        let matches = ac.search("aaa");
        let mut patterns: Vec<&str> = matches.iter().map(|&(_, p)| p).collect();
        patterns.sort();
        assert_eq!(patterns, vec!["a", "a", "a", "aa", "aa", "aaa"]);
    }

    #[test]
    fn test_pattern_is_suffix_of_another() {
        let ac = AhoCorasick::new(&["he", "she"]);
        // "she" contains "he" — both should fire at "she".
        let matches = ac.search("she");
        let mut patterns: Vec<&str> = matches.iter().map(|&(_, p)| p).collect();
        patterns.sort();
        assert_eq!(patterns, vec!["he", "she"]);
    }
}
