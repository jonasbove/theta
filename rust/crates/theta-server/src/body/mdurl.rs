//! URL handling as markdown-it does it: `mdurl` (parse, format, encode,
//! decode), `punycode.js`, and markdown-it's own `normalizeLink`,
//! `normalizeLinkText` and `validateLink` (markdown-it/lib/index.mjs).
//!
//! This is deliberately NOT a WHATWG URL parser. `mdurl.parse` is a loose
//! splitter inherited from Node's legacy `url.parse`, and what a link's
//! `href` looks like in `body_html` is whatever that splitter and the two
//! codecs make of it.

use super::js;

#[derive(Default)]
struct Url {
    protocol: Option<String>,
    slashes: bool,
    auth: Option<String>,
    port: Option<String>,
    hostname: Option<String>,
    hash: Option<String>,
    search: Option<String>,
    pathname: Option<String>,
}

const NON_HOST_CHARS: &[char] = &[
    '%', '/', '?', ';', '#', '\'', '{', '}', '|', '\\', '^', '`', '<', '>', '"', ' ', '\r', '\n',
    '\t',
];

/// `/^[+a-z0-9A-Z_-]{0,63}$/`
fn is_hostname_part(part: &[u16]) -> bool {
    part.len() <= 63 && part.iter().all(|&u| is_hostname_unit(u))
}
fn is_hostname_unit(u: u16) -> bool {
    u8::try_from(u).is_ok_and(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'_' | b'-'))
}

/// `mdurl.parse(url, true)`.
fn parse(url: &str) -> Url {
    let mut u = Url::default();
    let mut rest = js::trim(url).to_string();

    // /^([a-z0-9.+-]+:)/i
    let scheme_len = rest
        .bytes()
        .take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'+' | b'-'))
        .count();
    let proto = (scheme_len > 0 && rest.as_bytes().get(scheme_len) == Some(&b':'))
        .then(|| rest[..=scheme_len].to_string());
    if let Some(p) = &proto {
        rest = rest[p.len()..].to_string();
        u.protocol = Some(p.clone());
    }
    // The lookups below are on the protocol AS WRITTEN: `hostlessProtocol`
    // and `slashedProtocol` hold lower-case keys only.
    let hostless = proto.as_deref() == Some("javascript:");
    let slashed = matches!(
        proto.as_deref(),
        Some("http:" | "https:" | "ftp:" | "gopher:" | "file:")
    );

    let slashes = rest.starts_with("//");
    if slashes && !hostless {
        rest = rest[2..].to_string();
        u.slashes = true;
    }

    if !hostless && (slashes || (proto.is_some() && !slashed)) {
        // The first of `/ ? #` ends the host; an `@` before it ends the auth.
        let host_end = rest.find(['/', '?', '#']);
        let at = match host_end {
            None => rest.rfind('@'),
            // `lastIndexOf("@", hostEnd)`: at or before hostEnd.
            Some(end) => rest[..end].rfind('@'),
        };
        if let Some(at) = at {
            u.auth = Some(rest[..at].to_string());
            rest = rest[at + 1..].to_string();
        }

        let mut host_end = rest.find(NON_HOST_CHARS).unwrap_or(rest.len());
        if host_end > 0 && rest.as_bytes()[host_end - 1] == b':' {
            host_end -= 1;
        }
        let host = rest[..host_end].to_string();
        rest = rest[host_end..].to_string();

        // parseHost: /:[0-9]*$/
        let digits = host.bytes().rev().take_while(u8::is_ascii_digit).count();
        let mut hostname = host.clone();
        if host.len() > digits && host.as_bytes()[host.len() - digits - 1] == b':' {
            if digits > 0 {
                u.port = Some(host[host.len() - digits..].to_string());
            }
            hostname = host[..host.len() - digits - 1].to_string();
        }

        let ipv6 = hostname.starts_with('[') && hostname.ends_with(']');
        if !ipv6 {
            let parts: Vec<&str> = hostname.split('.').collect();
            for (i, part) in parts.iter().enumerate() {
                if part.is_empty() {
                    continue;
                }
                let units: Vec<u16> = part.encode_utf16().collect();
                if is_hostname_part(&units) {
                    continue;
                }
                // Non-ASCII is given the benefit of the doubt, unit by unit.
                let masked: Vec<u16> = units
                    .iter()
                    .map(|&c| if c > 127 { u16::from(b'x') } else { c })
                    .collect();
                if is_hostname_part(&masked) {
                    continue;
                }
                // The host ends inside this part; the rest is path.
                let mut valid: Vec<String> = parts[..i].iter().map(|s| (*s).to_string()).collect();
                let mut not_host: Vec<String> =
                    parts[i + 1..].iter().map(|s| (*s).to_string()).collect();
                // /^([+a-z0-9A-Z_-]{0,63})(.*)$/ — `.` stops at a line terminator.
                let lead = part
                    .bytes()
                    .take(63)
                    .take_while(|b| is_hostname_unit(u16::from(*b)))
                    .count();
                if !part[lead..].contains(['\u{2028}', '\u{2029}']) {
                    valid.push(part[..lead].to_string());
                    not_host.insert(0, part[lead..].to_string());
                }
                if !not_host.is_empty() {
                    rest = format!("{}{}", not_host.join("."), rest);
                }
                hostname = valid.join(".");
                break;
            }
        }
        if js::utf16_len(&hostname) > 255 {
            hostname = String::new();
        }
        if ipv6 {
            // `substr(1, length - 2)`; the host may just have been emptied.
            hostname = hostname
                .get(1..hostname.len().saturating_sub(1))
                .unwrap_or("")
                .to_string();
        }
        u.hostname = Some(hostname);
    }

    if let Some(hash) = rest.find('#') {
        u.hash = Some(rest[hash..].to_string());
        rest.truncate(hash);
    }
    if let Some(qm) = rest.find('?') {
        u.search = Some(rest[qm..].to_string());
        rest.truncate(qm);
    }
    if !rest.is_empty() {
        u.pathname = Some(rest);
    }
    u
}

/// `mdurl.format`.
fn format(u: &Url) -> String {
    let mut out = String::new();
    out.push_str(u.protocol.as_deref().unwrap_or(""));
    if u.slashes {
        out.push_str("//");
    }
    if let Some(auth) = u.auth.as_deref().filter(|a| !a.is_empty()) {
        out.push_str(auth);
        out.push('@');
    }
    let hostname = u.hostname.as_deref().unwrap_or("");
    if hostname.contains(':') {
        out.push('[');
        out.push_str(hostname);
        out.push(']');
    } else {
        out.push_str(hostname);
    }
    if let Some(port) = &u.port {
        out.push(':');
        out.push_str(port);
    }
    out.push_str(u.pathname.as_deref().unwrap_or(""));
    out.push_str(u.search.as_deref().unwrap_or(""));
    out.push_str(u.hash.as_deref().unwrap_or(""));
    out
}

fn push_percent(out: &mut String, byte: u8) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    out.push('%');
    out.push(HEX[usize::from(byte >> 4)] as char);
    out.push(HEX[usize::from(byte & 15)] as char);
}

/// `mdurl.encode(s)` with its defaults: keep what is already escaped, leave
/// the reserved set alone, percent-encode the rest as UTF-8.
fn encode(s: &str) -> String {
    const KEEP: &[u8] = b";/?:@&=+$,-_.!~*'()#";
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'%'
            && bytes.get(i + 1).is_some_and(u8::is_ascii_hexdigit)
            && bytes.get(i + 2).is_some_and(u8::is_ascii_hexdigit)
        {
            out.push_str(&s[i..i + 3]);
            i += 3;
            continue;
        }
        if b.is_ascii_alphanumeric() || KEEP.contains(&b) {
            out.push(b as char);
        } else {
            push_percent(&mut out, b);
        }
        i += 1;
    }
    out
}

/// `mdurl.decode(s, exclude)`: percent-escapes back to characters, except the
/// ASCII ones in `exclude`, which stay escaped (upper-cased).
fn decode(s: &str, exclude: &[u8]) -> String {
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    let mut copied = 0;
    while i < bytes.len() {
        if !is_escape(bytes, i) {
            i += 1;
            continue;
        }
        out.push_str(&s[copied..i]);
        // One maximal run of `%XX`.
        let mut seq = Vec::new();
        while is_escape(bytes, i) {
            seq.push(u8::from_str_radix(&s[i + 1..i + 3], 16).unwrap_or(0));
            i += 3;
        }
        copied = i;
        decode_run(&seq, exclude, &mut out);
    }
    out.push_str(&s[copied..]);
    out
}

fn is_escape(bytes: &[u8], i: usize) -> bool {
    bytes.get(i) == Some(&b'%')
        && bytes.get(i + 1).is_some_and(u8::is_ascii_hexdigit)
        && bytes.get(i + 2).is_some_and(u8::is_ascii_hexdigit)
}

fn decode_run(seq: &[u8], exclude: &[u8], out: &mut String) {
    let cont = |b: Option<&u8>| b.is_some_and(|b| b & 0xc0 == 0x80);
    let mut i = 0;
    while i < seq.len() {
        let b1 = seq[i];
        if b1 < 0x80 {
            if exclude.contains(&b1) {
                push_percent(out, b1);
            } else {
                out.push(b1 as char);
            }
            i += 1;
            continue;
        }
        if b1 & 0xe0 == 0xc0 && cont(seq.get(i + 1)) {
            let chr = (u32::from(b1) << 6 & 0x7c0) | u32::from(seq[i + 1] & 0x3f);
            if chr < 0x80 {
                out.push_str("\u{fffd}\u{fffd}");
            } else {
                out.push(char::from_u32(chr).unwrap_or('\u{fffd}'));
            }
            i += 2;
            continue;
        }
        if b1 & 0xf0 == 0xe0 && cont(seq.get(i + 1)) && cont(seq.get(i + 2)) {
            let chr = (u32::from(b1) << 12 & 0xf000)
                | (u32::from(seq[i + 1]) << 6 & 0xfc0)
                | u32::from(seq[i + 2] & 0x3f);
            match char::from_u32(chr).filter(|_| chr >= 0x800) {
                Some(c) => out.push(c),
                None => out.push_str("\u{fffd}\u{fffd}\u{fffd}"),
            }
            i += 3;
            continue;
        }
        if b1 & 0xf8 == 0xf0 && cont(seq.get(i + 1)) && cont(seq.get(i + 2)) && cont(seq.get(i + 3))
        {
            let chr = (u32::from(b1) << 18 & 0x1c_0000)
                | (u32::from(seq[i + 1]) << 12 & 0x3_f000)
                | (u32::from(seq[i + 2]) << 6 & 0xfc0)
                | u32::from(seq[i + 3] & 0x3f);
            match char::from_u32(chr).filter(|_| chr >= 0x1_0000) {
                Some(c) => out.push(c),
                None => out.push_str("\u{fffd}\u{fffd}\u{fffd}\u{fffd}"),
            }
            i += 4;
            continue;
        }
        out.push('\u{fffd}');
        i += 1;
    }
}

// --- punycode.js -------------------------------------------------------------

const BASE: u32 = 36;
const T_MIN: u32 = 1;
const T_MAX: u32 = 26;
const SKEW: u32 = 38;
const DAMP: u32 = 700;
const MAX_INT: u32 = 0x7fff_ffff;

fn adapt(mut delta: u32, num_points: u32, first: bool) -> u32 {
    delta = if first { delta / DAMP } else { delta >> 1 };
    delta += delta / num_points;
    let mut k = 0;
    while delta > ((BASE - T_MIN) * T_MAX) >> 1 {
        delta /= BASE - T_MIN;
        k += BASE;
    }
    k + (BASE - T_MIN + 1) * delta / (delta + SKEW)
}

fn threshold(k: u32, bias: u32) -> u32 {
    if k <= bias {
        T_MIN
    } else if k >= bias + T_MAX {
        T_MAX
    } else {
        k - bias
    }
}

fn digit_to_basic(digit: u32) -> char {
    // 0..25 -> a..z, 26..35 -> 0..9
    let b = if digit < 26 {
        b'a' + digit as u8
    } else {
        b'0' + (digit - 26) as u8
    };
    b as char
}

/// `punycode.encode`; `None` where the original throws (overflow).
fn puny_encode(input: &str) -> Option<String> {
    let points: Vec<u32> = input.chars().map(|c| c as u32).collect();
    let mut out: String = input.chars().filter(char::is_ascii).collect();
    let basic = u32::try_from(out.len()).ok()?;
    let mut handled = basic;
    if basic > 0 {
        out.push('-');
    }
    let (mut n, mut delta, mut bias) = (128u32, 0u32, 72u32);
    while (handled as usize) < points.len() {
        let m = points.iter().copied().filter(|&c| c >= n).min()?;
        if m - n > (MAX_INT - delta) / (handled + 1) {
            return None;
        }
        delta += (m - n) * (handled + 1);
        n = m;
        for &c in &points {
            if c < n {
                delta += 1;
                if delta > MAX_INT {
                    return None;
                }
            }
            if c == n {
                let mut q = delta;
                let mut k = BASE;
                loop {
                    let t = threshold(k, bias);
                    if q < t {
                        break;
                    }
                    out.push(digit_to_basic(t + (q - t) % (BASE - t)));
                    q = (q - t) / (BASE - t);
                    k += BASE;
                }
                out.push(digit_to_basic(q));
                bias = adapt(delta, handled + 1, handled == basic);
                delta = 0;
                handled += 1;
            }
        }
        delta += 1;
        n += 1;
    }
    Some(out)
}

/// `punycode.decode`; `None` where the original throws.
fn puny_decode(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let basic = input.rfind('-').unwrap_or(0);
    let mut out: Vec<u32> = Vec::new();
    for &b in &bytes[..basic] {
        if b >= 0x80 {
            return None;
        }
        out.push(u32::from(b));
    }
    let (mut i, mut n, mut bias) = (0u32, 128u32, 72u32);
    let mut index = if basic > 0 { basic + 1 } else { 0 };
    while index < bytes.len() {
        let old_i = i;
        let (mut w, mut k) = (1u32, BASE);
        loop {
            let b = *bytes.get(index)?;
            index += 1;
            let digit = match b {
                b'0'..=b'9' => 26 + u32::from(b - b'0'),
                b'A'..=b'Z' => u32::from(b - b'A'),
                b'a'..=b'z' => u32::from(b - b'a'),
                _ => return None,
            };
            if digit > (MAX_INT - i) / w {
                return None;
            }
            i += digit * w;
            let t = threshold(k, bias);
            if digit < t {
                break;
            }
            if w > MAX_INT / (BASE - t) {
                return None;
            }
            w *= BASE - t;
            k += BASE;
        }
        let len = u32::try_from(out.len()).ok()? + 1;
        bias = adapt(i - old_i, len, old_i == 0);
        if i / len > MAX_INT - n {
            return None;
        }
        n += i / len;
        i %= len;
        out.insert(i as usize, n);
        i += 1;
    }
    // `String.fromCodePoint` throws past U+10FFFF. It does NOT throw for a
    // surrogate, which a Rust string cannot hold: that one case is U+FFFD
    // here (as it is by the time such a string reaches Postgres).
    out.into_iter()
        .map(|cp| {
            if cp > 0x10_ffff {
                None
            } else {
                Some(char::from_u32(cp).unwrap_or('\u{fffd}'))
            }
        })
        .collect()
}

/// `mapDomain`: an optional `local@`, then each dot-separated label.
fn map_domain(domain: &str, label: impl Fn(&str) -> Option<String>) -> Option<String> {
    let mut parts = domain.split('@');
    let first = parts.next().unwrap_or("");
    let (prefix, domain) = match parts.next() {
        Some(second) => (format!("{first}@"), second),
        None => (String::new(), first),
    };
    let domain = domain.replace(['\u{3002}', '\u{ff0e}', '\u{ff61}'], ".");
    let labels: Option<Vec<String>> = domain.split('.').map(label).collect();
    Some(format!("{prefix}{}", labels?.join(".")))
}

fn to_ascii(domain: &str) -> Option<String> {
    map_domain(domain, |l| {
        if l.is_ascii() {
            Some(l.to_string())
        } else {
            puny_encode(l).map(|e| format!("xn--{e}"))
        }
    })
}

fn to_unicode(domain: &str) -> Option<String> {
    map_domain(domain, |l| match l.strip_prefix("xn--") {
        Some(rest) => puny_decode(&rest.to_lowercase()),
        None => Some(l.to_string()),
    })
}

// --- markdown-it's three ---------------------------------------------------------

fn recode_hostname(u: &mut Url, recode: impl Fn(&str) -> Option<String>) {
    let Some(hostname) = u.hostname.as_deref().filter(|h| !h.is_empty()) else {
        return;
    };
    // As written, again: `HTTP:` is not in `RECODE_HOSTNAME_FOR`.
    let recodable = match u.protocol.as_deref() {
        None => true,
        Some(p) => matches!(p, "http:" | "https:" | "mailto:"),
    };
    if recodable && let Some(recoded) = recode(hostname) {
        u.hostname = Some(recoded);
    }
}

/// What goes in `href`/`src`.
pub(super) fn normalize_link(url: &str) -> String {
    let mut parsed = parse(url);
    recode_hostname(&mut parsed, to_ascii);
    encode(&format(&parsed))
}

/// What an autolink shows as its text.
pub(super) fn normalize_link_text(url: &str) -> String {
    let mut parsed = parse(url);
    recode_hostname(&mut parsed, to_unicode);
    decode(&format(&parsed), b";/?:@&=+$,#%")
}

/// `validateLink`: no `javascript:`, `vbscript:`, `file:` or `data:` (bar
/// four image types). The sanitizer's scheme allowlist is the other half.
pub(super) fn validate_link(url: &str) -> bool {
    let s = js::trim(url).to_lowercase();
    let bad = ["vbscript:", "javascript:", "file:", "data:"]
        .iter()
        .any(|p| s.starts_with(p));
    if !bad {
        return true;
    }
    [
        "data:image/gif;",
        "data:image/png;",
        "data:image/jpeg;",
        "data:image/webp;",
    ]
    .iter()
    .any(|p| s.starts_with(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_normalised_as_mdurl_does() {
        assert_eq!(
            normalize_link("https://bücher.de/æ ø?q=é#ü"),
            "https://xn--bcher-kva.de/%C3%A6%20%C3%B8?q=%C3%A9#%C3%BC"
        );
        assert_eq!(
            normalize_link("HTTPS://bücher.de"),
            "HTTPS://b%C3%BCcher.de"
        );
        assert_eq!(normalize_link("/a%20b%2"), "/a%20b%252");
        assert_eq!(
            normalize_link_text("https://xn--bcher-kva.de/%C3%A6%2F"),
            "https://bücher.de/æ%2F"
        );
    }

    #[test]
    fn dangerous_schemes_do_not_validate() {
        assert!(!validate_link(" JavaScript:alert(1)"));
        assert!(!validate_link("data:text/html,x"));
        assert!(validate_link("data:image/png;base64,AAAA"));
        assert!(validate_link("https://example.com"));
    }
}
