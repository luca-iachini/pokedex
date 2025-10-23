use axum::{
    Json,
    extract::{Path, State},
    response::IntoResponse,
};
use reqwest::StatusCode;

use crate::{
    pokemon::{GetPokemonByNameError, InvalidPokemonNameError, Pokemon},
    routes::AppState,
};

#[derive(thiserror::Error, Debug)]
pub enum GetPokemonError {
    #[error("Pokemon not found")]
    NotFound,
    #[error("Invalid Pokemon name: {0}")]
    InvalidPokemonName(#[from] InvalidPokemonNameError),
    #[error("Internal server error: {0}")]
    Internal(#[from] GetPokemonByNameError),
}

impl IntoResponse for GetPokemonError {
    fn into_response(self) -> axum::response::Response {
        match self {
            GetPokemonError::NotFound => {
                (StatusCode::NOT_FOUND, "pokemon not found").into_response()
            }
            GetPokemonError::Internal(e) => {
                (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response()
            }
            GetPokemonError::InvalidPokemonName(e) => {
                (StatusCode::BAD_REQUEST, e.to_string()).into_response()
            }
        }
    }
}

#[axum::debug_handler]
#[tracing::instrument(skip(app))]
pub async fn get_pokemon(
    Path(name): Path<String>,
    State(app): State<AppState>,
) -> Result<Json<Pokemon>, GetPokemonError> {
    tracing::info!("getting pokemon: {}", name);
    app.pokemons
        .by_name(name.parse()?)
        .await?
        .map(Json)
        .ok_or(GetPokemonError::NotFound)
}
