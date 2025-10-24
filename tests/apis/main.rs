use mockito::ServerGuard;
use pokedex::{configuration::Config, server::Server};
use serde_json::json;
mod fixture;
mod pokemon;
mod translated;

pub struct TestServer {
    pub base_url: String,
    pub _handle: tokio::task::JoinHandle<std::io::Result<()>>,
}

impl TestServer {
    pub async fn new(mocks: &Mocks) -> TestServer {
        let localhost = "127.0.0.1".to_string();
        let config = Config {
            server_host: localhost.clone(),
            server_port: 0,
            pokemon_api_base_url: mocks.pokemon_species_base_url(),
            funtranslation_api_base_url: mocks.translations_base_url(),
        };

        let server = Server::try_new(config).await.unwrap();
        let base_url = format!("http://127.0.0.1:{}", server.port());
        let _handle = tokio::spawn(server.run());

        TestServer { base_url, _handle }
    }

    fn client(&self) -> reqwest::Client {
        reqwest::ClientBuilder::new()
            .timeout(std::time::Duration::from_secs(5))
            .build()
            .unwrap()
    }

    pub async fn get_pokemon(&self, name: &str) -> reqwest::Result<serde_json::Value> {
        let url = format!("{}/pokemon/{}", self.base_url, name);
        self.client()
            .get(&url)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn get_translated_pokemon(&self, name: &str) -> reqwest::Result<serde_json::Value> {
        let url = format!("{}/pokemon/translated/{}", self.base_url, name);
        self.client()
            .get(&url)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }
}

pub struct Mocks {
    server: ServerGuard,
}

impl Mocks {
    pub fn port(&self) -> u16 {
        self.server.socket_address().port()
    }
    pub fn base_url(&self) -> String {
        self.server.url()
    }

    pub fn builder() -> MocksBuilder {
        MocksBuilder::default()
    }

    pub fn pokemon_species_base_url(&self) -> reqwest::Url {
        format!("{}/poke-api/", self.base_url()).parse().unwrap()
    }

    pub fn translations_base_url(&self) -> reqwest::Url {
        format!("{}/fun-translations/", self.base_url())
            .parse()
            .unwrap()
    }
}

#[derive(Clone)]
pub struct MockResponse {
    status: usize,
    body: serde_json::Value,
}

impl MockResponse {
    pub fn not_found() -> Self {
        MockResponse {
            status: 404,
            body: json!({"error": "internal server error"}),
        }
    }
    pub fn ok(body: serde_json::Value) -> Self {
        MockResponse { status: 200, body }
    }
    pub fn internal_server_error() -> Self {
        MockResponse {
            status: 500,
            body: json!({"error": "internal server error"}),
        }
    }
}

impl From<serde_json::Value> for MockResponse {
    fn from(value: serde_json::Value) -> Self {
        MockResponse::ok(value)
    }
}

impl Default for MockResponse {
    fn default() -> Self {
        MockResponse {
            status: 404,
            body: json!("not found"),
        }
    }
}

#[derive(Default)]
struct Mock {
    path: &'static str,
    response: MockResponse,
}

#[derive(Default)]
pub struct MocksBuilder {
    pokemon_species: Mock,
    translations: Mock,
}

impl MocksBuilder {
    pub fn with_pokemon_species(
        mut self,
        path: &'static str,
        response: impl Into<MockResponse>,
    ) -> Self {
        self.pokemon_species = Mock {
            path,
            response: response.into(),
        };
        self
    }

    pub fn with_translations(
        mut self,
        path: &'static str,
        response: impl Into<MockResponse>,
    ) -> Self {
        self.translations = Mock {
            path,
            response: response.into(),
        };
        self
    }

    fn register_endpoint(
        &self,
        server: &mut mockito::ServerGuard,
        method: &str,
        endpoint_prefix: &str,
        mock: &Mock,
    ) {
        let pattern = mockito::Matcher::Regex(format!(r"{endpoint_prefix}/{}", mock.path));
        server
            .mock(method, pattern)
            .with_status(mock.response.status)
            .with_header("content-type", "application/json")
            .with_body(mock.response.body.to_string())
            .create();
    }

    pub async fn build(self) -> Mocks {
        let mut server = mockito::Server::new_async().await;

        self.register_endpoint(
            &mut server,
            "GET",
            "/poke-api/pokemon-species",
            &self.pokemon_species,
        );

        self.register_endpoint(
            &mut server,
            "POST",
            "/fun-translations/translate",
            &self.translations,
        );

        Mocks { server }
    }
}
