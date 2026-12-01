//! Config lookup and TOML parsing.

use std::io::ErrorKind;

use toml::Table;

pub const DEFAULT_CONF: &str = "/etc/astralia-open/default.toml";

/// `$ASTRALIA_CONF`, else `~/.config/astralia-open/<host>.toml`, else `DEFAULT_CONF`.
/// A missing file falls through; an unreadable or invalid one is an error.
pub fn load() -> Result<Table, String> {
    if let Some(path) = std::env::var_os("ASTRALIA_CONF") {
        let path = path.to_string_lossy();
        let text = std::fs::read_to_string(&*path).map_err(|_| format!("cannot open {path}"))?;
        return parse(&path, &text);
    }
    let home = std::env::var("HOME").unwrap_or_default();
    let user = format!("{home}/.config/astralia-open/{}.toml", hostname());
    for path in [user.as_str(), DEFAULT_CONF] {
        match std::fs::read_to_string(path) {
            Ok(text) => return parse(path, &text),
            Err(e) if e.kind() == ErrorKind::NotFound => continue,
            Err(_) => return Err(format!("cannot open {path}")),
        }
    }
    Err(format!("cannot open {user} or {DEFAULT_CONF}"))
}

fn parse(path: &str, text: &str) -> Result<Table, String> {
    text.parse().map_err(|e: toml::de::Error| format!("invalid config {path}: {}", e.message()))
}

/// String value of `key`; `Err` if it exists but is not a string.
pub fn get<'a>(table: &'a Table, key: &str) -> Result<Option<&'a str>, String> {
    match table.get(key) {
        None => Ok(None),
        Some(v) => v.as_str().map(Some).ok_or_else(|| format!("`{key}` must be a string")),
    }
}

fn hostname() -> String {
    let mut buf = [0u8; 256];
    if unsafe { libc::gethostname(buf.as_mut_ptr().cast(), buf.len() - 1) } != 0 {
        return String::new();
    }
    let len = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    String::from_utf8_lossy(&buf[..len]).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_reads_strings() {
        let t = parse("t", "# apps\nbrowser = \"zen\"\nfile-manager = 'terminal:yazi'\nn = 1\n").unwrap();
        assert_eq!(get(&t, "browser"), Ok(Some("zen")));
        assert_eq!(get(&t, "file-manager"), Ok(Some("terminal:yazi")));
        assert_eq!(get(&t, "file"), Ok(None));
        assert_eq!(get(&t, "n"), Err("`n` must be a string".into()));
        assert!(parse("t", "browser = zen").unwrap_err().starts_with("invalid config t: "));
    }
}
