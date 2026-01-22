# NASA Wallpaper - Guida Installaione

## Step 1: Compilare

```bash
cargo build --release
```

## Step 2: Installare l'eseguibile

```bash
sudo cp target/release/nasa-wallpaper /usr/local/bin/
sudo chmod +x /usr/local/bin/nasa-wallpaper
```

## Step 3: Configurare Systemd

### Per esecuzione al boot (una volta)

```bash
sudo cp nasa-wallpaper.service /etc/systemd/user/
systemctl --user daemon-reload
systemctl --user enable nasa-wallpaper.service
```

### Per daemon continuativo

```bash
sudo cp nasa-wallpaper-daemon.service /etc/systemd/user/
systemctl --user daemon-reload
systemctl --user enable nasa-wallpaper-daemon.service
systemctl --user start nasa-wallpaper-daemon.service
```

## Step 4: Verificare

```bash
# Esecuzione manuale
nasa-wallpaper once

# Controllare i log del daemon
journalctl --user -u nasa-wallpaper-daemon -f
```

## Comandi Utili

```bash
# Avviare il daemon
systemctl --user start nasa-wallpaper-daemon

# Fermare il daemon
systemctl --user stop nasa-wallpaper-daemon

# Riavviare il daemon
systemctl --user restart nasa-wallpaper-daemon

# Stato del daemon
systemctl --user status nasa-wallpaper-daemon

# Log in tempo reale
journalctl --user -u nasa-wallpaper-daemon -f
```

## Disinstallazione

```bash
systemctl --user disable nasa-wallpaper.service
systemctl --user disable nasa-wallpaper-daemon.service
rm /etc/systemd/user/nasa-wallpaper*.service
sudo rm /usr/local/bin/nasa-wallpaper
systemctl --user daemon-reload
```
