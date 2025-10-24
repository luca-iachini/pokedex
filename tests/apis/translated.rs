use assert2::{check, let_assert};
use serde_json::json;

use crate::{MockResponse, Mocks, TestServer, fixture};

#[tokio::test]
async fn get_translated_pokemon() {
    let _ = env_logger::try_init();
    let mocks = Mocks::builder()
        .with_pokemon_species(fixture::POKEMON_NAME, fixture::pokemon())
        .with_translations(SHAKESPEARE_PATH, fixture::translation(
              "Thee did giveth mr. Tim a hearty meal, but unfortunately what he did doth englut did maketh him kicketh the bucket.",
        ))
        .build()
        .await;

    let server = TestServer::new(&mocks).await;
    let res = server.get_translated_pokemon(fixture::POKEMON_NAME).await;

    let_assert!(Ok(res) = res);
    check!(
        res == json!({
            "name": fixture::POKEMON_NAME,
            "description": "Thee did giveth mr. Tim a hearty meal, but unfortunately what he did doth englut did maketh him kicketh the bucket.",
            "habitat": "forest",
            "is_legendary": false,
        })
    );
}

#[tokio::test]
async fn get_translated_cave_pokemon() {
    let _ = env_logger::try_init();
    let mocks = Mocks::builder()
        .with_pokemon_species(fixture::CAVE_POKEMON_NAME, fixture::cave_pokemon())
        .with_translations(
            YODA_PATH,
            fixture::translation("Lost a planet, master obiwan has."),
        )
        .build()
        .await;

    let server = TestServer::new(&mocks).await;
    let res = server
        .get_translated_pokemon(fixture::CAVE_POKEMON_NAME)
        .await;

    let_assert!(Ok(res) = res);
    check!(
        res == json!({
            "name": fixture::CAVE_POKEMON_NAME,
            "description": "Lost a planet, master obiwan has.",
            "habitat": "cave",
            "is_legendary": false,
        })
    );
}

#[tokio::test]
async fn get_translated_legendary_pokemon() {
    let _ = env_logger::try_init();
    let mocks = Mocks::builder()
        .with_pokemon_species(
            fixture::LEGENDARY_POKEMON_NAME,
            fixture::legendary_pokemon(),
        )
        .with_translations(
            YODA_PATH,
            fixture::translation("Lost a planet, master obiwan has."),
        )
        .build()
        .await;

    let server = TestServer::new(&mocks).await;
    let res = server
        .get_translated_pokemon(fixture::LEGENDARY_POKEMON_NAME)
        .await;

    let_assert!(Ok(res) = res);
    check!(
        res == json!({
            "name": fixture::LEGENDARY_POKEMON_NAME,
            "description": "Lost a planet, master obiwan has.",
            "habitat": "rare",
            "is_legendary": true,
        })
    );
}

#[tokio::test]
async fn get_translated_pokemon_translation_error() {
    let _ = env_logger::try_init();
    let mocks = Mocks::builder()
        .with_pokemon_species(
            fixture::LEGENDARY_POKEMON_NAME,
            fixture::legendary_pokemon(),
        )
        .with_translations(YODA_PATH, MockResponse::not_found())
        .build()
        .await;

    let server = TestServer::new(&mocks).await;
    let res = server
        .get_translated_pokemon(fixture::LEGENDARY_POKEMON_NAME)
        .await;

    let_assert!(Ok(res) = res);
    check!(
        res == json!({
            "name": fixture::LEGENDARY_POKEMON_NAME,
            "description": "A legendary bird\nPOKéMON that is\nsaid to appear to\u{c}doomed people who\nare lost in icy\nmountains.",
            "habitat": "rare",
            "is_legendary": true,
        })
    );
}

#[tokio::test]
async fn get_translated_pokemon_not_found() {
    let _ = env_logger::try_init();
    let mocks = Mocks::builder()
        .with_pokemon_species(fixture::POKEMON_NAME, MockResponse::not_found())
        .with_translations(SHAKESPEARE_PATH, fixture::translation(
              "Thee did giveth mr. Tim a hearty meal, but unfortunately what he did doth englut did maketh him kicketh the bucket.",
        ))
        .build()
        .await;

    let server = TestServer::new(&mocks).await;
    let res = server.get_translated_pokemon(fixture::POKEMON_NAME).await;

    let_assert!(Err(e) = res);
    check!(e.status().unwrap() == reqwest::StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn get_translated_pokemon_empty_name() {
    let _ = env_logger::try_init();
    let mocks = Mocks::builder()
        .with_pokemon_species(fixture::POKEMON_NAME, MockResponse::not_found())
        .with_translations(SHAKESPEARE_PATH, fixture::translation(
              "Thee did giveth mr. Tim a hearty meal, but unfortunately what he did doth englut did maketh him kicketh the bucket.",
        ))
        .build()
        .await;

    let server = TestServer::new(&mocks).await;
    let res = server.get_translated_pokemon("%20").await;

    let_assert!(Err(e) = res);
    check!(e.status().unwrap() == reqwest::StatusCode::BAD_REQUEST);
}

const YODA_PATH: &str = "yoda.json";
const SHAKESPEARE_PATH: &str = "shakespeare.json";
