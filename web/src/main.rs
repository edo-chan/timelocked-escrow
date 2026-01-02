use std::net::SocketAddr;

use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    let pool = web::model::db::connect_db(web::config::DB_URL).await?;
    let app = web::build_app(pool);

    let addr: SocketAddr = format!("0.0.0.0:{}", web::config::PORT).parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    info!("Web listening on {}", addr);
    axum::serve(listener, app).await?;
    Ok(())
}
