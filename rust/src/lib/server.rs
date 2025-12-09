use salvo::{
    Listener, Service,
    catch_panic::CatchPanic,
    conn::{
        TcpListener,
        rustls::{Keycert, RustlsConfig},
    },
    logging::Logger,
    server::{self, ServerHandle},
};
use tokio::signal::{self, unix};
use tracing::info;

use crate::{env::Env, errors::AppError, middleware, router::ApiRouter, types::AppResult};

/// [`Server`] unit struct.
pub struct Server;

impl Server {
    /// Set [`HTTP/1.1`] development server.
    #[rustfmt::skip]
    pub async fn set_http_server(env: &'static Env) -> AppResult {
        let host = format!("{}:{}", &env.dev_server_host, &env.server_port);
        let acceptor = TcpListener::new(host)
            .bind()
            .await;
        let server = server::Server::new(acceptor);
        tokio::spawn(set_listen_shutdown_signal(server.handle()));
        server
            .serve(create_service(env))
            .await;
        Ok(())
    }

    /// Set [`HTTP/2`] production server with TLS.
    #[rustfmt::skip]
    pub async fn set_https_server(env: &'static Env, cert: &str, key: &str) -> AppResult {
        let host = format!("{}:{}", &env.prod_server_host, &env.server_port);
        let config = RustlsConfig::new(
            Keycert::new()
                .cert_from_path(cert).map_err(|err| Box::new(AppError::Server(err)))?
                .key_from_path(key).map_err(|err| Box::new(AppError::Server(err)))?
        );
        let acceptor = TcpListener::new(host)
            .rustls(config)
            .bind()
            .await;
        let server = server::Server::new(acceptor);
        tokio::spawn(set_listen_shutdown_signal(server.handle()));
        server
            .serve(create_service(env))
            .await;
        Ok(())
    }
}

/// Create a http request service exposing a new [`Router`].
fn create_service(env: &'static Env) -> Service {
    Service::new(ApiRouter::new(env))
        .hoop(CatchPanic::new())
        .hoop(Logger::new())
        .hoop(middleware::handle_cors())
        .hoop(middleware::handle_response_header)
}

/// Set listen for the shutdown signal.
#[rustfmt::skip]
async fn set_listen_shutdown_signal(handle: ServerHandle) {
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
        let result = Server::set_https_server(env, &cert, &env.key).await;
        assert!(matches!(result, Err(_)));
    }

    #[tokio::test]
    async fn key_err() {
        let env = Env::get_env();
        let key = String::from("/etc/letsencrypt/privkey.pem");
        let result = Server::set_https_server(env, &env.cert, &key).await;
        assert!(matches!(result, Err(_)));
    }
}
