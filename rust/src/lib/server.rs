#![cfg_attr(rustfmt, rustfmt_skip)]

use salvo::{
    Listener, Service,
    catcher::Catcher,
    conn::{
        TcpListener,
        rustls::{Keycert, RustlsConfig},
    },
    server::{Server, ServerHandle},
};
use tokio::signal::{
    self,
    unix::{self, SignalKind},
};
use tracing::info;

use crate::{env::Env, error::AppError, middleware, router};

type ServerResult = Result<(), AppError>;

/// Create http request service.
fn create_service(env: &'static Env) -> Service {
    Service::new(router::new(env))
        .catcher(Catcher::default()
            .hoop(middleware::handle_cors())
        )
}

/// Set development HTTP/1.1 server.
pub async fn set_http_server(env: &'static Env, host: &str) -> ServerResult {
    let acceptor = TcpListener::new(host.to_owned())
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
pub async fn set_https_server(env: &'static Env, host: &str, tls_cert: &str, tls_key: &str) -> ServerResult {
    let tls_config = RustlsConfig::new(
        Keycert::new()
            .cert_from_path(tls_cert)?
            .key_from_path(tls_key)?
    );
    let acceptor = TcpListener::new(host.to_owned())
        .rustls(tls_config)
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
        unix::signal(SignalKind::terminate())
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
    async fn tls_cert_err() {
        let env = Env::get_env();
        let host = format!("{}:{}", &env.dev_server_host, &env.server_port);
        let tls_cert = "/etc/letsencrypt/fullchain.pem";
        let result = set_https_server(env, &host, tls_cert, &env.tls_key).await;
        assert!(matches!(result, Err(_)));
    }

    #[tokio::test]
    async fn tls_key_err() {
        let env = Env::get_env();
        let host = format!("{}:{}", &env.dev_server_host, &env.server_port);
        let tls_key = "/etc/letsencrypt/privkey.pem";
        let result = set_https_server(env, &host, &env.tls_cert, tls_key).await;
        assert!(matches!(result, Err(_)));
    }
}
