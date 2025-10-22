use anyhow::Context;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Name(String);

impl Name {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn to_api_path(&self) -> String {
        self.0
            .trim()
            .to_lowercase()
            .replace([' ', '.', ':', '\'', '’'], "-")
            .replace("--", "-")
    }
}

#[derive(thiserror::Error, Debug, PartialEq, Eq)]
pub enum InvalidPokemonNameError {
    #[error("Name cannot be empty")]
    Empty,
}

impl std::str::FromStr for Name {
    type Err = InvalidPokemonNameError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.trim().is_empty() {
            return Err(InvalidPokemonNameError::Empty);
        }
        // here we are storing the name as-is, so we can preserve the user input
        Ok(Self(value.trim().to_string()))
    }
}

impl std::fmt::Display for Name {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pokemon {
    name: String,
    description: Option<String>,
    habitat: Option<String>,
    is_legendary: bool,
}

#[derive(thiserror::Error, Debug)]
#[error("Failed to get pokemon data: {0}")]
pub struct GetPokemonError(#[from] anyhow::Error);

#[async_trait::async_trait]
pub trait Pokemons {
    async fn by_name(&self, name: Name) -> Result<Option<Pokemon>, GetPokemonError>;
}

pub struct PokeApi {
    base_url: reqwest::Url,
    client: reqwest::Client,
}

impl PokeApi {
    fn new(base_url: reqwest::Url) -> Self {
        let client = reqwest::ClientBuilder::new()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .unwrap();
        PokeApi { base_url, client }
    }
}

#[async_trait::async_trait]
impl Pokemons for PokeApi {
    async fn by_name(&self, name: Name) -> Result<Option<Pokemon>, GetPokemonError> {
        let res = self
            .client
            .get(
                self.base_url
                    .join("/api/v2/pokemon-species/")
                    .expect("a valid url")
                    .join(&name.to_api_path())
                    .unwrap(),
            )
            .send()
            .await
            .context("failed to get Pokemon Species")?;

        if res.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(None);
        }

        let pokemon: PokemonSpecies = res
            .json()
            .await
            .context("failed to parse Pokemon Species json")?;
        Ok(Some(Pokemon {
            name: pokemon.name,
            description: pokemon
                .flavor_text_entries
                .into_iter()
                .find(|d| d.language.name == isolang::Language::from_name("English").unwrap())
                .map(|d| d.flavor_text),
            habitat: pokemon.habitat.map(|h| h.name),
            is_legendary: pokemon.is_legendary,
        }))
    }
}

#[derive(serde::Deserialize)]
struct PokemonSpecies {
    name: String,
    is_legendary: bool,
    habitat: Option<PokemonHabitat>,
    flavor_text_entries: Vec<FlavorTextEntry>,
}

#[derive(serde::Deserialize)]
struct FlavorTextEntry {
    flavor_text: String,
    language: Language,
}

#[derive(serde::Deserialize)]
struct PokemonHabitat {
    name: String,
}

#[derive(serde::Deserialize)]
struct Language {
    name: isolang::Language,
}

#[cfg(test)]
mod tests {
    use super::*;
    use assert2::{check, let_assert};

    #[test]
    fn parse_empty_name() {
        let result = "".parse::<Name>();
        check!(result == Err(InvalidPokemonNameError::Empty));
    }

    #[rstest::rstest]
    #[case("Pikachu", "pikachu")]
    #[case("Mr. Mime", "mr-mime")]
    #[case("Tapu Koko", "tapu-koko")]
    #[case("Ho-Oh", "ho-oh")]
    #[case("Farfetch’d", "farfetch-d")]
    fn name_to_api_path(#[case] actual: &str, #[case] expected: &str) {
        check!(actual.parse::<Name>().unwrap().to_api_path() == expected);
    }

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
            habitat: Some("forest".to_string()),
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
}
