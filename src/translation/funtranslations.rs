use anyhow::Context;

use crate::translation::{Translation, TranslationError, TranslationKind};

pub struct FunTranslations {
    base_url: reqwest::Url,
    client: reqwest::Client,
}

impl FunTranslations {
    pub fn new(base_url: reqwest::Url) -> Self {
        let client = reqwest::ClientBuilder::new()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .unwrap();
        Self { base_url, client }
    }
}

#[async_trait::async_trait]
impl Translation for FunTranslations {
    async fn translate(
        &self,
        text: &str,
        kind: TranslationKind,
    ) -> Result<String, TranslationError> {
        let endpoint = match kind {
            TranslationKind::Yoda => "yoda.json",
            TranslationKind::Shakespeare => "shakespeare.json",
        };

        let res = self
            .client
            .post(
                self.base_url
                    .join("/translate/")
                    .expect("valid url")
                    .join(endpoint)
                    .context("failed to build FunTranslations url")?,
            )
            .form(&[("text", text)])
            .send()
            .await
            .context("failed to send translation request")?;
        let response_body: FunTranslationResponse = res
            .error_for_status()
            .context("FunTranslations API error")?
            .json()
            .await
            .context("failed to parse FunTranslations response")?;
        Ok(response_body.contents.translated)
    }
}

#[derive(serde::Deserialize, Debug)]
struct FunTranslationResponse {
    contents: FunTranslationContents,
}

#[derive(serde::Deserialize, Debug)]
struct FunTranslationContents {
    translated: String,
}

#[cfg(test)]
mod tests {
    use assert2::check;
    use mockito::Matcher;

    use crate::translation::{FunTranslations, Translation as _, TranslationKind};

    #[tokio::test]
    async fn yoda_translation() {
        let mut funtranslations_mock = mockito::Server::new_async().await;
        funtranslations_mock
            .mock("POST", "/translate/yoda.json")
            .match_body(Matcher::UrlEncoded(
                "text".into(),
                "Master Obiwan has lost a planet.".into(),
            ))
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(
                r#"{
                     "success": {
                         "total": 1
                     },
                     "contents": {
                         "translated": "Lost a planet,  master obiwan has.",
                         "text": "Master Obiwan has lost a planet.",
                         "translation": "yoda"
                     }
                 }"#,
            )
            .create();

        let funtranslations = FunTranslations::new(
            reqwest::Url::parse(&funtranslations_mock.url()).expect("failed to parse mockito url"),
        );

        let result = funtranslations
            .translate("Master Obiwan has lost a planet.", TranslationKind::Yoda)
            .await
            .expect("failed to call the api");

        check!(result == "Lost a planet,  master obiwan has.".to_string());
    }

    #[tokio::test]
    async fn shakespeare_translation() {
        let mut funtranslations_mock = mockito::Server::new_async().await;
        funtranslations_mock
            .mock("POST", "/translate/shakespeare.json")
            .match_body(Matcher::UrlEncoded(
                "text".into(),
                "You gave Mr. Tim a hearty meal, but unfortunately what he ate made him die.".into()
            ))
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(
                r#"{
                     "success": {
                         "total": 1
                     },
                     "contents": {
                         "translated": "Thee did giveth mr. Tim a hearty meal,  but unfortunately what he did doth englut did maketh him kicketh the bucket.",
                         "text": "You gave Mr. Tim a hearty meal, but unfortunately what he ate made him die.",
                         "translation": "shakespeare"
                     }
                 }"#,
            )
            .create();

        let funtranslations = FunTranslations::new(
            reqwest::Url::parse(&funtranslations_mock.url()).expect("failed to parse mockito url"),
        );

        let result = funtranslations
            .translate(
                "You gave Mr. Tim a hearty meal, but unfortunately what he ate made him die.",
                TranslationKind::Shakespeare,
            )
            .await
            .expect("failed to call the api");

        check!(result == "Thee did giveth mr. Tim a hearty meal,  but unfortunately what he did doth englut did maketh him kicketh the bucket.".to_string());
    }
}
