use std::net::SocketAddr;

use anyhow::Result;
use bytes::Bytes;
use http::{HeaderMap, HeaderValue, Method, Request, Response, StatusCode};
use http_body_util::{combinators::BoxBody, BodyExt, Empty, Full};
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::client::legacy::{Client, connect::HttpConnector};
use tokio::net::TcpListener;
use tracing::{debug, error, info, warn};

use crate::config::Config;
use crate::router::resolve_upstream;

type BoxError = Box<dyn std::error::Error + Send + Sync>;

/// The proxy server — binds to a local port and forwards HTTP/1.1 traffic
/// to a configured upstream.
pub struct ProxyServer {
    config: Config,
}

impl ProxyServer {
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// Bind the listener and start accepting connections.
    pub async fn run(self) -> Result<()> {
        let addr: SocketAddr = self.config.listen_addr.parse()?;
        let listener = TcpListener::bind(addr).await?;

        info!("Listening on http://{}", addr);

        let upstream = self.config.upstream_addr.clone();

        loop {
            let (stream, peer_addr) = listener.accept().await?;
            let upstream = upstream.clone();

            tokio::spawn(async move {
                debug!(%peer_addr, "Accepted connection");

                let service = service_fn(move |req| {
                    let upstream = upstream.clone();
                    handle_request(req, upstream)
                });

                if let Err(e) = http1::Builder::new()
                    .serve_connection(hyper_util::rt::TokioIo::new(stream), service)
                    .await
                {
                    warn!(%peer_addr, "Connection error: {}", e);
                }
            });
        }
    }
}

/// Process one HTTP request: forward it upstream and stream the response back.
async fn handle_request(
    req: Request<Incoming>,
    upstream_base: String,
) -> Result<Response<BoxBody<Bytes, BoxError>>, hyper::Error> {
    let method = req.method().clone();
    let incoming_uri = req.uri().clone();

    info!("{} {}", method, incoming_uri);

    // Resolve the upstream URI by appending the incoming path+query
    let upstream_uri = match resolve_upstream(&upstream_base, &incoming_uri) {
        Ok(u) => u,
        Err(e) => {
            error!("Failed to resolve upstream URI: {}", e);
            return Ok(error_response(StatusCode::BAD_GATEWAY, "Bad Gateway"));
        }
    };

    // Build the forwarded request
    let mut upstream_req = Request::builder()
        .method(method.clone())
        .uri(upstream_uri.clone());

    // Forward headers, stripping hop-by-hop ones
    for (name, value) in req.headers() {
        if !is_hop_by_hop(name.as_str()) {
            upstream_req = upstream_req.header(name, value);
        }
    }

    // Inject X-Forwarded-For
    if let Some(peer) = req
        .extensions()
        .get::<SocketAddr>()
        .map(|a| a.to_string())
    {
        if let Ok(val) = HeaderValue::from_str(&peer) {
            upstream_req = upstream_req.header("x-forwarded-for", val);
        }
    }

    // Collect the incoming body
    let body_bytes = match req.into_body().collect().await {
        Ok(collected) => collected.to_bytes(),
        Err(e) => {
            error!("Failed to read request body: {}", e);
            return Ok(error_response(StatusCode::BAD_REQUEST, "Failed to read request body"));
        }
    };

    let outgoing_req = match upstream_req.body(Full::new(body_bytes)) {
        Ok(r) => r,
        Err(e) => {
            error!("Failed to build upstream request: {}", e);
            return Ok(error_response(StatusCode::INTERNAL_SERVER_ERROR, "Internal Error"));
        }
    };

    // Send to upstream
    let client: Client<HttpConnector, Full<Bytes>> = Client::builder(hyper_util::rt::TokioExecutor::new()).build_http();

    match client.request(outgoing_req).await {
        Ok(upstream_resp) => {
            let status = upstream_resp.status();
            debug!(%upstream_uri, %status, "Upstream responded");

            let mut builder = Response::builder().status(status);

            // Forward response headers, stripping hop-by-hop
            for (name, value) in upstream_resp.headers() {
                if !is_hop_by_hop(name.as_str()) {
                    builder = builder.header(name, value);
                }
            }

            let body = upstream_resp
                .into_body()
                .map_err(|e| Box::new(e) as BoxError)
                .boxed();

            Ok(builder.body(body).unwrap_or_else(|_| {
                error_response(StatusCode::INTERNAL_SERVER_ERROR, "Failed to build response")
            }))
        }
        Err(e) => {
            error!("Upstream request failed: {}", e);
            Ok(error_response(StatusCode::BAD_GATEWAY, "Upstream Unavailable"))
        }
    }
}

/// Returns true if the header is a hop-by-hop header that should NOT be forwarded.
///
/// Hop-by-hop headers are connection-specific and must be stripped before forwarding
/// (per RFC 7230 §6.1). Passing them through corrupts the connection state.
fn is_hop_by_hop(name: &str) -> bool {
    matches!(
        name.to_lowercase().as_str(),
        "connection"
            | "keep-alive"
            | "proxy-authenticate"
            | "proxy-authorization"
            | "te"
            | "trailers"
            | "transfer-encoding"
            | "upgrade"
            | "proxy-connection"
    )
}

/// Build a simple text error response.
fn error_response(
    status: StatusCode,
    msg: &'static str,
) -> Response<BoxBody<Bytes, BoxError>> {
    Response::builder()
        .status(status)
        .header("content-type", "text/plain")
        .body(
            Full::new(Bytes::from(msg))
                .map_err(|e| Box::new(e) as BoxError)
                .boxed(),
        )
        .unwrap()
}
