mod apod;
mod cli;
mod wallpaper;

use clap::Parser;
use std::time::Duration;
use tokio::time::interval;
use tracing::{error, info};

#[tokio::main]
async fn main() {
    // Inizializza tracing
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    let args = cli::Args::parse();

    match args.command {
        cli::Command::Once => {
            if let Err(e) = fetch_and_set_wallpaper().await {
                error!("Errore: {}", e);
                std::process::exit(1);
            }
        }
        cli::Command::Daemon { interval_hours } => {
            run_daemon(interval_hours).await;
        }
        cli::Command::OnStartup => {
            info!("Impostazione wallpaper al boot...");
            if let Err(e) = fetch_and_set_wallpaper().await {
                error!("Errore: {}", e);
            }
        }
    }
}

async fn fetch_and_set_wallpaper() -> Result<(), Box<dyn std::error::Error>> {
    info!("Download dell'APOD NASA...");
    let (image_data, title) = apod::fetch_apod().await?;

    info!("Salvataggio dell'immagine...");
    let path = wallpaper::save_image(image_data, &title).await?;

    info!("Impostazione dello sfondo...");
    wallpaper::set_gnome_wallpaper(&path)?;

    info!("Sfondo impostato con successo: {}", title);
    Ok(())
}

async fn run_daemon(hours: u64) {
    let duration = Duration::from_secs(hours * 3600);
    let mut interval = interval(duration);

    info!("Daemon avviato - aggiornamento ogni {} ore", hours);

    loop {
        interval.tick().await;
        match fetch_and_set_wallpaper().await {
            Ok(_) => info!("Aggiornamento automatico completato"),
            Err(e) => error!("Errore durante l'aggiornamento: {}", e),
        }
    }
}
