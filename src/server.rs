use std::{pin::Pin, sync::Arc};

use axum::{Router, routing::get};
use tower_http::trace::TraceLayer;

use crate::{
    configuration::Config,
    pokemon::PokeApi,
    routes::{self, AppState},
    translation::FunTranslations,
};

pub struct Server {
    port: u16,
    server: Pin<Box<dyn Future<Output = std::io::Result<()>> + Send>>,
}

impl Server {
    pub async fn try_new(config: Config) -> anyhow::Result<Server> {
        let state = AppState {
            pokemons: Arc::new(PokeApi::new(config.pokemon_api_base_url)),
            translation: Arc::new(FunTranslations::new(config.funtranslation_api_base_url)),
        };
        let app = Router::new()
            .route("/pokemon/{name}", get(routes::get_pokemon))
            .route(
                "/pokemon/translated/{name}",
                get(routes::get_pokemon_translated),
            )
            .layer(TraceLayer::new_for_http())
            .with_state(state);
        let listener =
            tokio::net::TcpListener::bind(format!("{}:{}", config.server_host, config.server_port))
                .await?;
        let port = listener.local_addr()?.port();
        let server = async { axum::serve(listener, app).await };
        Ok(Self {
            port,
            server: Box::pin(server),
        })
    }

    pub async fn run(self) -> std::io::Result<()> {
        tracing::info!("pokedex server running on port {}", self.port);
        self.server.await
    }

    pub fn port(&self) -> u16 {
        self.port
    }
}
