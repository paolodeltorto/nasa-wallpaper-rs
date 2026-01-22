use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "NASA Wallpaper")]
#[command(about = "Scarica l'APOD NASA e lo imposta come sfondo GNOME/COSMIC", long_about = None)]
pub struct Args {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Scarica e imposta lo sfondo una volta
    #[command(about = "Scarica e imposta lo sfondo una sola volta")]
    Once,

    /// Esegui come daemon con aggiornamento periodico
    #[command(about = "Esegui come daemon")]
    Daemon {
        /// Intervallo di aggiornamento in ore (default: 24)
        #[arg(short, long, default_value = "24")]
        interval_hours: u64,
    },

    /// Esegui al boot del sistema
    #[command(about = "Impostato per l'esecuzione al boot")]
    OnStartup,
}

impl Default for Args {
    fn default() -> Self {
        Args {
            command: Command::Once,
        }
    }
}
