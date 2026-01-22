# QUICK START

## 1️⃣ Compila il progetto
```bash
cargo build --release
```

## 2️⃣ Esecuzione veloce (una volta)
```bash
./target/release/nasa-wallpaper once
```

## 3️⃣ Imposta come daemon (aggiornamento ogni 24h)
```bash
./target/release/nasa-wallpaper daemon
```

## 4️⃣ Daemon ogni 6 ore
```bash
./target/release/nasa-wallpaper daemon --interval-hours 6
```

---

## 🚀 Installazione al boot (Systemd)

### Step 1: Copia l'eseguibile
```bash
sudo cp target/release/nasa-wallpaper /usr/local/bin/
sudo chmod +x /usr/local/bin/nasa-wallpaper
```

### Step 2: Installa il servizio
```bash
sudo cp nasa-wallpaper.service /etc/systemd/user/
systemctl --user daemon-reload
systemctl --user enable nasa-wallpaper.service
```

### Step 3: Avvia il servizio (opzionale)
```bash
systemctl --user start nasa-wallpaper.service
```

---

## 📁 File delle immagini

Le immagini vengono salvate in: `~/Immagini/NASA/`

Formato: `YYYY-MM-DD-[titolo].jpg`

---

## 📊 Architettura

```
nasa-wallpaper/
├── main.rs        ← Orchestrazione e logica principale
├── apod.rs        ← Download + parsing APOD NASA
├── wallpaper.rs   ← Gestione file e impostazione sfondo  
└── cli.rs         ← Parsing argomenti CLI
```

### Flusso di esecuzione:
1. **apod.rs** scarica la pagina HTML dall'APOD
2. Estrae titolo + URL immagine usando **scraper**
3. **wallpaper.rs** salva l'immagine in `~/Immagini/NASA/`
4. Chiama **gsettings** per impostare lo sfondo GNOME/COSMIC
5. **main.rs** gestisce il daemon con tokio async runtime

---

## 🔧 Troubleshooting

### ❌ Errore: "gsettings: comando non trovato"
Installa GNOME o COSMIC:
```bash
sudo apt install gnome-shell  # GNOME
sudo apt install cosmic-desktop  # COSMIC (Pop!_OS)
```

### ❌ Errore: "Impossibile trovare la directory Immagini"
Crea manualmente:
```bash
mkdir -p ~/Immagini/NASA
```

### ❌ L'immagine non cambia
Controlla i permessi:
```bash
ls -la ~/Immagini/NASA/
```

Verifica che gsettings funzioni:
```bash
gsettings get org.gnome.desktop.background picture-uri
```

### ⚠️ Il daemon non parte al boot
Verifica lo stato:
```bash
systemctl --user status nasa-wallpaper.service
journalctl --user -u nasa-wallpaper.service -n 50
```

---

## 📦 Dipendenze

- `reqwest 0.11` - HTTP client asincrono
- `tokio 1` - Async runtime
- `scraper 0.17` - HTML parsing
- `dirs 5` - Risoluzione directory
- `clap 4` - CLI args
- `tracing 0.1` - Logging

---

## ✨ Caratteristiche future

- [ ] Supporto KDE Plasma
- [ ] Supporto XFCE
- [ ] Cache locale con verifica ETag
- [ ] Geolocalizzazione (APOD da altri pianeti 🪐)
- [ ] Integrazione con Google Calendar per notifiche
- [ ] Configuration file personalizato

---

## 📄 License

MIT - Vedi LICENSE
