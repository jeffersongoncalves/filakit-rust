//! Interactive prompts (Laravel Prompts' `text` and `select`). On a terminal they
//! are dialoguer widgets; with piped stdin they read one line per question, like
//! Laravel Prompts' Symfony fallback.

use dialoguer::{Input, Select};
use std::io::{BufRead, IsTerminal, Write};

fn interactive() -> bool {
    std::io::stdin().is_terminal() && std::io::stderr().is_terminal()
}

fn read_line(label: &str) -> Option<String> {
    print!("{label}\n> ");
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    match std::io::stdin().lock().read_line(&mut line) {
        Ok(n) if n > 0 => Some(line.trim().to_string()),
        _ => None,
    }
}

/// A required text answer; `None` when stdin ends without one.
pub fn text(label: &str) -> Option<String> {
    if interactive() {
        return Input::<String>::new()
            .with_prompt(label)
            .interact_text()
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
    }
    read_line(label).filter(|s| !s.is_empty())
}

/// Pick one of `options` (key, label); returns the key. Piped answers may be the key or the label.
pub fn select(label: &str, options: &[(String, String)]) -> Option<String> {
    if interactive() {
        let labels: Vec<&str> = options.iter().map(|(_, l)| l.as_str()).collect();
        return Select::new()
            .with_prompt(label)
            .items(&labels)
            .default(0)
            .interact()
            .ok()
            .map(|i| options[i].0.clone());
    }
    let menu: String = options
        .iter()
        .map(|(k, l)| format!("\n  [{k}] {l}"))
        .collect();
    let answer = read_line(&format!("{label}{menu}"))?;
    options
        .iter()
        .find(|(k, l)| *k == answer || *l == answer)
        .map(|(k, _)| k.clone())
}
