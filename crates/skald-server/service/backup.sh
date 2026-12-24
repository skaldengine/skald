#!/bin/sh
# Packs the world of {title} while it runs: sudo sh backup.sh [FOLDER] [HOW MANY TO KEEP]
#
# world.save comes first on purpose. What people own is written before the world, so everything that is packed after it
# is at least as new, and the server goes back to the save before where a file is newer than the world.
set -eu
from=${WORLD:-/var/lib/{slug}/world}
to=${1:-/var/backups/{slug}}
keep=${2:-14}

[ -r "$from/world.save" ] || { echo "$from has no world.save that can be read. Is this the right folder?" >&2; exit 1; }
mkdir -p "$to"
chmod 700 "$to"
name=$to/world-$(date -u +%Y-%m-%d_%H-%M-%S).tar.gz
set -- world.save
[ ! -e "$from/world.bak" ] || set -- "$@" world.bak
[ ! -e "$from/server.key" ] || set -- "$@" server.key
set -- "$@" players
# 1 only means that a file changed meanwhile, which is meant to happen
tar -czf "$name.part" -C "$from" "$@" || [ $? = 1 ]
gzip -t "$name.part"
mv "$name.part" "$name"

# The oldest ones go. The names sort by date
ls -1 "$to"/world-*.tar.gz | sort -r | tail -n +$((keep + 1)) | while read -r old; do rm -f "$old"; done
echo "$name"
