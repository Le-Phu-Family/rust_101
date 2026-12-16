// Case-sensitive search
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .lines()
        .filter(|line| line.contains(query))
        .collect()
}

// Case-insensitive search
pub fn search_case_insensitive<'a>( query: &str, contents: &'a str ) -> Vec<&'a str> {

    contents
            .lines()
            .filter(|line| line.to_lowercase().contains(query.to_lowercase().as_str()))
            .collect()
}
/* 
// Case-sensitive search
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut matches = Vec::new();

    for line in contents.lines() {
        if line.contains(query) {
            matches.push(line);
        }
    }

    matches
}

// Case-insensitive search
pub fn search_case_insensitive<'a>(
    query: &str,
    contents: &'a str,
) -> Vec<&'a str> {
    let normalized_query = query.to_lowercase();
    let mut matches = Vec::new();

    for line in contents.lines() {
        if line.to_lowercase().contains(normalized_query.as_str()) {
            matches.push(line);
        }
    }

    matches
}
*/

// Unit testing
#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "Rust is fast.\nPython is flexible.\nRUST is safe.";

    #[test]
    fn case_sensitive() {
        assert_eq!(
            search("Rust", TEXT),
            vec!["Rust is fast."]
        );
    }

    #[test]
    fn case_insensitive() {
        assert_eq!(
            search_case_insensitive("rust", TEXT),
            vec!["Rust is fast.", "RUST is safe."]
        );
    }

    #[test]
    fn no_results() {
        assert!(search("Java", TEXT).is_empty());
    }
}