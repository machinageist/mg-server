// Author:      machinageist
// Date:        2026-04
// Description: Rate limiting middleware using a token bucket algorithm.
//              build_limiter() constructs a governor RateLimiter allowing
//              60 requests per minute. rate_limit() consumes one token per
//              request and returns 429 Too Many Requests when the bucket empties.
//              Each trusted Cloudflare client address gets an independent
//              bucket. SharedRateLimiter wraps the keyed limiter in Arc.
//
// Notes:       Token bucket — bucket holds 60 tokens, replenishes 1/sec.
//              Allows short bursts up to 60 before throttling begins.
//              Forwarded addresses are accepted only from the configured proxy
//              peer. The proxy must overwrite the header with trusted metadata.

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use axum::middleware::Next;
use axum::response::Response;
use governor::{DefaultKeyedRateLimiter, Quota, RateLimiter};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::num::NonZeroU32;
use std::sync::Arc;

// -----------------------------------------------------------------------
// Shared type alias — Arc allows cheap clone into each async task
// -----------------------------------------------------------------------

pub type SharedRateLimiter = Arc<DefaultKeyedRateLimiter<IpAddr>>;

// -----------------------------------------------------------------------
// Limiter construction — called once at startup
// -----------------------------------------------------------------------

// Build token bucket allowing 60 requests per minute
pub fn build_limiter() -> SharedRateLimiter {
    // 60 requests per minute = replenish 1 token per second
    let quota = Quota::per_minute(NonZeroU32::new(60).unwrap());
    Arc::new(RateLimiter::keyed(quota))
}

// -----------------------------------------------------------------------
// Middleware function — check bucket before passing request to handler
// -----------------------------------------------------------------------

// Consume one token or return 429 if bucket is empty
pub async fn rate_limit(
    limiter: SharedRateLimiter,
    trusted_proxy: Option<IpAddr>,
    request: Request<Body>,
    next: Next,
) -> Response<Body> {
    let client = client_ip(&request, trusted_proxy);

    match limiter.check_key(&client) {
        // Token available — pass request through to next middleware or handler
        Ok(_) => next.run(request).await,
        // Bucket empty — return 429 without reaching any handler
        Err(_) => {
            tracing::warn!(client = %client, "rate limit exceeded");
            Response::builder()
                .status(StatusCode::TOO_MANY_REQUESTS)
                .body(Body::from("too many requests"))
                .unwrap()
        }
    }
}

fn client_ip(request: &Request<Body>, trusted_proxy: Option<IpAddr>) -> IpAddr {
    let Some(ConnectInfo(peer)) = request.extensions().get::<ConnectInfo<SocketAddr>>() else {
        return IpAddr::V4(Ipv4Addr::UNSPECIFIED);
    };
    let peer_ip = peer.ip().to_canonical();
    if trusted_proxy == Some(peer_ip) {
        let mut values = request.headers().get_all("cf-connecting-ip").iter();
        if let (Some(value), None) = (values.next(), values.next())
            && let Ok(value) = value.to_str()
            && let Ok(client) = value.parse::<IpAddr>()
        {
            return client.to_canonical();
        }
    }
    peer_ip
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::Router;
    use axum::middleware;
    use axum::routing::get;
    use tower::ServiceExt;

    async fn request(app: Router, address: &str) -> StatusCode {
        app.oneshot(
            Request::get("/")
                .extension(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 12345))))
                .header("cf-connecting-ip", address)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
        .status()
    }

    #[tokio::test]
    async fn one_client_cannot_spend_another_clients_quota() {
        let limiter = build_limiter();
        let app = Router::new()
            .route("/", get(|| async { "ok" }))
            .layer(middleware::from_fn(move |req, next| {
                let limiter = limiter.clone();
                async move { rate_limit(limiter, Some(Ipv4Addr::LOCALHOST.into()), req, next).await }
            }));

        for _ in 0..60 {
            assert_eq!(request(app.clone(), "198.51.100.10").await, StatusCode::OK);
        }
        assert_eq!(
            request(app.clone(), "198.51.100.10").await,
            StatusCode::TOO_MANY_REQUESTS
        );
        assert_eq!(
            request(app, "203.0.113.20").await,
            StatusCode::OK,
            "a different client must have an independent bucket"
        );
    }

    #[test]
    fn only_the_configured_peer_can_supply_one_forwarded_address() {
        let peer = SocketAddr::from(([127, 0, 0, 1], 12345));
        let proxy = Some(peer.ip());
        let mut request = Request::get("/")
            .extension(ConnectInfo(peer))
            .header("cf-connecting-ip", "198.51.100.10")
            .body(Body::empty())
            .unwrap();
        assert_eq!(client_ip(&request, None), peer.ip());
        assert_eq!(
            client_ip(&request, proxy),
            "198.51.100.10".parse::<IpAddr>().unwrap()
        );
        request
            .headers_mut()
            .append("cf-connecting-ip", "203.0.113.20".parse().unwrap());
        assert_eq!(client_ip(&request, proxy), peer.ip());
    }
}
