use anyhow::Context as _;

use crate::pokemon;

use super::PokemonName;
use super::{GetPokemonByNameError, Pokemon, Pokemons};

pub struct PokeApi {
    base_url: reqwest::Url,
    client: reqwest::Client,
}

impl PokeApi {
    pub fn new(base_url: reqwest::Url) -> Self {
        let client = reqwest::ClientBuilder::new()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .unwrap();
        Self { base_url, client }
    }
}

#[async_trait::async_trait]
impl Pokemons for PokeApi {
    #[tracing::instrument(skip(self), fields(pokemon_name = %name))]
    async fn by_name(&self, name: PokemonName) -> Result<Option<Pokemon>, GetPokemonByNameError> {
        let res = self
            .client
            .get(
                self.base_url
                    .join("/api/v2/pokemon-species/")
                    .expect("a valid url")
                    .join(&pokemon_name_path(name))
                    .context("failed to build PokeApi url")?,
            )
            .send()
            .await
            .context("failed to get Pokemon Species")?;

        if res.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(None);
        }

        let pokemon: PokemonSpecies = res
            .error_for_status()
            .context("PokeApi error")?
            .json()
            .await
            .context("failed to parse Pokemon Species")?;
        Ok(Some(Pokemon {
            name: pokemon.name,
            description: pokemon
                .flavor_text_entries
                .into_iter()
                .find(|d| d.language.name == "en")
                .map(|d| d.flavor_text),
            habitat: pokemon.habitat.map(|h| pokemon::Habitat::from(h.name)),
            is_legendary: pokemon.is_legendary,
        }))
    }
}

#[derive(serde::Deserialize, Debug)]
struct PokemonSpecies {
    name: String,
    is_legendary: bool,
    habitat: Option<PokemonHabitat>,
    flavor_text_entries: Vec<FlavorTextEntry>,
}

#[derive(serde::Deserialize, Debug)]
struct FlavorTextEntry {
    flavor_text: String,
    language: Language,
}

#[derive(serde::Deserialize, Debug)]
struct PokemonHabitat {
    name: String,
}

#[derive(serde::Deserialize, Debug)]
struct Language {
    name: String,
}

fn pokemon_name_path(name: PokemonName) -> String {
    name.to_string()
        .to_lowercase()
        .replace([' ', '.', ':', '\'', '’'], "-")
        .replace("--", "-")
}

#[cfg(test)]
mod tests {
    use super::*;
    use assert2::{check, let_assert};

    #[tokio::test]
    async fn pokemon_by_name() {
        let mut poke_api_mock = mockito::Server::new_async().await;
        poke_api_mock
            .mock("GET", "/api/v2/pokemon-species/pikachu")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(
                r#"{
                    "name": "pikachu",
                    "is_legendary": false,
                    "habitat": {
                        "name": "forest"
                    },
                    "flavor_text_entries": [
                      {
                        "flavor_text": "Lorsque plusieurs de ces POKéMON se rassemblent, leur électricité peut provoquer des orages.",
                        "language": { "name": "fr" }
                      },
                      {
                        "flavor_text": "When several of these POKéMON gather, their electricity could build and cause lightning storms.",
                        "language": { "name": "en" }
                      }
                    ]
                }"#,
            )
            .create();

        let poke_api = PokeApi::new(
            reqwest::Url::parse(&poke_api_mock.url()).expect("failed to parse mockito url"),
        );

        let result = poke_api
            .by_name("Pikachu".parse().unwrap())
            .await
            .expect("failed to call the api");

        check!(result == Some(Pokemon {
            name: "pikachu".to_string(),
            description: Some(
            "When several of these POKéMON gather, their electricity could build and cause lightning storms."
                .to_string()
            ),
            habitat: Some(pokemon::Habitat::other("forest")),
            is_legendary: false,
        }));
    }

    #[tokio::test]
    async fn pokemon_not_found() {
        let mut poke_api_mock = mockito::Server::new_async().await;
        poke_api_mock
            .mock("GET", "/api/v2/pokemon-species/pikachu")
            .with_status(404)
            .create();

        let poke_api = PokeApi::new(
            reqwest::Url::parse(&poke_api_mock.url()).expect("failed to parse mockito url"),
        );

        let result = poke_api
            .by_name("Pikachu".parse().unwrap())
            .await
            .expect("failed to call the api");

        check!(result == None);
    }

    #[tokio::test]
    async fn pokeapi_error() {
        let mut poke_api_mock = mockito::Server::new_async().await;
        poke_api_mock
            .mock("GET", "/api/v2/pokemon-species/pikachu")
            .with_status(500)
            .create();

        let poke_api = PokeApi::new(
            reqwest::Url::parse(&poke_api_mock.url()).expect("failed to parse mockito url"),
        );

        let result = poke_api.by_name("Pikachu".parse().unwrap()).await;

        let_assert!(Err(_) = result);
    }

    #[rstest::rstest]
    #[case("Pikachu", "pikachu")]
    #[case("Mr. Mime", "mr-mime")]
    #[case("Tapu Koko", "tapu-koko")]
    #[case("Ho-Oh", "ho-oh")]
    #[case("Farfetch’d", "farfetch-d")]
    fn name_to_api_path(#[case] actual: PokemonName, #[case] expected: &str) {
        check!(pokemon_name_path(actual) == expected);
    }
}
