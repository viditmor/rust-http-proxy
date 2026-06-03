/// Runtime configuration for the proxy server.
#[derive(Debug, Clone)]
pub struct Config {
    /// Socket address to bind and listen on (e.g. "127.0.0.1:8080")
    pub listen_addr: String,

    /// Full upstream URL to forward requests to (e.g. "http://127.0.0.1:3000")
    pub upstream_addr: String,
}
