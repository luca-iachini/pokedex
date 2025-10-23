use std::sync::Arc;

use crate::{
    pokemon::{self, Pokemon, PokemonName, Pokemons},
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
        if let Some(description) = pokemon.description {
            let kind = match pokemon.habitat {
                Some(pokemon::Habitat::Cave) => TranslationKind::Yoda,
                _ if pokemon.is_legendary => TranslationKind::Yoda,
                _ => TranslationKind::Shakespeare,
            };
            tracing::debug!(?kind, "Translating pokemon");
            let description = match self.translation.translate(&description, kind).await {
                Ok(translation) => translation,
                Err(e) => {
                    tracing::warn!(%e, "Translation failed, using original description");
                    description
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
    use crate::{
        pokemon::Habitat,
        translation::{TranslationError, TranslationKind},
    };
    use anyhow::anyhow;

    #[tokio::test]
    #[rstest::rstest]
    #[case(pokemon(Habitat::Cave), TranslationKind::Yoda)]
    #[case(legendary_pokemon(Habitat::other("forest")), TranslationKind::Yoda)]
    #[case(legendary_pokemon(Habitat::Cave), TranslationKind::Yoda)]
    #[case(pokemon(Habitat::other("forest")), TranslationKind::Shakespeare)]
    async fn get_translated_pokemon(
        #[case] pokemon: Pokemon,
        #[case] translation_kind: TranslationKind,
    ) {
        let pokemon_name: PokemonName = pokemon.name.parse().unwrap();
        let pokemon_name_arg = pokemon_name.clone();
        let returning_pokemon = pokemon.clone();
        let mut pokemons = crate::pokemon::MockPokemons::new();
        pokemons
            .expect_by_name()
            .withf(move |name| name == &pokemon_name_arg)
            .times(1)
            .return_once(move |_| Ok(Some(returning_pokemon)));
        let mut translation = crate::translation::MockTranslation::new();
        translation
            .expect_translate()
            .withf(move |_, kind| kind == &translation_kind)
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
                    ..pokemon
                })
        );
    }

    #[tokio::test]
    async fn get_translated_pokemon_keeps_description_on_translation_error() {
        let mut pokemons = crate::pokemon::MockPokemons::new();
        let pokemon_name: PokemonName = "test".parse().unwrap();
        let pokemon_name_arg = pokemon_name.clone();
        pokemons
            .expect_by_name()
            .withf(move |name| name == &pokemon_name_arg)
            .times(1)
            .returning(|_| Ok(Some(pokemon(Habitat::other("forest")))));
        let mut translation = crate::translation::MockTranslation::new();
        translation
            .expect_translate()
            .withf(|_, kind| kind == &TranslationKind::Shakespeare)
            .times(1)
            .returning(|_, _| Err(TranslationError::new(anyhow!("error"))));
        let app_state = App::new(Arc::new(pokemons), Arc::new(translation));

        let translated = app_state
            .get_translated_pokemon(pokemon_name)
            .await
            .unwrap();

        check!(translated == Some(pokemon(Habitat::other("forest"))));
    }

    fn pokemon(habitat: Habitat) -> Pokemon {
        Pokemon {
            name: "test".to_string(),
            description: Some("A test pokemon.".to_string()),
            habitat: Some(habitat),
            is_legendary: false,
        }
    }

    fn legendary_pokemon(habitat: Habitat) -> Pokemon {
        Pokemon {
            is_legendary: true,
            ..pokemon(habitat)
        }
    }
}
