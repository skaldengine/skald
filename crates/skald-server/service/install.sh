#!/bin/sh
# Installs {title} as a service, or updates it: sudo sh install.sh
# The world stays where it is in both cases, and so does /etc/{slug}.toml.
set -eu
cd "$(dirname "$0")"
to=/opt/{slug}

[ "$(id -u)" = 0 ] || { echo "This needs more rights: sudo sh install.sh" >&2; exit 1; }
command -v systemctl >/dev/null || { echo "There is no systemd here. Use the Dockerfile instead." >&2; exit 1; }
[ "$(pwd -P)" != "$to" ] || { echo "Copy the new folder somewhere else first, not into $to" >&2; exit 1; }

# First beside the old one: if the new program does not start here, nothing has changed
rm -rf "$to.new"
mkdir -p "$to.new"
cp -R . "$to.new"
chown -R root:root "$to.new"
chmod -R u=rwX,go=rX "$to.new"
chmod 755 "$to.new/server"
if ! "$to.new/server" --version; then
    rm -rf "$to.new"
    echo "The server does not start on this computer ($(uname -m)). Nothing was changed." >&2
    exit 1
fi

id {slug} >/dev/null 2>&1 || useradd --system --user-group --no-create-home --home-dir /var/lib/{slug} \
    --shell "$(command -v nologin || echo /usr/sbin/nologin)" {slug}
if [ ! -e /etc/{slug}.toml ]; then
    # A password may come into it
    install -m 640 -o root -g {slug} service/settings.toml /etc/{slug}.toml
fi
install -m 644 service/{slug}.service service/{slug}.socket /etc/systemd/system/
systemctl daemon-reload

# This saves the world and says goodbye to everybody
systemctl stop {slug}.service 2>/dev/null || true
rm -rf "$to.old"
[ ! -e "$to" ] || mv "$to" "$to.old"
mv "$to.new" "$to"
systemctl enable --now {slug}.socket {slug}.service

sleep 2
if ! systemctl --quiet is-active {slug}.service; then
    echo "The server ended at once. This is what it said:" >&2
    journalctl -u {slug}.service -n 20 --no-pager >&2
    exit 1
fi
cat <<T

{title} runs. It listens on UDP port {port}, unless /etc/{slug}.toml says something else.

What it says     journalctl -u {slug} -f
Tell it          echo /who | sudo tee /run/{slug}.in
Change it        sudo nano /etc/{slug}.toml && sudo systemctl restart {slug}
Back up          sudo sh $to/backup.sh /var/backups/{slug}
Become its host  look for "claim" in what it says, and send that command in the game
T
