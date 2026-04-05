pub fn translate_text(input: &str) -> String {
    let mut out = String::new();

    for ch in input.chars() {
        if ch.is_ascii_alphabetic() {
            out.push_str(match ch.to_ascii_lowercase() {
                'a' => "aa",
                'b' => "br'p",
                'c' => "ch",
                'd' => "mrd",
                'e' => "eh'r",
                'f' => "pr'ff",
                'g' => "grr",
                'h' => "hss",
                'i' => "mrr'e",
                'j' => "ch'r'ow",
                'k' => "k'",
                'l' => "mrl",
                'm' => "me'",
                'n' => "nrr",
                'o' => "mro",
                'p' => "purr",
                'q' => "k'wrr",
                'r' => "r'r'r",
                's' => "hs",
                't' => "t'r'",
                'u' => "oo'u",
                'v' => "rr'v",
                'w' => "wrr'",
                'x' => "ksss",
                'y' => "yow",
                'z' => "zzz",
                _ => unreachable!(),
            });
        } else if ch.is_alphabetic() {
            out.push_str("???");
        } else {
            out.push(ch);
        }
    }

    out
}