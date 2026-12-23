use kestrel_client_core::ClientStore;
use kestrel_ui::theme::ThemeTokens;
use tracing::info;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "kestrel_ui=info".into()),
        )
        .init();

    let theme = ThemeTokens::kestrel_default();
    let store = ClientStore::new();

    info!(
        rail_px = theme.metrics.rail_width_px,
        server_icon_px = theme.metrics.server_icon_px,
        layout = ?store.stream_layout,
        "kestrel-ui bootstrap ready (enable `gpui` in crates/kestrel-ui/Cargo.toml for M1 Windows windowing)"
    );
}
