use clap::Parser;
use pokedex::configuration::Config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    let config = Config::parse();
    let server = pokedex::server::Server::try_new(config).await?;
    server.run().await?;
    Ok(())
}
