mod funtranslations;

pub use funtranslations::FunTranslations;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum TranslationKind {
    Yoda,
    Shakespeare,
}

#[derive(thiserror::Error, Debug)]
#[error("Translation error: {0:#}")]
pub struct TranslationError(#[from] anyhow::Error);

#[mockall::automock]
#[async_trait::async_trait]
pub trait Translation {
    async fn translate(
        &self,
        text: &str,
        kind: TranslationKind,
    ) -> Result<String, TranslationError>;
}
