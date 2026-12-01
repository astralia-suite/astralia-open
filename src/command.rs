//! Turns a config entry into an argv.

use toml::Table;

use crate::config;

/// argv for `key` plus `extra`; `terminal:<cmd>` runs as `<terminal> -e <cmd>`.
pub fn build(table: &Table, key: &str, extra: &[String]) -> Result<Vec<String>, String> {
    let value = config::get(table, key)?.ok_or_else(|| format!("unknown app: {key}"))?;
    let mut argv = Vec::new();
    let mut cmd = value.trim_start_matches([' ', '\t']);
    if let Some(rest) = cmd.strip_prefix("terminal:") {
        let term = config::get(table, "terminal")?.ok_or("no `terminal` entry")?;
        argv.extend(split(term));
        argv.push("-e".to_string());
        cmd = rest;
    }
    argv.extend(split(cmd));
    argv.extend_from_slice(extra);
    if argv.is_empty() {
        return Err(format!("cannot launch: {key}"));
    }
    Ok(argv)
}

/// No shell: split on space, tab and CR, no quoting.
fn split(s: &str) -> impl Iterator<Item = String> + '_ {
    s.split([' ', '\t', '\r']).filter(|t| !t.is_empty()).map(String::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_argv() {
        let t: Table = "terminal = 'astralia-term --x'\neditor = 'code -n'\nfm = 'terminal:yazi'\nempty = ''"
            .parse()
            .unwrap();
        let args = |k: &str, extra: &[&str]| build(&t, k, &extra.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(args("editor", &["a b"]).unwrap(), ["code", "-n", "a b"]);
        assert_eq!(args("fm", &["."]).unwrap(), ["astralia-term", "--x", "-e", "yazi", "."]);
        assert_eq!(args("terminal", &[]).unwrap(), ["astralia-term", "--x"]);
        assert_eq!(args("nope", &[]).unwrap_err(), "unknown app: nope");
        assert_eq!(args("empty", &[]).unwrap_err(), "cannot launch: empty");

        let no_term: Table = "fm = 'terminal:yazi'".parse().unwrap();
        assert_eq!(build(&no_term, "fm", &[]).unwrap_err(), "no `terminal` entry");
    }
}
