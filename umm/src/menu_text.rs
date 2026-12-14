//! Plain menu text for the native UTF-16 setter. No native printf/UTF-8 scratch buffers.
pub const MAX_UNITS: usize = 1023;

pub fn encode(text: &str) -> Vec<u16> {
    let mut out = Vec::with_capacity(text.len().min(MAX_UNITS) + 1);
    for c in text.chars() {
        // Native 0x0e/0x0f are rich-text commands, not display characters.
        if c.is_control() { continue; }
        if out.len() + c.len_utf16() > MAX_UNITS { break; }
        let mut units = [0; 2];
        out.extend_from_slice(c.encode_utf16(&mut units));
    }
    out.push(0);
    out
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn plain_labels_and_percent_are_literal() {
        assert_eq!(encode("Damage 150%"), "Damage 150%\0".encode_utf16().collect::<Vec<_>>());
    }
    #[test] fn empty_text_is_terminated() { assert_eq!(encode(""), vec![0]); }
    #[test] fn commands_and_embedded_nuls_are_removed() {
        assert_eq!(encode("A\0\u{e}\u{f}\nB"), vec![65,66,0]);
    }
    #[test] fn unicode_is_preserved() {
        assert_eq!(encode("勇者 🗡"), "勇者 🗡\0".encode_utf16().collect::<Vec<_>>());
    }
    #[test] fn limit_never_splits_surrogate_pair() {
        let text = "a".repeat(MAX_UNITS-1) + "🗡";
        let out = encode(&text);
        assert_eq!(out.len(), MAX_UNITS);
        assert_eq!(out.last(), Some(&0));
        assert!(String::from_utf16(&out[..out.len()-1]).is_ok());
    }
    #[test] fn bounded_long_text() { assert_eq!(encode(&"x".repeat(10000)).len(), MAX_UNITS+1); }
}
