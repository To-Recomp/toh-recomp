//! The accepted dumps: `config/rom.sha1`, compiled in so that a built binary needs no repository.
use sha1::{Digest, Sha1};
use std::sync::LazyLock;

/// One accepted dump.
#[derive(Debug, PartialEq, Eq)]
pub struct Dump {
    pub sha1: &'static str,
    /// Game code of the DS header (`CTUJ`, `CTGJ`).
    pub code: &'static str,
    /// Release name.
    pub name: &'static str,
}

fn parse(list: &'static str) -> Vec<Dump> {
    list.lines()
        .filter_map(|line| {
            let (fields, name) = line.split_once('#').unwrap_or((line, ""));
            let mut w = fields.split_whitespace();
            Some(Dump {
                sha1: w.next()?,
                code: w.next()?,
                name: name.trim(),
            })
        })
        .collect()
}

pub static DUMPS: LazyLock<Vec<Dump>> =
    LazyLock::new(|| parse(include_str!("../../../config/rom.sha1")));

/// The accepted dump `data` is, by SHA-1.
pub fn identify(data: &[u8]) -> Result<&'static Dump, String> {
    let sha1: String = Sha1::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    DUMPS.iter().find(|d| d.sha1 == sha1).ok_or_else(|| {
        let known: Vec<&str> = DUMPS.iter().map(|d| d.name).collect();
        format!(
            "SHA-1 {sha1} is not a supported dump (supported: {})",
            known.join(", ")
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_editions_are_listed_with_their_game_code() {
        let codes: Vec<&str> = DUMPS.iter().map(|d| d.code).collect();
        assert_eq!(codes, ["CTUJ", "CTGJ"]);
        assert!(DUMPS
            .iter()
            .all(|d| d.sha1.len() == 40 && d.name.starts_with("Tales of Hearts")));
    }

    #[test]
    fn an_unknown_file_is_refused() {
        assert!(identify(b"not a rom")
            .unwrap_err()
            .contains("not a supported dump"));
    }
}
