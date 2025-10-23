mod pokemon;

use std::sync::Arc;

pub use pokemon::*;

use crate::pokemon::Pokemons;

#[derive(Clone)]
pub struct AppState {
    pub pokemons: Arc<dyn Pokemons + Send + Sync>,
}
