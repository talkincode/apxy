use clap::Parser;
use http_body_util::{BodyExt, Full};
use hyper::body::{Bytes, Incoming};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use std::net::SocketAddr;
use tokio::net::TcpListener;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Port to listen on
    #[arg(short, long, default_value = "8080")]
    port: u16,

    /// Target URL to proxy to
    #[arg(short, long)]
    target: String,

    /// Authentication token (can be passed via URL param 'token' or header 'X-Auth-Token')
    #[arg(short, long)]
    auth_token: Option<String>,
}

type BoxBody = http_body_util::combinators::BoxBody<Bytes, hyper::Error>;

fn full<T: Into<Bytes>>(chunk: T) -> BoxBody {
    Full::new(chunk.into())
        .map_err(|never| match never {})
        .boxed()
}

async fn handle_request(
    req: Request<Incoming>,
    target: String,
    auth_token: Option<String>,
) -> Result<Response<BoxBody>, hyper::Error> {
    // Check authentication if token is set
    if let Some(expected_token) = &auth_token {
        let mut authenticated = false;

        // Check URL parameter
        if let Some(query) = req.uri().query() {
            for pair in query.split('&') {
                if let Some((key, value)) = pair.split_once('=') {
                    if key == "token" && value == expected_token {
                        authenticated = true;
                        break;
                    }
                }
            }
        }

        // Check header
        if !authenticated {
            if let Some(header_token) = req.headers().get("x-auth-token") {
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

    let addr: SocketAddr = ([0, 0, 0, 0], args.port).into();
    let listener = TcpListener::bind(addr).await?;

    println!("🚀 apxy listening on http://{}", addr);
    println!("📡 Proxying to: {}", args.target);
    if args.auth_token.is_some() {
        println!("🔒 Authentication: enabled");
    } else {
        println!("⚠️  Authentication: disabled");
    }

    loop {
        let (stream, _) = listener.accept().await?;
        let io = TokioIo::new(stream);
        let target = args.target.clone();
        let auth_token = args.auth_token.clone();

        tokio::spawn(async move {
            if let Err(err) = http1::Builder::new()
                .serve_connection(
                    io,
                    service_fn(move |req| {
                        let target = target.clone();
                        let auth_token = auth_token.clone();
                        handle_request(req, target, auth_token)
                    }),
                )
                .await
            {
                eprintln!("Error serving connection: {:?}", err);
            }
        });
    }
}
