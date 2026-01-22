use reqwest::Client;
use scraper::Html;
use std::error::Error;

const APOD_URL: &str = "https://apod.nasa.gov/apod/astropix.html";

pub async fn fetch_apod() -> Result<(Vec<u8>, String), Box<dyn Error>> {
    let client = Client::builder()
        .user_agent("Mozilla/5.0 (X11; Linux x86_64) NASA-Wallpaper-RS/0.1")
        .build()?;

    // Scarica la pagina HTML
    let response = client.get(APOD_URL).send().await?;
    let html_content = response.text().await?;

    // Parsa HTML
    let document = Html::parse_document(&html_content);

    // Estrae il titolo
    let title_selector = scraper::Selector::parse("b > a").map_err(|_| "Errore parsing titolo")?;
    let title = document
        .select(&title_selector)
        .next()
        .and_then(|el| el.text().next())
        .ok_or("Titolo non trovato")?
        .to_string();

    // Estrae URL immagine
    let img_selector = scraper::Selector::parse("img").map_err(|_| "Errore parsing immagini")?;
    let image_url = document
        .select(&img_selector)
        .find(|el| {
            el.value()
                .attr("src")
                .map(|src| src.contains("image") || src.ends_with(".jpg") || src.ends_with(".png"))
                .unwrap_or(false)
        })
        .and_then(|el| el.value().attr("src"))
        .ok_or("URL immagine non trovato")?;

    // Crea URL assoluto se relativo
    let full_image_url = if image_url.starts_with("http") {
        image_url.to_string()
    } else {
        format!("https://apod.nasa.gov/apod/{}", image_url)
    };

    // Scarica l'immagine
    tracing::info!("Scaricamento da: {}", full_image_url);
    let image_response = client.get(&full_image_url).send().await?;
    let image_data = image_response.bytes().await?.to_vec();

    Ok((image_data, title))
}
