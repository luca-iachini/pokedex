mod pokeapi;

pub use pokeapi::PokeApi;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PokemonName(String);

impl PokemonName {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn to_api_path(&self) -> String {
        self.0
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

impl std::str::FromStr for PokemonName {
    type Err = InvalidPokemonNameError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.trim().is_empty() {
            return Err(InvalidPokemonNameError::Empty);
        }
        // here we are storing the name as-is, so we can preserve the user input
        Ok(Self(value.trim().to_string()))
    }
}

impl std::fmt::Display for PokemonName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Pokemon {
    name: String,
    description: Option<String>,
    habitat: Option<String>,
    is_legendary: bool,
}

#[derive(thiserror::Error, Debug)]
#[error("Failed to get pokemon by name: {0:#}")]
pub struct GetPokemonByNameError(#[from] anyhow::Error);

#[async_trait::async_trait]
pub trait Pokemons {
    async fn by_name(&self, name: PokemonName) -> Result<Option<Pokemon>, GetPokemonByNameError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use assert2::check;

    #[test]
    fn parse_empty_name() {
        let result = "".parse::<PokemonName>();
        check!(result == Err(InvalidPokemonNameError::Empty));
    }

    #[rstest::rstest]
    #[case("Pikachu", "pikachu")]
    #[case("Mr. Mime", "mr-mime")]
    #[case("Tapu Koko", "tapu-koko")]
    #[case("Ho-Oh", "ho-oh")]
    #[case("Farfetch’d", "farfetch-d")]
    fn name_to_api_path(#[case] actual: &str, #[case] expected: &str) {
        check!(actual.parse::<PokemonName>().unwrap().to_api_path() == expected);
    }
}
