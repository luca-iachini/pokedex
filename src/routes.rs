use axum::{
    Json,
    extract::{Path, State},
    response::IntoResponse,
};
use reqwest::StatusCode;

use crate::{
    app::App,
    pokemon::{Pokemon, PokemonNameError},
};

#[derive(thiserror::Error, Debug)]
pub enum GetPokemonError {
    #[error("Pokemon not found")]
    NotFound,
    #[error("Invalid Pokemon name: {0}")]
    PokemonName(#[from] PokemonNameError),
    #[error("Internal server error: {0}")]
    Internal(#[from] crate::app::GetPokemonError),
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
            GetPokemonError::PokemonName(e) => {
                (StatusCode::BAD_REQUEST, e.to_string()).into_response()
            }
        }
    }
}

#[tracing::instrument(skip(app))]
pub async fn get_pokemon(
    Path(name): Path<String>,
    State(app): State<App>,
) -> Result<Json<Pokemon>, GetPokemonError> {
    app.get_pokemon(name.parse()?)
        .await?
        .map(Json)
        .ok_or(GetPokemonError::NotFound)
}

#[tracing::instrument(skip(app))]
pub async fn get_translated_pokemon(
    Path(name): Path<String>,
    State(app): State<App>,
) -> Result<Json<Pokemon>, GetPokemonError> {
    app.get_translated_pokemon(name.parse()?)
        .await?
        .map(Json)
        .ok_or(GetPokemonError::NotFound)
}
