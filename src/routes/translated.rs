use axum::{
    Json,
    extract::{Path, State},
    response::IntoResponse,
};
use reqwest::StatusCode;

use crate::{
    pokemon::{GetPokemonByNameError, Pokemon, PokemonNameError},
    routes::AppState,
};

#[derive(thiserror::Error, Debug)]
pub enum GetPokemonTranslatedError {
    #[error("Pokemon not found")]
    NotFound,
    #[error("Invalid Pokemon name: {0}")]
    PokemonName(#[from] PokemonNameError),
    #[error("Internal server error: {0}")]
    Internal(#[from] GetPokemonByNameError),
}

impl IntoResponse for GetPokemonTranslatedError {
    fn into_response(self) -> axum::response::Response {
        match self {
            GetPokemonTranslatedError::NotFound => {
                (StatusCode::NOT_FOUND, "pokemon not found").into_response()
            }
            GetPokemonTranslatedError::Internal(e) => {
                (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response()
            }
            GetPokemonTranslatedError::PokemonName(e) => {
                (StatusCode::BAD_REQUEST, e.to_string()).into_response()
            }
        }
    }
}

#[axum::debug_handler]
#[tracing::instrument(skip(app))]
pub async fn get_pokemon_translated(
    Path(name): Path<String>,
    State(app): State<AppState>,
) -> Result<Json<Pokemon>, GetPokemonTranslatedError> {
    todo!()
}
