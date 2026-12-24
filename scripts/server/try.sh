#!/usr/bin/env bash
# Shows that a server from 'skald build --server' works as a service and in a container: scripts/server/try.sh FOLDER
# It installs the service, speaks to it, updates it, packs its world, and takes it away again. Only for a computer that
# may be changed like that, such as the one of CI. Needs sudo, systemd and docker.
set -euo pipefail
cd "$1"
unit=(service/*.service)
name=$(basename "${unit[0]}" .service)

# Waits until the service has said something. $2: since when
said() {
    for _ in $(seq 40); do
        # Not -q: it stops reading early, and that would count as a failure of journalctl
        if sudo journalctl -u "$name" --since "$2" --no-pager | grep -- "$1" >/dev/null; then
            echo "It said: $1"
            return
        fi
        sleep 0.5
    done
    sudo journalctl -u "$name" --no-pager | tail -n 40
    echo "The service never said: $1" >&2
    exit 1
}
start=$(date '+%Y-%m-%d %H:%M:%S')
sudo sh install.sh
said '"open"' "$start"
echo 'return 20 + 22' | sudo tee "/run/$name.in"
said '"result".*42' "$start"
echo '/who' | sudo tee "/run/$name.in"
said '"answer"' "$start"

# An update keeps the settings and the world
echo 'tags = "kept"' | sudo tee -a "/etc/$name.toml"
sleep 1
again=$(date '+%Y-%m-%d %H:%M:%S')
sudo sh install.sh
said '"open"' "$again"
sudo grep -q kept "/etc/$name.toml"
sudo test -s "/var/lib/$name/world/world.save"
sudo sh "/opt/$name/backup.sh" /tmp/try-backup 2
pack=$(sudo sh -c 'ls /tmp/try-backup/world-*.tar.gz')
sudo tar -tzf "$pack" | grep '^world.save$'

sudo systemctl disable --now "$name.socket" "$name.service"
sudo rm -rf "/opt/$name" "/opt/$name.old" "/var/lib/$name" "/etc/$name.toml" /tmp/try-backup
sudo rm -f "/etc/systemd/system/$name."*
sudo systemctl daemon-reload

docker build -t skald-try .
docker compose config --quiet
docker run --rm skald-try --seconds 3 | grep '"open"'
docker rmi skald-try
echo "The server works as a service and in a container."
