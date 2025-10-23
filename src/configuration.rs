#[derive(clap::Parser, Debug)]
pub struct Config {
    #[clap(long, default_value = "0.0.0.0")]
    pub server_host: String,
    #[clap(long, default_value = "3000")]
    pub server_port: u16,
    #[clap(long, default_value = "https://pokeapi.co/api/v2/")]
    pub pokemon_api_base_url: reqwest::Url,
    #[clap(long, default_value = "https://api.funtranslations.com")]
    pub funtranslation_api_base_url: reqwest::Url,
}
