#[cfg(feature = "bundle-ui")]
use axum::{
    body::Body,
    extract::Request,
    http::{header, HeaderValue, Method, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
#[cfg(feature = "bundle-ui")]
use rust_embed::RustEmbed;

#[cfg(feature = "bundle-ui")]
#[derive(RustEmbed)]
#[folder = "../../web/dist"]
pub struct WebAssets;

#[cfg(feature = "bundle-ui")]
pub async fn bundled_index_handler(req: Request) -> Response {
    serve_bundled_file(&req, "index.html")
}

#[cfg(feature = "bundle-ui")]
pub async fn bundled_fallback_handler(req: Request) -> Response {
    let path = req.uri().path().trim_start_matches('/');

    // If this is a POST, PUT, DELETE, PATCH or non-GET/HEAD request, it's an API call, not SPA navigation
    if req.method() != Method::GET && req.method() != Method::HEAD {
        return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "error": format!("Route not found: {} /{}", req.method(), path)
            })),
        )
            .into_response();
    }

    // Do not intercept API routes with HTML or SPA fallbacks
    if path.starts_with("v1/")
        || path.starts_with("api/")
        || path.starts_with("auth/")
        || path.starts_with("graphql")
        || path == "health"
        || path.contains("/v1/")
        || path.contains("/auth/")
        || path.contains("/graphql")
    {
        return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "Endpoint not found" })),
        )
            .into_response();
    }

    // If client specifically requested JSON, return JSON 404, never index.html
    if let Some(accept) = req.headers().get(header::ACCEPT) {
        if let Ok(accept_str) = accept.to_str() {
            if accept_str.contains("application/json") && !accept_str.contains("text/html") {
                return (
                    StatusCode::NOT_FOUND,
                    Json(serde_json::json!({ "error": "Endpoint not found" })),
                )
                    .into_response();
            }
        }
    }

    // Attempt to serve exact static asset
    if !path.is_empty() && WebAssets::get(path).is_some() {
        return serve_bundled_file(&req, path);
    }

    // If path has a file extension or is within assets/, it's a missing asset -> return 404
    if path.starts_with("assets/") || path.contains('.') {
        return (StatusCode::NOT_FOUND, "Asset not found").into_response();
    }

    // Otherwise, SPA client-side route -> serve index.html (GET/HEAD only)
    serve_bundled_file(&req, "index.html")
}

#[cfg(feature = "bundle-ui")]
fn serve_bundled_file(req: &Request, path: &str) -> Response {
    if req.method() != Method::GET && req.method() != Method::HEAD {
        return (StatusCode::METHOD_NOT_ALLOWED, "Method Not Allowed").into_response();
    }

    let Some(file) = WebAssets::get(path) else {
        return (StatusCode::NOT_FOUND, "Not Found").into_response();
    };

    let etag = format!("\"{}\"", hex::encode(file.metadata.sha256_hash()));

    if let Some(if_none_match) = req.headers().get(header::IF_NONE_MATCH) {
        if if_none_match.to_str().map(|v| v == etag).unwrap_or(false) {
            let mut res = StatusCode::NOT_MODIFIED.into_response();
            if let Ok(etag_val) = HeaderValue::from_str(&etag) {
                res.headers_mut().insert(header::ETAG, etag_val);
            }
            res.headers_mut().insert(
                header::CACHE_CONTROL,
                HeaderValue::from_static(if path.starts_with("assets/") {
                    "public, max-age=31536000, immutable"
                } else {
                    "no-cache"
                }),
            );
            return res;
        }
    }

    let guessed_mime = mime_guess::from_path(path).first_or_octet_stream();
    let mime_type = match path {
        p if p.ends_with(".html") => "text/html; charset=utf-8",
        p if p.ends_with(".js") => "application/javascript; charset=utf-8",
        p if p.ends_with(".css") => "text/css; charset=utf-8",
        p if p.ends_with(".webmanifest") => "application/manifest+json; charset=utf-8",
        p if p.ends_with(".json") => "application/json; charset=utf-8",
        p if p.ends_with(".svg") => "image/svg+xml",
        p if p.ends_with(".png") => "image/png",
        p if p.ends_with(".ico") => "image/x-icon",
        _ => guessed_mime.as_ref(),
    };

    let cache_control = if path.starts_with("assets/") {
        "public, max-age=31536000, immutable"
    } else if path == "index.html" || path == "sw.js" {
        "no-cache"
    } else {
        "public, max-age=3600"
    };

    let body = if req.method() == Method::HEAD {
        Body::empty()
    } else {
        Body::from(file.data)
    };

    let mut res = Response::new(body);
    *res.status_mut() = StatusCode::OK;
    if let Ok(mime_val) = HeaderValue::from_str(mime_type) {
        res.headers_mut().insert(header::CONTENT_TYPE, mime_val);
    }
    if let Ok(cc_val) = HeaderValue::from_str(cache_control) {
        res.headers_mut().insert(header::CACHE_CONTROL, cc_val);
    }
    if let Ok(etag_val) = HeaderValue::from_str(&etag) {
        res.headers_mut().insert(header::ETAG, etag_val);
    }

    res
}
