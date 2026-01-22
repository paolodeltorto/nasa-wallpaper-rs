use chrono::Local;
use dirs::picture_dir;
use std::error::Error;
use std::path::PathBuf;
use std::process::Command;
use tokio::fs;

pub async fn save_image(image_data: Vec<u8>, title: &str) -> Result<PathBuf, Box<dyn Error>> {
    // Crea directory NASA/Immagini se non esiste
    let mut image_dir = picture_dir().ok_or("Impossibile trovare la directory Immagini")?;
    image_dir.push("NASA");

    fs::create_dir_all(&image_dir).await?;

    // Genera nome file con data
    let date = Local::now().format("%Y-%m-%d");
    let filename = format!("{}-{}.jpg", date, sanitize_filename(title));
    let file_path = image_dir.join(&filename);

    // Salva l'immagine
    fs::write(&file_path, image_data).await?;

    tracing::info!("Immagine salvata in: {}", file_path.display());

    Ok(file_path)
}

pub fn set_gnome_wallpaper(path: &std::path::Path) -> Result<(), Box<dyn Error>> {
    let path_str = path.to_str().ok_or("Impossibile convertire il path")?;

    let file_uri = format!("file://{}", path_str);

    // Imposta lo sfondo in GNOME
    let _ = Command::new("gsettings")
        .args(&[
            "set",
            "org.gnome.desktop.background",
            "picture-uri",
            &file_uri,
        ])
        .output();

    // Imposta anche la modalità scura per GNOME 42+
    let _ = Command::new("gsettings")
        .args(&[
            "set",
            "org.gnome.desktop.background",
            "picture-uri-dark",
            &file_uri,
        ])
        .output();

    // Prova dconf per sincronizzazione
    let _ = Command::new("dconf")
        .args(&[
            "write",
            "/org/gnome/desktop/background/picture-uri",
            &format!("'{}'", file_uri),
        ])
        .output();

    // **COSMIC (Pop!_OS)**: Scrivi direttamente nel file di configurazione
    set_cosmic_wallpaper(path_str)?;

    tracing::info!("Sfondo impostato: {}", path_str);
    Ok(())
}

fn set_cosmic_wallpaper(path_str: &str) -> Result<(), Box<dyn Error>> {
    use std::fs;

    let cosmic_config = dirs::config_dir()
        .ok_or("Impossibile trovare ~/.config")?
        .join("cosmic/com.system76.CosmicBackground/v1/all");

    if cosmic_config.exists() {
        // Leggi il contenuto attuale
        let current_config = fs::read_to_string(&cosmic_config)?;

        // Sostituisci il percorso della sorgente (source: Path("..."))
        let updated_config = regex::Regex::new(r#"source: Path\("[^"]*"\)"#)?
            .replace(&current_config, format!(r#"source: Path("{}")"#, path_str))
            .to_string();

        // Scrivi il nuovo contenuto
        fs::write(&cosmic_config, updated_config)?;
        tracing::info!("Configurazione COSMIC aggiornata");
    }

    Ok(())
}

fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            _ => c,
        })
        .collect::<String>()
        .chars()
        .take(100)
        .collect()
}
