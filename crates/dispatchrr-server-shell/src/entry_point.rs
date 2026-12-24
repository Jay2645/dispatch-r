//! Browsers reach the server over the local network with plain http. This
//! module checks each request before the server answers it. The module refuses
//! a request that comes from the internet, from a proxy, or from a page on
//! another website.
//!
//! See "Entry points" in decision record 0004.
//!
//! [tower-http](https://github.com/tower-rs/tower-http) can refuse requests
//! from other websites, but it accepts every GET request.
//! [tower-sec-fetch](https://docs.rs/tower-sec-fetch) checks GET requests too,
//! but it reads only the `Sec-Fetch` headers. Browsers do not send those
//! headers to another computer over plain http.

use std::error::Error;
use std::fmt;
use std::net::IpAddr;

use http::header::{HOST, HeaderMap, HeaderName, HeaderValue, ORIGIN};
use http::request::Parts;
use http::uri::Authority;
use ipnet::IpNet;

/// The settings for reaching the server with plain http.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlainHttp {
    /// The names and IP addresses that people type to reach this server. Leave
    /// out the port.
    pub own_addresses: Vec<String>,
    /// Other networks that count as local. For example, add your VPN here, or
    /// the public IPv6 addresses that your home uses.
    pub local_networks: Vec<IpNet>,
}

/// The reason a request was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The request came from an address outside the local network.
    NotLocal(IpAddr),
    /// A proxy added this header to the request.
    FromProxy(HeaderName),
    /// The request was sent to a name or an address that is not in
    /// [`PlainHttp::own_addresses`].
    NotOurAddress,
    /// A page from another website sent the request.
    FromAnotherSite,
}

impl PlainHttp {
    /// Checks a request before the server answers it. `source` is the address
    /// at the other end of the connection.
    ///
    /// # Errors
    ///
    /// Returns a [`Refusal`] if the server must not answer the request.
    pub fn check(&self, source: IpAddr, request: &Parts) -> Result<(), Refusal> {
        if !self.is_local(source) {
            return Err(Refusal::NotLocal(source));
        }

        if let Some(header) = proxy_header(&request.headers) {
            return Err(Refusal::FromProxy(header.clone()));
        }

        let host = host(request).ok_or(Refusal::NotOurAddress)?;

        let mut own_addresses = self.own_addresses.iter();

        if !own_addresses.any(|own| same_host(own, host.host())) {
            return Err(Refusal::NotOurAddress);
        }

        if is_from_another_site(&request.headers, &host) {
            return Err(Refusal::FromAnotherSite);
        }

        Ok(())
    }

    fn is_local(&self, source: IpAddr) -> bool {
        // Some systems report an IPv4 address in IPv6 form.
        let source = source.to_canonical();

        let is_local = match source {
            IpAddr::V4(address) => {
                address.is_private() || address.is_loopback() || address.is_link_local()
            }
            IpAddr::V6(address) => {
                address.is_unique_local()
                    || address.is_loopback()
                    || address.is_unicast_link_local()
            }
        };

        is_local
            || self
                .local_networks
                .iter()
                .any(|network| network.contains(&source))
    }
}

// The same IPv6 address can be written in several ways, such as `::1` and
// `0:0::1`. Parsing gives the same value for each of them.
fn same_host(own: &str, host: &str) -> bool {
    // An IPv6 address has brackets around it in a web address.
    let address = |text: &str| text.trim_matches(['[', ']']).parse::<IpAddr>();

    match (address(own), address(host)) {
        (Ok(own), Ok(host)) => own == host,
        _ => own.eq_ignore_ascii_case(host),
    }
}

fn proxy_header(headers: &HeaderMap) -> Option<&HeaderName> {
    headers.keys().find(|header| {
        let name = header.as_str();
        name.contains("forwarded")
            || name.contains("client-ip")
            || matches!(name, "via" | "x-real-ip" | "cf-connecting-ip")
    })
}

// Returns `None` unless the request names exactly one host.
fn host(request: &Parts) -> Option<Authority> {
    let mut hosts = request.headers.get_all(HOST).iter();
    let host = Authority::try_from(hosts.next()?.as_bytes()).ok()?;
    let has_another = hosts.next().is_some();
    let is_other_host = |authority: &Authority| *authority != host;

    if has_another || request.uri.authority().is_some_and(is_other_host) {
        return None;
    }

    Some(host)
}

// The browser sets `Origin` and `Sec-Fetch-Site` itself, and a page cannot
// change them. A page on another website can ask for a picture, a script, or a
// frame from this server. Over plain http, the browser sends neither header
// with that request. To the server, the request looks like one from its own
// pages, and the server answers it. `keep_to_own_pages` adds headers to that
// answer, and the browser then blocks the picture, script, or frame. If the
// address of the server starts with `http://localhost`, browsers do send
// `Sec-Fetch-Site`.
fn is_from_another_site(headers: &HeaderMap, host: &Authority) -> bool {
    let own_origin = format!("http://{host}");
    let is_other_origin = |origin: &HeaderValue| {
        !origin
            .as_bytes()
            .eq_ignore_ascii_case(own_origin.as_bytes())
    };

    if headers.get_all(ORIGIN).iter().any(is_other_origin) {
        return true;
    }

    let is_same_site = headers
        .get("sec-fetch-site")
        .is_none_or(|site| site == "same-origin" || site == "none");
    // People can follow a link from another website to Dispatch-R.
    let is_link = headers
        .get("sec-fetch-dest")
        .is_some_and(|destination| destination == "document");
    !is_same_site && !is_link
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotLocal(source) => write!(f, "{source} is not on the local network"),
            Self::FromProxy(header) => write!(f, "a proxy added the header {header}"),
            Self::NotOurAddress => {
                write!(
                    f,
                    "the browser asked for an address that is not in the server's settings"
                )
            }
            Self::FromAnotherSite => write!(f, "a page from another website sent the request"),
        }
    }
}

impl Error for Refusal {}
