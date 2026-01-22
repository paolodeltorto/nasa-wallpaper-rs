# Esempi di utilizzo avanzato

## 🎯 Casi d'uso comuni

### Caso 1: Aggiornamento automatico al boot
```bash
systemctl --user enable nasa-wallpaper.service
systemctl --user start nasa-wallpaper.service
```

### Caso 2: Daemon con aggiornamento ogni 6 ore
```bash
# Modifica il file .service
nano /etc/systemd/user/nasa-wallpaper-daemon.service

# Cambia la linea ExecStart in:
# ExecStart=/usr/local/bin/nasa-wallpaper daemon --interval-hours 6

# Ricarica systemd
systemctl --user daemon-reload
systemctl --user restart nasa-wallpaper-daemon.service
```

### Caso 3: Esecuzione manuale dal cronjob
```bash
# Aggiungi al crontab
crontab -e

# Aggiungi questa linea (alle 6 del mattino):
0 6 * * * /usr/local/bin/nasa-wallpaper once >> ~/.cache/nasa-wallpaper.log 2>&1
```

### Caso 4: Integrazione con uno script personalizzato
```bash
#!/bin/bash
# script-custom.sh

# Scarica l'APOD
/usr/local/bin/nasa-wallpaper once

# Invia notifica desktop
WALLPAPER_DIR="$HOME/Immagini/NASA"
LATEST=$(ls -t "$WALLPAPER_DIR"/*.jpg 2>/dev/null | head -1)
TITLE=$(basename "$LATEST" | sed 's/-[0-9]*\.jpg//')

notify-send "🌌 NASA Wallpaper" "Sfondo aggiornato: $TITLE" \
    --icon="$LATEST" \
    --urgency=low \
    --expire-time=3000
```

---

## 🔍 Monitoraggio e Logging

### Visualizza i log in tempo reale
```bash
journalctl --user -u nasa-wallpaper.service -f
```

### Ultimi 50 log
```bash
journalctl --user -u nasa-wallpaper.service -n 50
```

### Log del daemon
```bash
journalctl --user -u nasa-wallpaper-daemon.service -f
```

### Salva i log su file
```bash
journalctl --user -u nasa-wallpaper.service > nasa-wallpaper.log
```

---

## 🛠️ Comandi di manutenzione

### Riavvia il servizio
```bash
systemctl --user restart nasa-wallpaper.service
systemctl --user restart nasa-wallpaper-daemon.service
```

### Disabilita temporaneamente
```bash
systemctl --user stop nasa-wallpaper-daemon.service
```

### Riabilita
```bash
systemctl --user start nasa-wallpaper-daemon.service
```

### Verifica lo stato
```bash
systemctl --user status nasa-wallpaper.service
systemctl --user status nasa-wallpaper-daemon.service
```

### Uninstall completo
```bash
# Disabilita i servizi
systemctl --user disable nasa-wallpaper.service
systemctl --user disable nasa-wallpaper-daemon.service

# Rimuovi i file
sudo rm /usr/local/bin/nasa-wallpaper
sudo rm /etc/systemd/user/nasa-wallpaper*.service

# Ricarica systemd
systemctl --user daemon-reload
```

---

## 🐛 Debug

### Esecuzione con verbose logging
```bash
RUST_LOG=debug /usr/local/bin/nasa-wallpaper once
```

### Testa il download manualmente
```bash
curl -s https://apod.nasa.gov/apod/astropix.html | grep -o 'image.*jpg' | head -1
```

### Verifica che gsettings funzioni
```bash
gsettings list-schemas | grep background
gsettings get org.gnome.desktop.background picture-uri
```

### Testa l'impostazione dello sfondo manualmente
```bash
gsettings set org.gnome.desktop.background picture-uri "file:///home/$USER/Immagini/NASA/2026-01-22-Esempio.jpg"
```

---

## 📊 Statistiche

### Conta quante immagini hai scaricato
```bash
ls ~/Immagini/NASA/*.jpg 2>/dev/null | wc -l
```

### Spazio occupato
```bash
du -sh ~/Immagini/NASA/
```

### Immagine più recente
```bash
ls -lt ~/Immagini/NASA/*.jpg 2>/dev/null | head -1
```

---

## 🚀 Performance

L'eseguibile compilato occupa solo **4.8 MB** e ha:
- **0** dipendenze di sistema (oltre libssl)
- **1** singolo file binario
- **<10ms** di startup time
- **~50MB RAM** durante l'esecuzione

---

## 🎓 Architettura tecnica

```
┌─────────────────────────────────────┐
│    NASA Wallpaper (4.8 MB binary)   │
├─────────────────────────────────────┤
│  main.rs - Orchestrazione          │
│  ├─ apod.rs (HTTP + HTML parsing) │
│  ├─ wallpaper.rs (File I/O)       │
│  └─ cli.rs (CLI args)             │
├─────────────────────────────────────┤
│  Dipendenze Runtime:                │
│  - reqwest/tokio (HTTP async)       │
│  - scraper (HTML DOM)               │
│  - gsettings CLI (sfondo)           │
└─────────────────────────────────────┘
```

---

## 📚 Risorse utili

- [APOD NASA API](https://apod.nasa.gov/)
- [Rust Book](https://doc.rust-lang.org/book/)
- [Tokio Async](https://tokio.rs/)
- [Systemd User Services](https://wiki.archlinux.org/title/Systemd/User)
