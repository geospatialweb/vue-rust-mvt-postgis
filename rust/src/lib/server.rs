use salvo::{
    Listener,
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

use crate::{
    env::Env,
    errors::AppError,
    middleware::Middleware,
    router::AppRouter,
    traits::{EnvVar, Service},
    types::AppResult,
};

/// [`Server`] unit struct.
pub struct Server;

#[rustfmt::skip]
impl Server {
    /// Set [`HTTP/1.1`] development server.
    pub async fn set_http_server() -> AppResult {
        let env = Self::get_env();
        let host = format!("{}:{}", &env.dev_server_host, &env.server_port);
        let acceptor = TcpListener::new(host)
            .bind()
            .await;
        let server = server::Server::new(acceptor);
        tokio::spawn(set_listen_shutdown_signal(server.handle()));
        server
            .serve(Self::create_service(env))
            .await;
        Ok(())
    }

    /// Set [`HTTP/2`] production server with TLS.
    pub async fn set_https_server() -> AppResult {
        let env = Self::get_env();
        let host = format!("{}:{}", &env.prod_server_host, &env.server_port);
        let config = RustlsConfig::new(
            Keycert::new()
                .cert_from_path(&env.cert_path)
                    .map_err(|err| Box::new(AppError::Server(err)))?
                .key_from_path(&env.key_path)
                    .map_err(|err| Box::new(AppError::Server(err)))?
        );
        let acceptor = TcpListener::new(host)
            .rustls(config)
            .bind()
            .await;
        let server = server::Server::new(acceptor);
        tokio::spawn(set_listen_shutdown_signal(server.handle()));
        server
            .serve(Self::create_service(env))
            .await;
        Ok(())
    }
}

impl Service for Server {
    fn create_service(env: &'static Env) -> salvo::Service {
        salvo::Service::new(AppRouter::new(env))
            .hoop(CatchPanic::new())
            .hoop(Logger::new())
            .hoop(Middleware::handle_cors())
    }
}

impl EnvVar for Server {
    /// Set a static lifetime [`ENV`].
    fn get_env() -> &'static Env {
        Env::get_env()
    }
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
