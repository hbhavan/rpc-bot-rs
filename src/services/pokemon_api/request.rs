use reqwest::Client;
use sea_orm::sea_query::{IdenList, value::prelude::serde_json};
use serde::{Deserialize, de::DeserializeOwned};

use crate::{data::{BotError, bot_err}, services::pokemon_api::{Named, Pokemon}};

pub async fn pokeapi_get<T: DeserializeOwned>(section: &str, id: u16) -> Result<T, BotError> {
    make_request(PokeApiRequestSingle { id }, section).await
}

pub async fn pokeapi_list<T: DeserializeOwned>(section: &str, offset: usize, limit: u8) -> Result<Vec<T>, BotError> {
    make_request(PokeApiRequestPage { offset, limit }, section).await
}

pub async fn pokeapi_first<T: DeserializeOwned>(section: &str) -> Result<PokeApiResponsePage<T>, BotError> {
    PokeApiRequestPage { offset: 0, limit: 1 }
        .make_request(section).await
}

async fn make_request<T, R, P>(pokeapi_transaction: P, section: &str) -> Result<R, BotError> 
where T: DeserializeOwned, P: PokeApiTransaction<T, R> {
    pokeapi_transaction
        .make_request(section).await
        .map(|r| P::get_results(r))
}

pub trait PokeApiTransaction<T: DeserializeOwned, R> {
    fn get_pokeapi_url(&self, section: &str) -> PokeApiUrl;

    fn get_results(response: T) -> R;

    async fn make_request(&self, section: &str) -> Result<T, BotError> {
        let client = Client::new();

        let url = self.get_pokeapi_url(section).0;

        println!("Making PokeAPI request to: {}", &url);

        let text = client
            .get(&url)
            .send().await?
            .text().await?;

        println!("PokeAPI result: {}", text);
            
        serde_json::from_str(&text)
            .map_err(bot_err)
    }
}

pub struct PokeApiRequestSingle {
    id: u16
}

pub struct PokeApiRequestPage {
    offset: usize,
    limit: u8
}

#[derive(Deserialize)]
pub struct PokeApiResponseSingle<T>(T);

#[derive(Deserialize)]
pub struct PokeApiResponsePage<T> {
    count: usize,
    next: Option<PokeApiUrl>,
    previous: Option<PokeApiUrl>,
    results: Vec<T>
}

#[derive(Clone, Deserialize)]
pub struct PokeApiUrl(String);


impl<T: DeserializeOwned> PokeApiTransaction<PokeApiResponseSingle<T>, T> for PokeApiRequestSingle {
    fn get_pokeapi_url(&self, section: &str) -> PokeApiUrl {
        PokeApiUrl::new(section, format!("{}", self.id).as_str())
    }

    fn get_results(response: PokeApiResponseSingle<T>) -> T {
        response.0
    }
}

impl<T: DeserializeOwned> PokeApiTransaction<PokeApiResponsePage<T>, Vec<T>> for PokeApiRequestPage {
    fn get_pokeapi_url(&self, section: &str) -> PokeApiUrl {
        PokeApiUrl::new(section, format!("?offset={}&limit={}", self.offset, self.limit).as_str())
    }

    fn get_results(response: PokeApiResponsePage<T>) -> Vec<T> {
        response.results
    }
}

impl PokeApiUrl {
    const BASE_URL: &str = "https://pokeapi.co/api/v2";

    fn new(section: &str, params: &str) -> Self {
        Self(format!("{}/{}/{}", Self::BASE_URL, section, params))
    }
}

impl<T: DeserializeOwned> PokeApiResponsePage<T> {
    pub fn count(&self) -> usize {
        self.count
    }

    pub fn next(&self) -> Option<&PokeApiUrl> {
        self.next.as_ref()
    }
    
    pub fn prev(&self) -> Option<&PokeApiUrl> {
        self.previous.as_ref()
    }
}

pub mod pokemon;
