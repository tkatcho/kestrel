use kestrel_proto::storage::SERVER_PRAGMAS_SQL;
use kestrel_server::ServerConfig;
use tracing::info;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "kestrel_server=info".into()),
        )
        .init();

    let cfg = ServerConfig::default();
    info!(
        server = %cfg.server_name,
        bind = %cfg.transport.bind_addr,
        sqlite = %cfg.sqlite_path().display(),
        blobs = %cfg.blobs_dir().display(),
        pragmas_lines = SERVER_PRAGMAS_SQL.lines().count(),
        "kestrel-server bootstrap ready (wire rusqlite + quinn in M1)"
    );
}
