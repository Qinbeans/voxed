//! Who may talk to the server.
//!
//! Only programs that were given the token. Web pages are refused before that, because a
//! browser can be made to send requests here: it says where the page is from in `Origin`,
//! and a page that points its own domain at this machine shows in `Host`.

use std::convert::Infallible;
use std::net::SocketAddr;

use http_body_util::{BodyExt as _, Full, combinators::BoxBody};
use hyper::body::Bytes;
use hyper::header::{AUTHORIZATION, CONTENT_TYPE, HOST, HeaderName, ORIGIN};
use hyper::{Request, Response, StatusCode};

use super::{PATH, Token, localhost};

pub struct Guard {
    hosts: [String; 2],
    token: Token,
}

/// Never says anything about the token.
#[derive(Debug, PartialEq, Eq)]
pub struct Refusal(StatusCode, &'static str);

impl Guard {
    pub fn new(address: SocketAddr, token: Token) -> Self {
        Self {
            hosts: [address.to_string(), localhost(address)],
            token,
        }
    }

    pub fn check<B>(&self, request: &Request<B>) -> Result<(), Refusal> {
        // More than one of a header is as good as none.
        let only = |name: HeaderName| {
            let mut values = request.headers().get_all(name).iter();
            let first = values.next()?.to_str().ok()?;
            values.next().is_none().then_some(first)
        };
        let host = only(HOST).unwrap_or_default();
        if !self
            .hosts
            .iter()
            .any(|ours| ours.eq_ignore_ascii_case(host))
        {
            return Err(Refusal(
                StatusCode::FORBIDDEN,
                "Host must be the address shown in VoxEd",
            ));
        }
        if request.headers().contains_key(ORIGIN) {
            return Err(Refusal(
                StatusCode::FORBIDDEN,
                "web pages may not use VoxEd: Origin must not be sent",
            ));
        }
        let given = only(AUTHORIZATION).and_then(|value| value.split_once(' '));
        let given = given.filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"));
        if !given.is_some_and(|(_, token)| self.token.is(token)) {
            return Err(Refusal(
                StatusCode::UNAUTHORIZED,
                "the token is missing or wrong: copy the agent settings from VoxEd's window \
                 again",
            ));
        }
        if request.uri().path() != PATH {
            return Err(Refusal(StatusCode::NOT_FOUND, "the server is at /mcp"));
        }
        Ok(())
    }
}

impl Refusal {
    pub fn response(&self) -> Response<BoxBody<Bytes, Infallible>> {
        let mut response = Response::new(Full::from(self.1).boxed());
        *response.status_mut() = self.0;
        let plain = hyper::header::HeaderValue::from_static("text/plain; charset=utf-8");
        response.headers_mut().insert(CONTENT_TYPE, plain);
        response
    }
}
