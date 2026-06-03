use http::Uri;

/// Resolves the upstream URI for a given incoming request URI.
///
/// Currently implements a simple pass-through: the path and query string
/// from the client request are appended to the configured upstream base.
///
/// Example:
///   upstream_base = "http://127.0.0.1:3000"
///   incoming      = "/api/users?page=2"
///   resolved      = "http://127.0.0.1:3000/api/users?page=2"
pub fn resolve_upstream(upstream_base: &str, incoming_uri: &Uri) -> anyhow::Result<Uri> {
    let path_and_query = incoming_uri
        .path_and_query()
        .map(|pq| pq.as_str())
        .unwrap_or("/");

    // Strip trailing slash from base to avoid double slashes
    let base = upstream_base.trim_end_matches('/');
    let full = format!("{}{}", base, path_and_query);

    full.parse::<Uri>().map_err(|e| anyhow::anyhow!("Failed to build upstream URI: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_basic_path() {
        let uri: Uri = "/hello".parse().unwrap();
        let resolved = resolve_upstream("http://127.0.0.1:3000", &uri).unwrap();
        assert_eq!(resolved.to_string(), "http://127.0.0.1:3000/hello");
    }

    #[test]
    fn test_resolve_with_query() {
        let uri: Uri = "/search?q=rust".parse().unwrap();
        let resolved = resolve_upstream("http://127.0.0.1:3000", &uri).unwrap();
        assert_eq!(resolved.to_string(), "http://127.0.0.1:3000/search?q=rust");
    }

    #[test]
    fn test_resolve_root() {
        let uri: Uri = "/".parse().unwrap();
        let resolved = resolve_upstream("http://127.0.0.1:3000", &uri).unwrap();
        assert_eq!(resolved.to_string(), "http://127.0.0.1:3000/");
    }
}
