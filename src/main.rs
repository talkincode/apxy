use clap::Parser;
use http_body_util::{BodyExt, Full};
use hyper::body::{Bytes, Incoming};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use std::net::SocketAddr;
use tokio::net::TcpListener;

#[derive(Parser, Debug, Clone)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Port to listen on
    #[arg(short, long, default_value = "8080")]
    port: u16,

    /// Target URL to proxy to (supports shorthand: port, :port, localhost:port, or full URL)
    #[arg(short, long)]
    target: String,

    /// Authentication token (can be passed via URL param or header)
    #[arg(short, long)]
    auth_token: Option<String>,

    /// URL parameter name for authentication token
    #[arg(long, default_value = "token")]
    auth_param: String,

    /// Header name for authentication token
    #[arg(long, default_value = "X-Auth-Token")]
    auth_header: String,
}

type BoxBody = http_body_util::combinators::BoxBody<Bytes, hyper::Error>;

fn full<T: Into<Bytes>>(chunk: T) -> BoxBody {
    Full::new(chunk.into())
        .map_err(|never| match never {})
        .boxed()
}

/// Normalize target URL from various shorthand formats
fn normalize_target(target: &str) -> String {
    let target = target.trim();
    
    // If it already starts with http:// or https://, return as is
    if target.starts_with("http://") || target.starts_with("https://") {
        return target.to_string();
    }
    
    // If it's just a port number (e.g., "3000")
    if target.parse::<u16>().is_ok() {
        return format!("http://localhost:{}", target);
    }
    
    // If it starts with : (e.g., ":3000")
    if target.starts_with(':') {
        return format!("http://localhost{}", target);
    }
    
    // If it's localhost:port or 127.0.0.1:port format (no protocol)
    if !target.contains("://") {
        return format!("http://{}", target);
    }
    
    // Default: assume it's meant to be http
    format!("http://{}", target)
}

async fn handle_request(
    req: Request<Incoming>,
    target: String,
    auth_token: Option<String>,
    auth_param: String,
    auth_header: String,
) -> Result<Response<BoxBody>, hyper::Error> {
    // Check authentication if token is set
    if let Some(expected_token) = &auth_token {
        let mut authenticated = false;

        // Check URL parameter
        if let Some(query) = req.uri().query() {
            for pair in query.split('&') {
                if let Some((key, value)) = pair.split_once('=') {
                    if key == auth_param && value == expected_token {
                        authenticated = true;
                        break;
                    }
                }
            }
        }

        // Check header
        if !authenticated {
            if let Some(header_token) = req.headers().get(auth_header.to_lowercase().as_str()) {
                if header_token.to_str().unwrap_or("") == expected_token {
                    authenticated = true;
                }
            }
        }

        if !authenticated {
            return Ok(Response::builder()
                .status(StatusCode::UNAUTHORIZED)
                .body(full("Unauthorized"))
                .unwrap());
        }
    }

    // Build target URL
    let path_and_query = req
        .uri()
        .path_and_query()
        .map(|pq| pq.as_str())
        .unwrap_or("/");
    
    let target_url = format!("{}{}", target.trim_end_matches('/'), path_and_query);

    // Create client request
    let client = hyper_util::client::legacy::Client::builder(hyper_util::rt::TokioExecutor::new())
        .build_http();

    let (parts, body) = req.into_parts();
    let body_bytes = body.collect().await?.to_bytes();

    let mut proxy_req = Request::builder()
        .method(parts.method)
        .uri(&target_url);

    // Copy headers
    for (key, value) in parts.headers.iter() {
        if key != "host" {
            proxy_req = proxy_req.header(key, value);
        }
    }

    let proxy_req = proxy_req.body(Full::new(body_bytes)).unwrap();

    // Send request to target
    match client.request(proxy_req).await {
        Ok(response) => {
            let (parts, body) = response.into_parts();
            let body_bytes = body.collect().await?.to_bytes();
            
            let mut builder = Response::builder().status(parts.status);
            for (key, value) in parts.headers.iter() {
                builder = builder.header(key, value);
            }
            
            Ok(builder.body(full(body_bytes)).unwrap())
        }
        Err(_) => Ok(Response::builder()
            .status(StatusCode::BAD_GATEWAY)
            .body(full("Bad Gateway"))
            .unwrap()),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    
    // Normalize target URL to support shorthand formats
    let target = normalize_target(&args.target);

    let addr: SocketAddr = ([0, 0, 0, 0], args.port).into();
    let listener = TcpListener::bind(addr).await?;

    println!("🚀 apxy listening on http://{}", addr);
    println!("📡 Proxying to: {}", target);
    if args.auth_token.is_some() {
        println!("🔒 Authentication: enabled");
        println!("   URL param: {}", args.auth_param);
        println!("   Header: {}", args.auth_header);
    } else {
        println!("⚠️  Authentication: disabled");
    }

    loop {
        let (stream, _) = listener.accept().await?;
        let io = TokioIo::new(stream);
        let target = target.clone();
        let auth_token = args.auth_token.clone();
        let auth_param = args.auth_param.clone();
        let auth_header = args.auth_header.clone();

        tokio::spawn(async move {
            if let Err(err) = http1::Builder::new()
                .serve_connection(
                    io,
                    service_fn(move |req| {
                        let target = target.clone();
                        let auth_token = auth_token.clone();
                        let auth_param = auth_param.clone();
                        let auth_header = auth_header.clone();
                        handle_request(req, target, auth_token, auth_param, auth_header)
                    }),
                )
                .await
            {
                eprintln!("Error serving connection: {:?}", err);
            }
        });
    }
}
