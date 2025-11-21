use serde::{Deserialize, Serialize};
use reqwest;

#[derive(Debug, Serialize, Deserialize)]
pub struct WeatherResponse {
    pub temperature: f64,
    pub feels_like: f64,
    pub description: String,
    pub icon: String,
    pub humidity: i32,
    pub wind_speed: f64,
    pub city: String,
}

#[derive(Debug, Deserialize)]
struct OpenWeatherResponse {
    main: Main,
    weather: Vec<Weather>,
    wind: Wind,
    name: String,
}

#[derive(Debug, Deserialize)]
struct Main {
    temp: f64,
    feels_like: f64,
    humidity: i32,
}

#[derive(Debug, Deserialize)]
struct Weather {
    description: String,
    icon: String,
}

#[derive(Debug, Deserialize)]
struct Wind {
    speed: f64,
}

pub async fn fetch_weather(api_key: &str, lat: f64, lon: f64) -> Result<WeatherResponse, Box<dyn std::error::Error>> {
    let url = format!(
        "https://api.openweathermap.org/data/2.5/weather?lat={}&lon={}&appid={}&units=metric",
        lat, lon, api_key
    );

    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .send()
        .await?;

    if !response.status().is_success() {
        return Err(format!("Weather API returned status: {}", response.status()).into());
    }

    let data: OpenWeatherResponse = response.json().await?;

    Ok(WeatherResponse {
        temperature: data.main.temp,
        feels_like: data.main.feels_like,
        description: data.weather.first()
            .map(|w| w.description.clone())
            .unwrap_or_else(|| "Unknown".to_string()),
        icon: data.weather.first()
            .map(|w| w.icon.clone())
            .unwrap_or_else(|| "01d".to_string()),
        humidity: data.main.humidity,
        wind_speed: data.wind.speed,
        city: data.name,
    })
}
