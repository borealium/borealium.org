#[tokio::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "borealium=info,frosh=info".into()),
        )
        .init();

    borealium::i18n::init_fluent();
    borealium::data::pahkat::init_pahkat().await;

    let port = std::env::var("PORT").unwrap_or_else(|_| "8000".to_owned());
    let addr = format!("0.0.0.0:{port}");
    tracing::info!("Borealium (Frosh) listening on http://{addr}");
    borealium::app::build_app().listen(&addr).await
}
