# NASA Wallpaper 🌌

Un'applicazione Rust che scarica l'immagine astronomica del giorno (APOD) da NASA e la imposta automaticamente come sfondo in GNOME/COSMIC.

## Caratteristiche

- 🌌 Scarica l'APOD NASA in modo completamente automatico
- 🖼️ Salva le immagini in `~/Immagini/NASA`
- 🖥️ Imposta lo sfondo su GNOME Desktop e COSMIC
- ⏱️ Tre modalità di esecuzione:
  - **Once**: Esecuzione singola
  - **Daemon**: Aggiornamento periodico (default 24h)
  - **OnStartup**: Avviamento al boot del sistema
- 🚀 Singolo eseguibile, zero dipendenze esterne

## Stack Tecnico

- **reqwest**: Download HTTP
- **scraper**: Parsing HTML dell'APOD
- **tokio**: Async runtime
- **dirs**: Risoluzione directory home
- **clap**: CLI arguments parsing
- **tracing**: Logging strutturato

## Compilation

```bash
cd /home/paolo/Proggetti/nasa-wallpaper-rs
cargo build --release
```

L'eseguibile compilato sarà in: `target/release/nasa-wallpaper`

## Utilizzo

### Esecuzione singola
```bash
./nasa-wallpaper once
```

### Daemon - Aggiornamento ogni 24 ore
```bash
./nasa-wallpaper daemon
```

### Daemon - Aggiornamento ogni 6 ore
```bash
./nasa-wallpaper daemon --interval-hours 6
```

### Al boot (Systemd)

1. Copia l'eseguibile in una directory di sistema:
```bash
sudo cp target/release/nasa-wallpaper /usr/local/bin/
```

2. Crea il file di servizio:
```bash
sudo nano /etc/systemd/user/nasa-wallpaper.service
```

3. Aggiungi il contenuto:
```ini
[Unit]
Description=NASA APOD Wallpaper Updater
After=graphical-session-started.target

[Service]
Type=oneshot
ExecStart=/usr/local/bin/nasa-wallpaper once
StandardOutput=journal
StandardError=journal

[Install]
WantedBy=default.target
```

4. Abilita il servizio:
```bash
systemctl --user daemon-reload
systemctl --user enable nasa-wallpaper.service
```

## Struttura Codice

- `main.rs` - Entry point, logica orchestrazione
- `apod.rs` - Download e parsing APOD NASA
- `wallpaper.rs` - Gestione file e impostazione sfondo
- `cli.rs` - Parsing argomenti da linea di comando

## Supporto Desktop

- ✅ GNOME (org.gnome.desktop.background)
- ✅ COSMIC (org.cosmic.desktop.background)
- 🔄 KDE Plasma (prossimamente)
- 🔄 XFCE (prossimamente)

## Troubleshooting

Se `gsettings` non funziona:
1. Verifica che GNOME/COSMIC sia installato
2. Esegui manualmente: `gsettings list-schemas | grep background`
3. Controlla i permessi sulla directory `~/Immagini/NASA`

## License

MIT
