use reqwest::Error;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GeocodingResponse {
    results: Vec<GeocodingResult>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GeocodingResult {
    pub latitude: f32,
    pub longitude: f32,
}

pub fn fetch_geocoding_data(name: &str, country: &str) -> Result<GeocodingResult, Error> {
    let url = "https://geocoding-api.open-meteo.com/v1/search";
    let params = [
        ("name", name.to_string()),
        ("countryCode", country.to_string()),
        ("count", "10".to_string()),
        ("language", "en".to_string()),
        ("format", "json".to_string()),
    ];
    let url = reqwest::Url::parse_with_params(url, &params).unwrap();
    let response = match reqwest::blocking::get(url) {
        Err(e) => return Err(e),
        Ok(resp) => resp,
    };

    let geocoding: GeocodingResponse = match response.json() {
        Err(e) => return Err(e),
        Ok(data) => data,
    };

    Ok(geocoding.results[0].clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fetch_geocoding_data() {
        let result = fetch_geocoding_data("Berlin", "DE");
        assert!(result.is_ok());
    }
}
