mod pokeapi;

pub use pokeapi::PokeApi;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PokemonName(String);

impl PokemonName {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(thiserror::Error, Debug, PartialEq, Eq)]
pub enum PokemonNameError {
    #[error("Name cannot be empty")]
    Empty,
}

impl std::str::FromStr for PokemonName {
    type Err = PokemonNameError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.trim().is_empty() {
            return Err(PokemonNameError::Empty);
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
    pub name: String,
    pub description: Option<String>,
    pub habitat: Option<Habitat>,
    pub is_legendary: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Habitat {
    Cave,
    Other(String),
}

impl Habitat {
    pub fn other(value: impl Into<String>) -> Self {
        Habitat::Other(value.into())
    }
}

impl From<String> for Habitat {
    fn from(s: String) -> Self {
        if s.to_lowercase() == "cave" {
            Habitat::Cave
        } else {
            Habitat::Other(s)
        }
    }
}

impl serde::Serialize for Habitat {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::ser::Serializer,
    {
        match self {
            Habitat::Cave => serializer.serialize_str("cave"),
            Habitat::Other(s) => serializer.serialize_str(s),
        }
    }
}

#[derive(thiserror::Error, Debug)]
#[error("Failed to get pokemon by name: {0:#}")]
pub struct GetPokemonByNameError(#[from] anyhow::Error);

#[mockall::automock]
#[async_trait::async_trait]
pub trait Pokemons {
    async fn by_name(&self, name: PokemonName) -> Result<Option<Pokemon>, GetPokemonByNameError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use assert2::check;

    #[test]
    fn parse_name() {
        let result = "pikachu".parse::<PokemonName>();
        check!(result == Ok(PokemonName("pikachu".to_string())));
    }

    #[test]
    fn parse_empty_name() {
        let result = "".parse::<PokemonName>();
        check!(result == Err(PokemonNameError::Empty));
    }

    #[rstest::rstest]
    #[case::cave(Habitat::Cave, "cave")]
    #[case::other(Habitat::other("forest"), "forest")]
    fn serialize_habitat(#[case] habitat: Habitat, #[case] expected: &str) {
        check!(serde_json::to_string(&habitat).unwrap() == format!("\"{expected}\""));
    }
}
