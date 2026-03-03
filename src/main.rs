use aho_corasick::AhoCorasick;

fn main() {
    // -----------------------------------------------------------------------
    // Classic example from the 1975 Aho & Corasick paper:
    //   patterns = { "he", "she", "his", "hers" }
    //   text     = "ushers"
    //   expected = "she" at 1, "he" at 2, "hers" at 2
    // -----------------------------------------------------------------------

    let patterns = ["he", "she", "his", "hers"];
    let text = "ushers";

    println!("Text:     {:?}", text);
    println!("Patterns: {:?}", patterns);
    println!();

    let ac = AhoCorasick::new(&patterns);
    let mut matches = ac.search(text);
    matches.sort_by_key(|&(start, _)| start);

    println!("Matches found: {}", matches.len());
    for &(start, pattern) in &matches {
        println!(
            "  {:?}  starts at char index {}  (\"{}\")",
            pattern,
            start,
            visualise(text, start, pattern.chars().count()),
        );
    }

    // -----------------------------------------------------------------------
    // Second example: overlapping / nested patterns
    // -----------------------------------------------------------------------
    println!();
    let patterns2 = ["rust", "is", "trust"];
    let text2 = "trust is great";
    println!("Text:     {:?}", text2);
    println!("Patterns: {:?}", patterns2);
    println!();

    let ac2 = AhoCorasick::new(&patterns2);
    let mut matches2 = ac2.search(text2);
    matches2.sort_by_key(|&(start, _)| start);

    println!("Matches found: {}", matches2.len());
    for &(start, pattern) in &matches2 {
        println!(
            "  {:?}  starts at char index {}  (\"{}\")",
            pattern,
            start,
            visualise(text2, start, pattern.chars().count()),
        );
    }
}

/// Underline the matched slice for a nicer printout.
fn visualise(text: &str, start: usize, len: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    for (i, &ch) in chars.iter().enumerate() {
        if i == start {
            out.push('[');
        }
        out.push(ch);
        if i == start + len - 1 {
            out.push(']');
        }
    }
    out
}
