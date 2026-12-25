#!/usr/bin/env bash
set -euo pipefail
cd "$1"
unit=(service/*.service)
name=$(basename "${unit[0]}" .service)

said() {
    for _ in $(seq 40); do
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
