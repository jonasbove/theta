//! Whose address an anonymous request is counted under: Fastify's
//! `request.ip`. Ported from `backend/src/auth/trust-proxy.ts`
//! (`parseTrustProxy`), `fastify/lib/request.js` and the two packages it
//! reads the address with, `@fastify/forwarded` and `@fastify/proxy-addr`.
//!
//! The address is the socket's peer, unless the peer is a TRUSTED hop
//! (`TRUST_PROXY`, by default `loopback`): then it is the entry that hop
//! wrote into `X-Forwarded-For`, and so on leftwards for as long as the
//! entries are trusted hops themselves.
//!
//! This port answers only where it can be certain to agree with the original.
//! `ipaddr.js` reads more spellings of an address than Rust's parser does
//! (`127.1`, octal and hex parts, zone ids), so an entry this side cannot read
//! but would have to JUDGE is `None`, and so is a `TRUST_PROXY` it does not
//! model. `None` means "the original answers this request".

use axum::http::HeaderMap;
use std::net::IpAddr;

/// `TRUST_PROXY`, compiled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrustProxy {
    /// `none` and its spellings: the peer is always the address.
    Nobody,
    Hops(Vec<Subnet>),
    /// A list with an entry this port does not model (a netmask, an
    /// IPv4-mapped subnet, a spelling only `ipaddr.js` reads).
    Unmodelled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subnet {
    ip: IpAddr,
    prefix: u8,
}

/// `IP_RANGES` in proxy-addr.
const RANGES: [(&str, &[&str]); 3] = [
    ("linklocal", &["169.254.0.0/16", "fe80::/10"]),
    ("loopback", &["127.0.0.1/8", "::1/128"]),
    (
        "uniquelocal",
        &["10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16", "fc00::/7"],
    ),
];

impl TrustProxy {
    /// `parseTrustProxy`, then `proxyAddr.compile`. `Err` is a value the
    /// original refuses to start with.
    pub fn parse(raw: &str) -> Result<Self, String> {
        let value = raw.trim().to_ascii_lowercase();
        if ["", "none", "off", "false", "no", "0"].contains(&value.as_str()) {
            return Ok(Self::Nobody);
        }
        if ["true", "yes", "on", "all", "*", "any", "1"].contains(&value.as_str()) {
            return Err(format!(
                "TRUST_PROXY={raw:?} would trust every X-Forwarded-For entry"
            ));
        }
        if value
            .strip_prefix("hops:")
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        {
            return Err(format!(
                "TRUST_PROXY={raw:?}: a hop count is no longer supported"
            ));
        }
        let mut hops = Vec::new();
        for entry in raw.split(',').map(str::trim).filter(|e| !e.is_empty()) {
            let named = RANGES.iter().find(|(name, _)| *name == entry);
            let notes: &[&str] = named.map_or(std::slice::from_ref(&entry), |(_, notes)| notes);
            for note in notes {
                match Subnet::parse(note) {
                    Some(subnet) => hops.push(subnet),
                    None => return Ok(Self::Unmodelled),
                }
            }
        }
        Ok(if hops.is_empty() {
            Self::Nobody
        } else {
            Self::Hops(hops)
        })
    }

    /// `trust(addr)`: is this address one of the hops? `None`: cannot say.
    fn trusts(&self, addr: &str) -> Option<bool> {
        let hops = match self {
            Self::Nobody => return Some(false),
            Self::Unmodelled => return None,
            Self::Hops(hops) => hops,
        };
        let Ok(ip) = addr.parse::<IpAddr>() else {
            // Not an address at all is not a hop. What only MIGHT be one to
            // `ipaddr.js` (digits, hex, dots, colons, a zone) is not judged.
            let never_an_address = !addr.contains('%')
                && addr
                    .chars()
                    .any(|c| !(c.is_ascii_hexdigit() || matches!(c, 'x' | 'X' | ':' | '.')));
            return never_an_address.then_some(false);
        };
        let ip = canonical(ip);
        Some(hops.iter().any(|subnet| subnet.contains(ip)))
    }
}

/// An IPv4-mapped address is judged as the IPv4 address it carries.
fn canonical(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => v6.to_ipv4_mapped().map_or(ip, IpAddr::V4),
        IpAddr::V4(_) => ip,
    }
}

impl Subnet {
    /// `parseipNotation`, for an address with an optional `/prefix` in
    /// digits. Anything else (a netmask, an IPv4-mapped subnet) is `None`.
    fn parse(note: &str) -> Option<Self> {
        let (address, prefix) = match note.rsplit_once('/') {
            Some((address, prefix)) => (address, Some(prefix)),
            None => (note, None),
        };
        let ip: IpAddr = address.parse().ok()?;
        if matches!(ip, IpAddr::V6(v6) if v6.to_ipv4_mapped().is_some()) {
            return None;
        }
        let max = if ip.is_ipv4() { 32 } else { 128 };
        let prefix = match prefix {
            None => max,
            Some(digits) if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) => {
                digits.parse().ok().filter(|p| (1..=max).contains(p))?
            }
            Some(_) => return None,
        };
        Some(Self { ip, prefix })
    }

    fn contains(&self, ip: IpAddr) -> bool {
        match (self.ip, ip) {
            (IpAddr::V4(net), IpAddr::V4(ip)) => {
                let mask = u32::MAX
                    .checked_shl(32 - u32::from(self.prefix))
                    .unwrap_or(0);
                u32::from(net) & mask == u32::from(ip) & mask
            }
            (IpAddr::V6(net), IpAddr::V6(ip)) => {
                let mask = u128::MAX
                    .checked_shl(128 - u32::from(self.prefix))
                    .unwrap_or(0);
                u128::from(net) & mask == u128::from(ip) & mask
            }
            // Different families never match: a mapped candidate was made
            // IPv4 above, and mapped subnets are not modelled.
            _ => false,
        }
    }
}

/// `forwarded(req)`: the peer, then the `X-Forwarded-For` entries from the
/// right. Several header lines are one, joined with `, `, as Node joins them.
fn forwarded(peer: &str, headers: &HeaderMap) -> Option<Vec<String>> {
    let mut lines = Vec::new();
    for value in headers.get_all("x-forwarded-for") {
        lines.push(value.to_str().ok()?);
    }
    let header = lines.join(", ");
    let mut addrs = vec![peer.to_owned()];
    if header.is_empty() {
        return Some(addrs);
    }
    if !header.contains(',') {
        // `header.trim()`: JavaScript's, which also takes these.
        let remote = header.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
        if !remote.is_empty() {
            addrs.push(remote.to_owned());
        }
        return Some(addrs);
    }
    // `parse`: entries between commas, without the spaces and tabs around
    // them; an empty one is skipped.
    let bytes = header.as_bytes();
    let (mut start, mut end) = (bytes.len(), bytes.len());
    for i in (0..bytes.len()).rev() {
        match bytes[i] {
            b' ' | b'\t' => {
                if start == end {
                    start = i;
                    end = i;
                }
            }
            b',' => {
                if start != end {
                    addrs.push(header[start..end].to_owned());
                }
                start = i;
                end = i;
            }
            _ => start = i,
        }
    }
    if start != end {
        addrs.push(header[start..end].to_owned());
    }
    Some(addrs)
}

/// `request.ip`. `None`: this side cannot be sure, the original answers.
pub fn client_ip(peer: IpAddr, headers: &HeaderMap, trust: &TrustProxy) -> Option<String> {
    let peer = node_address(peer);
    if *trust == TrustProxy::Nobody {
        // `buildRegularRequest`: the socket, whatever the header says.
        return Some(peer);
    }
    let mut addrs = forwarded(&peer, headers)?;
    // `alladdrs`: stop at the first address that is not a trusted hop.
    let mut i = 0;
    while i + 1 < addrs.len() {
        if !trust.trusts(&addrs[i])? {
            addrs.truncate(i + 1);
        }
        i += 1;
    }
    addrs.pop()
}

/// `socket.remoteAddress` as Node writes it.
fn node_address(peer: IpAddr) -> String {
    match peer {
        IpAddr::V4(v4) => v4.to_string(),
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => format!("::ffff:{v4}"),
            None => v6.to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    fn ip(peer: &str, xff: &[&str], trust: &str) -> Option<String> {
        let mut headers = HeaderMap::new();
        for line in xff {
            headers.append(
                "x-forwarded-for",
                HeaderValue::from_str(line).expect("a header"),
            );
        }
        let trust = TrustProxy::parse(trust).expect("a TRUST_PROXY the original starts with");
        client_ip(peer.parse().expect("a peer"), &headers, &trust)
    }

    /// Each expected value is what the original answers for the same socket
    /// and header: computed with `fastify/lib/request.js`'s own steps
    /// (`proxyAddr.all(req, proxyAddr.compile(hops))`, last entry) under
    /// backend/node_modules. See the command in the test's last comment.
    #[test]
    fn agrees_with_fastify() {
        let lo = "loopback";
        assert_eq!(ip("127.0.0.1", &[], lo).as_deref(), Some("127.0.0.1"));
        assert_eq!(
            ip("127.0.0.1", &["203.0.113.9"], lo).as_deref(),
            Some("203.0.113.9")
        );
        assert_eq!(
            ip("127.0.0.1", &["198.51.100.1, 203.0.113.9"], lo).as_deref(),
            Some("203.0.113.9"),
            "the entry the trusted hop wrote, not the one the client claimed"
        );
        assert_eq!(
            ip("127.0.0.1", &["198.51.100.1 ,\t127.0.0.2"], lo).as_deref(),
            Some("198.51.100.1"),
            "a trusted hop in the chain is walked past"
        );
        assert_eq!(
            ip("127.0.0.1", &["127.0.0.3, 127.0.0.2"], lo).as_deref(),
            Some("127.0.0.3"),
            "all trusted: the leftmost"
        );
        assert_eq!(
            ip("203.0.113.5", &["198.51.100.1"], lo).as_deref(),
            Some("203.0.113.5"),
            "an untrusted peer's header is not believed"
        );
        assert_eq!(
            ip("127.0.0.1", &["198.51.100.1", "203.0.113.9"], lo).as_deref(),
            Some("203.0.113.9"),
            "two header lines are one list"
        );
        assert_eq!(
            ip("127.0.0.1", &["  203.0.113.9  "], lo).as_deref(),
            Some("203.0.113.9")
        );
        assert_eq!(
            ip("127.0.0.1", &["not-an-address"], lo).as_deref(),
            Some("not-an-address"),
            "the last entry is taken as written"
        );
        assert_eq!(
            ip("127.0.0.1", &["nope, , never,"], lo).as_deref(),
            Some("never"),
            "empty entries are skipped, and a word is not a hop"
        );
        assert_eq!(
            ip("::1", &["2001:db8::1"], lo).as_deref(),
            Some("2001:db8::1")
        );
        assert_eq!(
            ip("::ffff:127.0.0.1", &["203.0.113.9"], lo).as_deref(),
            Some("203.0.113.9"),
            "a mapped loopback peer is the loopback"
        );
        assert_eq!(
            ip(
                "10.1.2.3",
                &["203.0.113.9, 192.168.0.7"],
                "loopback, uniquelocal"
            )
            .as_deref(),
            Some("203.0.113.9")
        );
        assert_eq!(
            ip("10.1.2.3", &["203.0.113.9"], "10.0.0.0/8").as_deref(),
            Some("203.0.113.9")
        );
        assert_eq!(
            ip("11.1.2.3", &["203.0.113.9"], "10.0.0.0/8").as_deref(),
            Some("11.1.2.3")
        );
        assert_eq!(
            ip("127.0.0.1", &["203.0.113.9"], "none").as_deref(),
            Some("127.0.0.1")
        );
        // cd backend && node -e 'const p=require(process.argv[1]);
        //   console.log(p.all({headers:{"x-forwarded-for":"198.51.100.1 ,\t127.0.0.2"},
        //     socket:{remoteAddress:"127.0.0.1"}},p.compile(["loopback"])).pop())' \
        //   "$(realpath "$(find node_modules/.pnpm -path '*@fastify/proxy-addr/index.js' | head -1)")"
    }

    #[test]
    fn says_so_when_it_cannot_be_sure() {
        // `ipaddr.js` reads `127.1` as 127.0.0.1 and would walk past it.
        assert_eq!(ip("127.0.0.1", &["203.0.113.9, 127.1"], "loopback"), None);
        // `b` is not an address, but it is spelled with what one is made of.
        assert_eq!(ip("127.0.0.1", &["a, , b,"], "loopback"), None);
        // A netmask is a subnet to proxy-addr; not modelled here.
        assert_eq!(
            ip("127.0.0.1", &["203.0.113.9"], "10.0.0.0/255.0.0.0"),
            None
        );
        assert_eq!(
            TrustProxy::parse("10.0.0.0/255.0.0.0"),
            Ok(TrustProxy::Unmodelled)
        );
    }

    #[test]
    fn refuses_what_the_original_refuses() {
        assert!(TrustProxy::parse("true").is_err());
        assert!(TrustProxy::parse("1").is_err());
        assert!(TrustProxy::parse("hops:2").is_err());
        assert_eq!(TrustProxy::parse(" Off "), Ok(TrustProxy::Nobody));
        assert_eq!(TrustProxy::parse(" , "), Ok(TrustProxy::Nobody));
    }
}
