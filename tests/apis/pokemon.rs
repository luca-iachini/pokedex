use assert2::{check, let_assert};
use reqwest::StatusCode;
use serde_json::json;

use crate::{MockResponse, Mocks, TestServer, fixture};

#[tokio::test]
async fn get_pokemon() {
    let _ = env_logger::try_init();
    let mocks = Mocks::builder()
        .with_pokemon_species(fixture::POKEMON_NAME, fixture::pokemon())
        .build()
        .await;

    let server = TestServer::new(&mocks).await;
    let res = server.get_pokemon(fixture::POKEMON_NAME).await;

    let_assert!(Ok(res) = res);
    check!(
        res == json!({
            "name": fixture::POKEMON_NAME,
            "description": "When several of\nthese POKéMON\ngather, their\u{c}electricity could\nbuild and cause\nlightning storms.",
            "habitat": "forest",
            "is_legendary": false,
        })
    );
}

#[tokio::test]
async fn get_pokemon_not_found() {
    let _ = env_logger::try_init();
    let mocks = Mocks::builder()
        .with_pokemon_species(fixture::POKEMON_NAME, MockResponse::not_found())
        .build()
        .await;
    let server = TestServer::new(&mocks).await;
    let res = server.get_pokemon(fixture::POKEMON_NAME).await;

    let_assert!(Err(e) = res);
    check!(e.status().unwrap() == StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn get_pokemon_internal_error() {
    let _ = env_logger::try_init();
    let mocks = Mocks::builder()
        .with_pokemon_species(fixture::POKEMON_NAME, MockResponse::internal_server_error())
        .build()
        .await;
    let server = TestServer::new(&mocks).await;
    let res = server.get_pokemon(fixture::POKEMON_NAME).await;

    let_assert!(Err(e) = res);
    check!(e.status().unwrap() == StatusCode::INTERNAL_SERVER_ERROR);
}

#[tokio::test]
async fn get_pokemon_empty_name() {
    let _ = env_logger::try_init();
    let mocks = Mocks::builder()
        .with_pokemon_species(fixture::POKEMON_NAME, fixture::pokemon())
        .build()
        .await;
    let server = TestServer::new(&mocks).await;
    let res = server.get_pokemon("%20").await;

    let_assert!(Err(e) = res);
    check!(e.status().unwrap() == StatusCode::BAD_REQUEST);
}
