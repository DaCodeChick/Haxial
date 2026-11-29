//! FNV-1a 32-bit hash with ASCII case-insensitive matching, mirroring the
//! legacy string-key conventions (see `AGENTS.md` "Legacy string handling"
//! and `research/appearance-edit/00-overview.md`).
//!
//! Case folding is **ASCII-only** (`A-Z` -> `a-z`, bytes `>= 0x80` are *not*
//! folded) because the legacy comparison routine indexes a 256-entry ASCII
//! table and leaves high bytes alone. Non-ASCII is passed through unchanged.

/// FNV-1a 32-bit offset basis.
pub const FNV1A32_OFFSET: u32 = 0x811c_9dc5;
/// FNV-1a 32-bit prime.
pub const FNV1A32_PRIME: u32 = 0x0100_0193;

/// Byte-wise FNV-1a over raw bytes.
pub fn fnv1a32(data: &[u8]) -> u32 {
    let mut h = FNV1A32_OFFSET;
    for &b in data {
        h ^= b as u32;
        h = h.wrapping_mul(FNV1A32_PRIME);
    }
    h
}

/// ASCII-lowercasing FNV-1a over raw bytes (legacy case-insensitive key
/// equality: two strings match iff this hash *and* length agree — see
/// [`crate::hash`] module docs on collision policy below).
pub fn fnv1a32_lower_bytes(data: &[u8]) -> u32 {
    let mut h = FNV1A32_OFFSET;
    for &b in data {
        h ^= ascii_lower_byte(b) as u32;
        h = h.wrapping_mul(FNV1A32_PRIME);
    }
    h
}

/// ASCII-lowercasing FNV-1a over a `&str`'s UTF-8 bytes.
pub fn fnv1a32_lower(s: &str) -> u32 {
    fnv1a32_lower_bytes(s.as_bytes())
}

/// ASCII lowercase for a single byte: only `A-Z` folds; `>= 0x80` is kept.
#[inline]
pub fn ascii_lower_byte(b: u8) -> u8 {
    if b.is_ascii_uppercase() {
        b + 32
    } else {
        b
    }
}

/// Normalize a resource path/prefix key:
/// - backslashes become forward slashes,
/// - runs of separators collapse to one,
/// - a trailing separator is dropped,
/// - ASCII characters are lowercased.
///
/// Used for appearance resource-prefix matching (`Widget\Skins\...` style
/// keys). Not a filesystem path API; whitespace is preserved verbatim.
pub fn normalize_path_key(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_sep = false;
    for c in s.chars() {
        let is_sep = matches!(c, '/' | '\\');
        if is_sep {
            if !prev_sep {
                out.push('/');
            }
            prev_sep = true;
        } else {
            out.push(ascii_lower_char(c));
            prev_sep = false;
        }
    }
    if out.ends_with('/') && out.len() > 1 {
        out.pop();
    }
    out
}

fn ascii_lower_char(c: char) -> char {
    if c.is_ascii_uppercase() {
        (c as u8 + 32) as char
    } else {
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_fnv_vectors() {
        // Standard FNV-1a 32 test vectors (independent oracle:
        // http://www.isthe.com/chongo/tech/comp/fnv/ reference values).
        assert_eq!(fnv1a32(b""), 0x811c_9dc5);
        assert_eq!(fnv1a32(b"a"), 0xe40c_292c);
        assert_eq!(fnv1a32(b"foobar"), 0xbf9c_f968);
        assert_eq!(fnv1a32(b"http://slashdot/"), 0xd0f8_4534);
    }

    #[test]
    fn case_insensitive_matching() {
        assert_eq!(fnv1a32_lower("Widget"), fnv1a32_lower("WIDGET"));
        assert_eq!(fnv1a32_lower("widget"), fnv1a32_lower("wIdGeT"));
        assert_ne!(fnv1a32_lower("widget"), fnv1a32_lower("widger"));
        // 'K' (0x4b) folds to 'k': equal hashes only for same-length keys.
        assert_eq!(
            fnv1a32_lower_bytes(b"WIDGET"),
            fnv1a32_lower_bytes(b"widget")
        );
    }

    #[test]
    fn high_bytes_pass_through_unfolded() {
        // Bytes >= 0x80 hash as themselves.
        assert_eq!(fnv1a32_lower_bytes(&[0x80]), fnv1a32(&[0x80]));
        assert_ne!(fnv1a32_lower_bytes(&[0xCA]), fnv1a32_lower_bytes(&[0x61]));
    }

    #[test]
    fn documented_collision_pair() {
        // Found by exhaustive search over 5-letter lowercase words:
        // demonstrates that 32-bit equality alone is NOT identity; key
        // consumers must compare full bytes after a hash hit.
        assert_eq!(fnv1a32(b"glbvs"), fnv1a32(b"yacxa"));
        assert_eq!(fnv1a32(b"glbvs"), 2713492047);
    }

    #[test]
    fn path_normalization() {
        assert_eq!(normalize_path_key("Widget\\Skins\\"), "widget/skins");
        assert_eq!(normalize_path_key("widget//skins///"), "widget/skins");
        assert_eq!(normalize_path_key("W\\S"), "w/s");
        assert_eq!(normalize_path_key("/"), "/"); // root keeps its slash
        assert_eq!(
            normalize_path_key("Appearance"),
            normalize_path_key("APPEARANCE\\\\")
        );
    }
}
