use std::collections::HashMap;
use std::error::Error;

use globset::{Glob, GlobMatcher};
use regex::Regex;
use serde::Deserialize;
use walkdir::{DirEntry, WalkDir};

/// The contents of rules.toml.
#[derive(Deserialize)]
struct Config {
    vars: HashMap<String, String>,
    rule: Vec<RuleConfig>,
}

#[derive(Deserialize)]
struct RuleConfig {
    files: String,
    name: String,
}

/// A rule compiled and ready to check file names against.
struct Rule {
    files: GlobMatcher,
    name: Regex,
}

/// Creates regex expression out of name template.
///
/// The following syntax is being applied:
///   <var>   -> the variable's regex
///   [...]   -> optional part
///   (a|b)   -> one of the alternatives
///   other   -> that exact text
fn template_to_regex(
    template: &str,
    vars: &HashMap<String, String>,
) -> Result<Regex, Box<dyn Error>> {
    let mut regex = String::from("^");
    let mut chars = template.chars();
    while let Some(c) = chars.next() {
        match c {
            '<' => {
                let var: String = chars.by_ref().take_while(|&c| c != '>').collect();
                let pattern = vars
                    .get(&var)
                    .ok_or(format!("undefined variable <{var}>"))?;
                regex.push_str(&format!("(?:{pattern})"));
            }
            '[' | '(' => regex.push_str("(?:"),
            ']' => regex.push_str(")?"),
            ')' => regex.push(')'),
            '|' => regex.push('|'),
            _ => regex.push_str(&regex::escape(&c.to_string())),
        }
    }
    regex.push('$');
    Ok(Regex::new(&regex)?)
}

fn load_rules(path: &str) -> Result<Vec<Rule>, Box<dyn Error>> {
    let config: Config = toml::from_str(&std::fs::read_to_string(path)?)?;
    let mut rules = Vec::new();
    for rule in config.rule {
        rules.push(Rule {
            files: Glob::new(&rule.files)?.compile_matcher(),
            name: template_to_regex(&rule.name, &config.vars)?,
        });
    }
    Ok(rules)
}

fn is_hidden(entry: &DirEntry) -> bool {
    entry.depth() > 0 && entry.file_name().to_string_lossy().starts_with('.')
}

fn main() -> Result<(), Box<dyn Error>> {
    let rules = load_rules("rules.toml")?;

    let start_directory = dirs::home_dir().ok_or("no home directory")?;
    for entry in WalkDir::new(start_directory)
        .into_iter()
        .filter_entry(|entry| !is_hidden(entry))
        .filter_map(Result::ok)
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let file_name = entry.file_name().to_string_lossy();

        let Some(rule) = rules.iter().find(|rule| rule.files.is_match(&*file_name)) else {
            continue;
        };
        if !rule.name.is_match(&file_name) {
            println!("{}", entry.path().display());
        }
    }
    Ok(())
}
