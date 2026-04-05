mod translator;

use std::env;
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    let input = if args.is_empty() {
        random_phrase().to_string()
    } else {
        args.join(" ")
    };

    let translated = translator::translate_text(&input);
    print_cat(&translated);
}

fn random_phrase() -> &'static str {
    const PHRASES: &[&str] = &[
        "meow",
        "hello human",
        "feed me now",
        "nap time",
        "i own this terminal",
        "where is my food",
    ];

    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as usize)
        .unwrap_or(0);

    PHRASES[n % PHRASES.len()]
}

fn print_cat(text: &str) {
    let lines: Vec<&str> = if text.is_empty() {
        vec!["meow"]
    } else {
        text.lines().collect()
    };

    let width = lines.iter().map(|l| l.chars().count()).max().unwrap_or(4);

    println!(")     /\\__/\\");
    println!("( =/   • •   \\=");
    println!("-------U-U-{}", "-".repeat(width + 2));

    for line in lines {
        println!("| {:width$} |", line, width = width);
    }

    println!("{}", "-".repeat(width + 13));
}