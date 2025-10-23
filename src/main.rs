use clap::Parser;
use pokedex::configuration::Config;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
    let config = Config::parse();
    let server = pokedex::server::Server::try_new(config).await?;
    server.run().await?;
    Ok(())
}
