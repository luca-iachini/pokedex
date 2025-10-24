use serde_json::json;

pub fn pokemon() -> serde_json::Value {
    serde_json::from_str(include_str!("data/pokemon.json")).unwrap()
}

pub fn cave_pokemon() -> serde_json::Value {
    serde_json::from_str(include_str!("data/cave_pokemon.json")).unwrap()
}

pub fn legendary_pokemon() -> serde_json::Value {
    serde_json::from_str(include_str!("data/legendary_pokemon.json")).unwrap()
}

pub fn translation(translated: &str) -> serde_json::Value {
    json!({
        "success": { "total": 1 },
        "contents": {
          "translated": translated,
          "text": "original text",
        }
    })
}

pub const POKEMON_NAME: &str = "pikachu";
pub const CAVE_POKEMON_NAME: &str = "zubat";
pub const LEGENDARY_POKEMON_NAME: &str = "articuno";
