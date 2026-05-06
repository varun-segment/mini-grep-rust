// use std::{thread, time::Duration};
use std::io::{self};

// Note: Item is now String, not &str
pub fn search_v2<'a>(
    query: &'a str,
    lines: impl Iterator<Item = io::Result<String>> + 'a,
) -> impl Iterator<Item = String> + 'a {
    lines
        .flatten() // Removes the io::Result layer
        .enumerate()
        .filter(move |(_idx, line)| line.contains(query))
        .map(|(idx, line)| format!("{}: {}", idx + 1, line))
}

pub fn search_case_insensitive_v2<'a>(
    query: &'a str,
    lines: impl Iterator<Item = io::Result<String>> + 'a,
) -> impl Iterator<Item = String> + 'a {
    let query = query.to_lowercase();
    lines
        .flatten()
        .enumerate()
        .filter(move |(_idx, line)| line.to_lowercase().contains(&query))
        .map(|(idx, line)| format!("{}: {}", idx + 1, line))
}
pub fn search<'a>(query: &'a str, contents: &'a str) -> impl Iterator<Item = &'a str> + 'a {
    contents.lines().filter(move |line| {
        // thread::sleep(Duration::from_millis(5));
        line.contains(&query)
    })
}

pub fn search_case_insensitive<'a>(
    query: &'a str,
    contents: &'a str,
) -> impl Iterator<Item = &'a str> + 'a {
    let query = query.to_lowercase();
    contents
        .lines()
        .filter(move |line| line.to_lowercase().contains(&query))
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn one_result() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.";
        assert_eq!(
            vec!["safe, fast, productive."],
            search(query, contents).collect::<Vec<_>>()
        );
    }

    #[test]
    fn case_insensitive() {
        let query = "rUsT";
        let contents = "\
Rust:
safe, fast, productive.
Pick three 
Trust me.";
        assert_eq!(
            vec!["Rust:", "Trust me."],
            search_case_insensitive(query, contents).collect::<Vec<_>>()
        );
    }
}
