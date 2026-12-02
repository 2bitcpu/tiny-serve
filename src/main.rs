use argh::FromArgs;
use hyper_util::rt::{TokioExecutor, TokioIo};
use hyper_util::server::conn::auto::Builder;
use hyper_util::service::TowerToHyperService;
use std::path::PathBuf;
use tokio::net::TcpListener;
use tower_http::compression::CompressionLayer;
use tower_http::services::ServeDir;
use tower_layer::Layer;

#[derive(FromArgs, Debug)]
/// option arguments
struct Args {
    #[argh(option, short = 'h', default = "String::from(\"0.0.0.0\")")]
    /// host
    host: String,

    #[argh(option, short = 'p', default = "3000")]
    /// port
    port: u16,

    #[argh(option, short = 'd', default = "PathBuf::from(\"html\")")]
    /// publish directory
    publish: PathBuf,

    #[argh(option, short = 'c', default = "true")]
    /// gzip compression
    compression: bool,
}

fn get_argh() -> Args {
    let raw_args: Vec<String> = std::env::args().collect();
    let program_name = &raw_args[0];

    let mut normalized_args = Vec::new();
    for arg in &raw_args[1..] {
        if arg.starts_with('-')
            && arg.contains('=')
            && let Some((k, v)) = arg.split_once('=')
        {
            normalized_args.push(k.to_string());
            normalized_args.push(v.to_string());
            continue;
        }
        normalized_args.push(arg.clone());
    }

    let arg_refs: Vec<&str> = normalized_args.iter().map(|s| s.as_str()).collect();
    Args::from_args(&[program_name], &arg_refs).unwrap_or_else(|early_exit| {
        println!("{}", early_exit.output);
        std::process::exit(match early_exit.status {
            Ok(()) => 0,
            Err(()) => 1,
        });
    })
}

async fn stop_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

#[tokio::main]
async fn main() {
    let args = get_argh();

    let listener = match TcpListener::bind(format!("{}:{}", args.host, args.port)).await {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("Failed to bind {}:{}: {}", args.host, args.port, error);
            return;
        }
    };
    println!("Listening on http://{}:{}", args.host, args.port);

    let serve_dir = ServeDir::new(args.publish);
    let service = CompressionLayer::new()
        .gzip(args.compression)
        .layer(serve_dir);

    let server = async {
        loop {
            let (stream, _) = match listener.accept().await {
                Ok(connection) => connection,
                Err(error) => {
                    eprintln!("Accept error: {:?}", error);
                    continue;
                }
            };

            let io = TokioIo::new(stream);
            let hyper_service = TowerToHyperService::new(service.clone());

            tokio::spawn(async move {
                if let Err(error) = Builder::new(TokioExecutor::new())
                    .serve_connection(io, hyper_service)
                    .await
                {
                    eprintln!("Error serving connection: {:?}", error);
                }
            });
        }
    };

    tokio::select! {
        _ = server => {}
        _ = stop_signal() => {
            println!("\nStopped.");
        }
    }
}
