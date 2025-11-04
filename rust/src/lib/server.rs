#![cfg_attr(rustfmt, rustfmt_skip)]

use salvo::{
    Listener, Service,
    catch_panic::CatchPanic,
    conn::{
        TcpListener,
        rustls::{Keycert, RustlsConfig},
    },
    logging::Logger,
    server::{Server, ServerHandle},
};
use tokio::signal::{self, unix};
use tracing::info;

use crate::{env::Env, error::AppError, middleware, router, types::AppResult};

/// Create http request service.
fn create_service(env: &'static Env) -> Service {
    Service::new(router::new(env))
        .hoop(CatchPanic::new())
        .hoop(Logger::new())
        .hoop(middleware::handle_cors())
        .hoop(middleware::handle_response_header)
}

/// Set development HTTP/1.1 server.
pub async fn set_http_server(env: &'static Env) -> AppResult {
    let host = format!("{}:{}", &env.dev_server_host, &env.server_port);
    let acceptor = TcpListener::new(host)
        .bind()
        .await;
    let server = Server::new(acceptor);
    tokio::spawn(listen_shutdown_signal(server.handle()));
    server
        .serve(create_service(env))
        .await;
    Ok(())
}

/// Set production HTTPS/1.1 server.
pub async fn set_https_server(env: &'static Env, cert: &str, key: &str) -> AppResult {
    let host = format!("{}:{}", &env.prod_server_host, &env.server_port);
    let config = RustlsConfig::new(
        Keycert::new()
            .cert_from_path(cert).map_err(|err| Box::new(AppError::ServerTls(err)))?
            .key_from_path(key).map_err(|err| Box::new(AppError::ServerTls(err)))?
    );
    let acceptor = TcpListener::new(host)
        .rustls(config)
        .bind()
        .await;
    let server = Server::new(acceptor);
    tokio::spawn(listen_shutdown_signal(server.handle()));
    server
        .serve(create_service(env))
        .await;
    Ok(())
}

/// Listen for shutdown signal.
async fn listen_shutdown_signal(handle: ServerHandle) {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        unix::signal(unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(windows)]
    let terminate = async {
        signal::windows::ctrl_c()
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    tokio::select! {
        _ = ctrl_c => info!("ctrl_c signal received"),
        _ = terminate => info!("terminate signal received"),
    };

    handle.stop_graceful(None);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn cert_err() {
        let env = Env::get_env();
        let cert = String::from("/etc/letsencrypt/fullchain.pem");
        let result = set_https_server(env, &cert, &env.key).await;
        assert!(matches!(result, Err(_)));
    }

    #[tokio::test]
    async fn key_err() {
        let env = Env::get_env();
        let key = String::from("/etc/letsencrypt/privkey.pem");
        let result = set_https_server(env, &env.cert, &key).await;
        assert!(matches!(result, Err(_)));
    }
}
