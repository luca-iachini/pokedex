mod pokemon;
mod translated;

use std::sync::Arc;

pub use pokemon::*;
pub use translated::*;

use crate::{
    pokemon::{Pokemon, PokemonName, Pokemons},
    translation::Translation,
};

#[derive(thiserror::Error, Debug)]
enum GetTranslatedPokemonError {
    #[error("Failed to get pokemon: {0}")]
    GetPokemon(#[from] crate::pokemon::GetPokemonByNameError),
    #[error("Failed to translate pokemon: {0}")]
    Translation(#[from] crate::translation::TranslationError),
}

#[derive(Clone)]
pub struct AppState {
    pub pokemons: Arc<dyn Pokemons + Send + Sync>,
    pub translation: Arc<dyn Translation + Send + Sync>,
}

impl AppState {
    pub fn new(
        pokemons: Arc<dyn Pokemons + Send + Sync>,
        translation: Arc<dyn Translation + Send + Sync>,
    ) -> Self {
        Self {
            pokemons,
            translation,
        }
    }

    pub async fn get_translated_pokemon(
        &self,
        name: PokemonName,
    ) -> Result<Option<Pokemon>, GetTranslatedPokemonError> {
        let Some(pokemon) = self.pokemons.by_name(name).await? else {
            return Ok(None);
        };
        if let Some(description) = pokemon.description {
            let translated_desc = self
                .translation
                .translate(
                    &description,
                    crate::translation::TranslationKind::Shakespeare,
                )
                .await?;
            let translated_pokemon = Pokemon {
                description: Some(translated_desc),
                ..pokemon
            };
            return Ok(Some(translated_pokemon));
        }

        Ok(Some(pokemon))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::translation::TranslationKind;

    #[tokio::test]
    async fn get_translated_pokemon() {
        let mut pokemons = crate::pokemon::MockPokemons::new();
        let pokemon_name: PokemonName = "pikachu".parse().unwrap();
        let pokemon_name_arg = pokemon_name.clone();
        pokemons
            .expect_by_name()
            .withf(move |name| name == &pokemon_name_arg)
            .times(1)
            .returning(|_| {
                Ok(Some(Pokemon {
                    name: "pikachu".to_string(),
                    description: Some("A yellow electric mouse.".to_string()),
                    habitat: Some("forest".to_string()),
                    is_legendary: false,
                }))
            });
        let mut translation = crate::translation::MockTranslation::new();
        translation
            .expect_translate()
            .withf(|_, kind| kind == &TranslationKind::Shakespeare)
            .times(1)
            .returning(|_, _| Ok("translated".to_string()));
        let app_state = AppState::new(Arc::new(pokemons), Arc::new(translation));

        app_state
            .get_translated_pokemon(pokemon_name)
            .await
            .unwrap();
    }
}
