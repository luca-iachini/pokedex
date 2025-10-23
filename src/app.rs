use std::sync::Arc;

use crate::{
    pokemon::{Pokemon, PokemonName, Pokemons},
    translation::{Translation, TranslationKind},
};

#[derive(thiserror::Error, Debug)]
pub enum GetPokemonError {
    #[error(transparent)]
    GetPokemon(#[from] crate::pokemon::GetPokemonByNameError),
}

#[derive(Clone)]
pub struct App {
    pub pokemons: Arc<dyn Pokemons + Send + Sync>,
    pub translation: Arc<dyn Translation + Send + Sync>,
}

impl App {
    pub fn new(
        pokemons: Arc<dyn Pokemons + Send + Sync>,
        translation: Arc<dyn Translation + Send + Sync>,
    ) -> Self {
        Self {
            pokemons,
            translation,
        }
    }

    #[tracing::instrument(skip(self))]
    pub async fn get_pokemon(&self, name: PokemonName) -> Result<Option<Pokemon>, GetPokemonError> {
        Ok(self.pokemons.by_name(name).await?)
    }

    #[tracing::instrument(skip(self))]
    pub async fn get_translated_pokemon(
        &self,
        name: PokemonName,
    ) -> Result<Option<Pokemon>, GetPokemonError> {
        let Some(pokemon) = self.pokemons.by_name(name).await? else {
            return Ok(None);
        };
        if let Some(ref description) = pokemon.description {
            let kind = match pokemon.habitat.as_deref() {
                Some("cave") => TranslationKind::Yoda,
                _ if pokemon.is_legendary => TranslationKind::Yoda,
                _ => TranslationKind::Shakespeare,
            };
            tracing::debug!(?kind, "Translating pokemon");
            let description = match self.translation.translate(description, kind).await {
                Ok(translation) => translation,
                Err(e) => {
                    tracing::warn!(%e, "Translation failed, using original description");
                    description.clone()
                }
            };
            return Ok(Some(Pokemon {
                description: Some(description),
                ..pokemon
            }));
        }

        Ok(Some(pokemon))
    }
}

#[cfg(test)]
mod tests {
    use assert2::check;

    use super::*;
    use crate::translation::{TranslationError, TranslationKind};
    use anyhow::anyhow;

    #[tokio::test]
    async fn pokemon_has_shakespeare_translation() {
        let mut pokemons = crate::pokemon::MockPokemons::new();
        let pokemon_name: PokemonName = "test".parse().unwrap();
        let pokemon_name_arg = pokemon_name.clone();
        pokemons
            .expect_by_name()
            .withf(move |name| name == &pokemon_name_arg)
            .times(1)
            .returning(|_| Ok(Some(pokemon("forest", false))));
        let mut translation = crate::translation::MockTranslation::new();
        translation
            .expect_translate()
            .withf(|_, kind| kind == &TranslationKind::Shakespeare)
            .times(1)
            .returning(|_, _| Ok("translated".to_string()));
        let app_state = App::new(Arc::new(pokemons), Arc::new(translation));

        let translated = app_state
            .get_translated_pokemon(pokemon_name)
            .await
            .unwrap();

        check!(
            translated
                == Some(Pokemon {
                    description: Some("translated".to_string()),
                    ..pokemon("forest", false)
                })
        );
    }

    #[tokio::test]
    async fn cave_pokemon_has_yoda_translation() {
        let mut pokemons = crate::pokemon::MockPokemons::new();
        let pokemon_name: PokemonName = "test".parse().unwrap();
        let pokemon_name_arg = pokemon_name.clone();
        pokemons
            .expect_by_name()
            .withf(move |name| name == &pokemon_name_arg)
            .times(1)
            .returning(|_| Ok(Some(pokemon("cave", false))));
        let mut translation = crate::translation::MockTranslation::new();
        translation
            .expect_translate()
            .withf(|_, kind| kind == &TranslationKind::Yoda)
            .times(1)
            .returning(|_, _| Ok("translated".to_string()));
        let app_state = App::new(Arc::new(pokemons), Arc::new(translation));

        let translated = app_state
            .get_translated_pokemon(pokemon_name)
            .await
            .unwrap();

        check!(
            translated
                == Some(Pokemon {
                    description: Some("translated".to_string()),
                    ..pokemon("cave", false)
                })
        );
    }

    #[tokio::test]
    async fn legendary_pokemon_has_yoda_translation() {
        let mut pokemons = crate::pokemon::MockPokemons::new();
        let pokemon_name: PokemonName = "test".parse().unwrap();
        let pokemon_name_arg = pokemon_name.clone();
        pokemons
            .expect_by_name()
            .withf(move |name| name == &pokemon_name_arg)
            .times(1)
            .returning(|_| Ok(Some(pokemon("forest", true))));
        let mut translation = crate::translation::MockTranslation::new();
        translation
            .expect_translate()
            .withf(|_, kind| kind == &TranslationKind::Yoda)
            .times(1)
            .returning(|_, _| Ok("translated".to_string()));
        let app_state = App::new(Arc::new(pokemons), Arc::new(translation));

        let translated = app_state
            .get_translated_pokemon(pokemon_name)
            .await
            .unwrap();

        check!(
            translated
                == Some(Pokemon {
                    description: Some("translated".to_string()),
                    ..pokemon("forest", true)
                })
        );
    }

    #[tokio::test]
    async fn keep_description_on_translation_error() {
        let mut pokemons = crate::pokemon::MockPokemons::new();
        let pokemon_name: PokemonName = "test".parse().unwrap();
        let pokemon_name_arg = pokemon_name.clone();
        pokemons
            .expect_by_name()
            .withf(move |name| name == &pokemon_name_arg)
            .times(1)
            .returning(|_| Ok(Some(pokemon("forest", true))));
        let mut translation = crate::translation::MockTranslation::new();
        translation
            .expect_translate()
            .withf(|_, kind| kind == &TranslationKind::Yoda)
            .times(1)
            .returning(|_, _| Err(TranslationError::new(anyhow!("error"))));
        let app_state = App::new(Arc::new(pokemons), Arc::new(translation));

        let translated = app_state
            .get_translated_pokemon(pokemon_name)
            .await
            .unwrap();

        check!(translated == Some(pokemon("forest", true)));
    }

    fn pokemon(habitat: &str, is_legendary: bool) -> Pokemon {
        Pokemon {
            name: "test".to_string(),
            description: Some("A test pokemon.".to_string()),
            habitat: Some(habitat.to_string()),
            is_legendary,
        }
    }
}
