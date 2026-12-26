# A server of your own

How a game that people [play together](networking.md) comes onto a small rented computer and stays there, step by step. You build the server where you make the game, also on Windows. The rented computer needs no graphics card, no screen and no Skald.

Use it for a game that is always open, where people come and go when the owner sleeps. For an evening with friends a [room](networking.md#rooms) needs no server at all, and for testing `skald host` on your own computer is the same program.

The automatic build of Skald installs such a server on Ubuntu 22.04, as a service and in a container. Nobody has kept one running for weeks yet. Tell us where it did not go as written here.

## What you need

- A game with a [`net.toml`](networking.md#nettoml), for example from `skald new mygame --kind arena`.
- A rented computer with Linux and an address of its own, often called VPS or cloud server. Take **Debian 12, Ubuntu 22.04 or something newer**. One processor core and 1 GB of memory are enough to begin with. A large world with many people needs more: `skald net sim --players 16 --seconds 30` prints how long the slowest step takes on your own computer, and it has to stay well below the length of a step, 16 ms at `tick = 60`.
- Upload: `players` × `budget` kB per second at most, so 16 people with the usual 64 kB/s need up to 8 Mbit/s.

You do not need one at all if a friend's computer is always on, or if the game ends when its host leaves. Then a [room](networking.md#rooms) is easier.

Below, `203.0.113.7` stands for the address of the rented computer, `you` for your name on it, and *The Quiet Mill* for your game. Its service is then called `the-quiet-mill-server`. The names for your own game are in the `README.txt` that comes with the server.

## 1. Build it

In the folder of the game, on your own computer:

```sh
skald build --server linux
```

For a computer with an ARM processor it is `--server linux-arm`. This takes `skald-server-linux-x86_64` from the folder `player/` of Skald. If the file is not there, the message says where to download it. With the sources of Skald you can also [make it yourself](#make-the-program-yourself).

The result is in `dist/The Quiet Mill Server Linux/`:

| | |
|---|---|
| `server` | The program. It opens no window and looks for no graphics card or sound device, and needs only the C and C++ libraries that every system has |
| `base.skp`, `skald.pack` | The game, without everything one only sees or hears |
| `install.sh` | Makes a service out of it, and updates it |
| `backup.sh` | Packs the world while the server runs |
| `service/` | The settings and the files for systemd that `install.sh` puts in place |
| `Dockerfile`, `compose.yaml` | The same as a [container](#in-a-container) |

## 2. Copy it over

In a terminal on your computer, Windows has `scp` as well:

```sh
scp -r "dist/The Quiet Mill Server Linux" you@203.0.113.7:mill
```

## 3. Open the port

The game uses one UDP port, 7461 or the `port` in `net.toml`. It has to be open in two places.

**On the computer itself.** Many systems have no firewall switched on, then there is nothing to do. If you use `ufw`, let yourself in first:

```sh
ssh you@203.0.113.7
sudo ufw allow OpenSSH
sudo ufw allow 7461/udp
sudo ufw enable
```

**At the company you rent from.** Many have a firewall of their own on their web page, under a name such as "Firewall" or "Security group". Add a rule for incoming **UDP**, port 7461, from everywhere. TCP is not needed, and choosing it by mistake is the usual reason why nobody can join.

## 4. Install it

```sh
cd mill
sudo sh install.sh
```

The script first starts the program once to see whether it runs here. Then it copies it to `/opt/the-quiet-mill-server`, makes a user of the same name that may do nothing else, and starts the service. From now on the server starts with the computer and comes back three seconds after a crash. It can write only into its own folder.

| | |
|---|---|
| `/opt/the-quiet-mill-server/` | The program and the game. Replaced with every update |
| `/etc/the-quiet-mill-server.toml` | Your settings. An update leaves them alone |
| `/var/lib/the-quiet-mill-server/world/` | The [world](worlds.md) and everybody who was ever in it |

What the server says:

```sh
journalctl -u the-quiet-mill-server -f
```

`"event":"open"` means that it runs. The address behind `join` is what others need:

```sh
skald play --join 203.0.113.7                     # you, from the folder of the game
"The Quiet Mill.exe" --join 203.0.113.7           # everybody with the finished game
```

Some companies give the computer an inner address. If the line shows one that begins with `10.` or `172.`, send the outer one instead and keep what comes after it.

## 5. Become its host

A new world belongs to nobody. The server prints a code once:

```sh
journalctl -u the-quiet-mill-server | grep claim
```

Join and send the command `claim CODE` in the game. From then on you may [ban people, save, restart and stop](worlds.md#who-may-do-what) from inside the game.

You can also speak to the server from the terminal. Answers appear in what it says:

```sh
echo /who | sudo tee /run/the-quiet-mill-server.in
echo "/ban Bob 7d" | sudo tee /run/the-quiet-mill-server.in
```

### What it says

One line of JSON for each thing that happens, so that a program can read it as well:

| Line | |
|---|---|
| `{"event":"open","game":…,"scene":…,"join":…,"world":{"name":…,"new":…,"people":…}}` | It runs. `join` is the address, `new` tells whether the world began just now, `people` how many were ever here |
| `{"event":"claim","code":…}` | The world has no host yet |
| `{"event":"room","join":"K7M2-…"}` | The relay has answered: the code of the [room](networking.md#rooms), with `room = true` |
| `{"event":"join","player":3,"name":"Ada"}`, `"leave"` | Somebody came or went |
| `"watch"`, `"unwatch"` | The same for somebody who only watches |
| `{"event":"restart"}` | After the command `restart` |
| `{"answer":…}` | The answer to a command that begins with `/` |
| `{"error":…}` | An error of a script. The same one is not repeated |

So `journalctl -u the-quiet-mill-server | grep '"join"'` is a list of who played when, and `grep '"error"'` what to repair before the next update.

## Settings

```sh
sudo nano /etc/the-quiet-mill-server.toml
sudo systemctl restart the-quiet-mill-server
```

The file lists the usual ones, each with a `#` in front that you remove. Every option of [`skald host`](networking.md#commands) works, without the dashes in front and with `_` instead of `-`:

```toml
name = "The mill, day and night"
password = "something long"
players = 16
port = 7461
```

An unknown name is an error, and the server says which one.

| Name | Default | |
|---|---|---|
| `name`, `tags` | name of the game, none | What the [lists of open games](networking.md#hosting-and-finding-games) show |
| `password` | none | Only whoever knows it may join |
| `players` | `players` of `net.toml` | Fewer than the game allows |
| `port` | that of `net.toml`, 7461 | UDP |
| `scene` | `start` of `game.toml` | The scene it begins with |
| `world` | set by the service | Folder of the [world](worlds.md) |
| `directory` | that of `net.toml` | List of open games it signs in to |
| `room`, `relay`, `relay_only` | false, none, false | Join by code instead of by address |
| `tokens` | none | File with a key: only who has a [token](networking.md#safety) from you may join |
| `local` | false | Only programs on this computer may join. For trying it out |
| `seconds` | none | Ends by itself after so long. For tests |
| `keep` | none | File for `store` alone, for a server without a world |

A second server for another game on the same computer needs only another `port`: `skald build --server linux` gives each game its own names.

## Update it

Players and server need the same version of the game, the engine compares the files. So build both, then copy the server into a new folder and install it like the first time:

```sh
skald build
skald build --server linux
scp -r "dist/The Quiet Mill Server Linux" you@203.0.113.7:mill-2
ssh -t you@203.0.113.7 "cd mill-2 && sudo sh install.sh"
```

The script saves the world, says goodbye to everybody and starts the new version. World and settings stay. If the new program does not start on this computer, the old one goes on running. The version before lies in `/opt/the-quiet-mill-server.old`. To go back:

```sh
sudo systemctl stop the-quiet-mill-server
sudo mv /opt/the-quiet-mill-server /opt/the-quiet-mill-server.new
sudo mv /opt/the-quiet-mill-server.old /opt/the-quiet-mill-server
sudo systemctl start the-quiet-mill-server
```

Use Skald 0.2.2 or newer, also for `skald host` and for games that players open themselves. 0.2.2 made servers, hosts and relays more robust: with older versions, a player who joined could stop a game for everybody.

The system itself wants updates too: `sudo apt update && sudo apt upgrade`, on Ubuntu and Debian also by itself with the package `unattended-upgrades`.

## Back it up

```sh
sudo sh /opt/the-quiet-mill-server/backup.sh
```

This packs the world into `/var/backups/the-quiet-mill-server/world-<date>.tar.gz` and keeps the last 14. The server can go on running. Every night:

```sh
printf '#!/bin/sh\nexec sh /opt/the-quiet-mill-server/backup.sh\n' | sudo tee /etc/cron.daily/the-quiet-mill-server
sudo chmod 755 /etc/cron.daily/the-quiet-mill-server
```

A small Debian may come without `cron`: `sudo apt install cron`.

A backup on the same computer does not help when that computer is gone. Fetch one now and then, the first line on the server and the second at home:

```sh
sudo install -m 600 -o "$USER" "$(sudo sh /opt/the-quiet-mill-server/backup.sh)" ~/world.tar.gz
scp you@203.0.113.7:world.tar.gz .
```

The file contains `server.key`, by which players recognise your server, and what everybody owns. Do not pass it on.

**To put one back:**

```sh
sudo systemctl stop the-quiet-mill-server
sudo mv /var/lib/the-quiet-mill-server/world /var/lib/the-quiet-mill-server/world.before
sudo mkdir /var/lib/the-quiet-mill-server/world
sudo tar -xzf /var/backups/the-quiet-mill-server/world-DATE.tar.gz -C /var/lib/the-quiet-mill-server/world
sudo chown -R the-quiet-mill-server: /var/lib/the-quiet-mill-server/world
sudo systemctl start the-quiet-mill-server
```

## In a container

If you already use Docker, you need neither `install.sh` nor systemd. In the copied folder:

```sh
docker compose up -d
docker compose logs -f
docker compose attach server          # then /who. Leave with Ctrl+P, Ctrl+Q
```

The world is in the volume `world`. The container uses the network of the computer directly, because otherwise all players would come from the same address: a ban would hit everybody, and `per_address` would let in only eight. The settings are the arguments behind `command` in `compose.yaml`. To update, copy the new folder over the old one and run `docker compose up -d --build`.

## A list of open games

So that players find your server without an address, run the list of open games. It is part of the same program and needs no game. The file `skald-server-linux-x86_64` from the folder `player/` of Skald is enough:

```sh
./skald-server-linux-x86_64 directory --web 8080 --title "Who plays The Quiet Mill" --only "mill=The Quiet Mill"
```

| | |
|---|---|
| UDP 7460 | Servers sign in here, and games ask here. `--port` chooses another one |
| `--web 8080` | The same list as a page for browsers, over TCP: names, tags, how many play, and a button that copies the address. Without it there is no page. `--web 127.0.0.1:8080` shows it only to this computer. One address gets at most 8 connections at a time, all together 64 |
| `--only NAME=TITLE` | Only this game may sign in. NAME is the name of its folder, TITLE what the page calls it. May come several times. Without it every game may, and the page cannot say which one it is |
| `--title TEXT` | Headline of the page |

Open UDP 7460 and, for the page, TCP 8080 in both firewalls. Then name the computer in two places:

- `directory = "203.0.113.7"` in `net.toml` of the game: `net.find()` then shows these games to players, and servers and hosts with `public = true` sign in. Without a page, that is all you need.
- Or `directory = "203.0.113.7"` in `/etc/the-quiet-mill-server.toml`: only this server signs in.

A server disappears from the list half a minute after it has ended. The list keeps nothing on disk and writes down no addresses of players. `http://203.0.113.7:8080/games.json` is the same list for programs, for example for a page of your own.

The page speaks plain `http`. For `https` with a name of your own put a web server in front, for example [Caddy](https://caddyserver.com), and start the list with `--web 127.0.0.1:8080`:

```console
games.example.org {
    reverse_proxy 127.0.0.1:8080
}
```

## A relay

For [rooms](networking.md#rooms) with a code, a third part of the same program:

```sh
./skald-server-linux-x86_64 relay
```

It needs UDP port 7459. One relay serves any number of games.

**Both of them as services.** Copy the program to `/usr/local/bin/skald-server`, make it executable with `chmod 755`, and write `/etc/systemd/system/skald-relay.service`. For the list it is the same with `directory --web 8080` behind the name:

```ini
[Unit]
Description=Relay for rooms
After=network-online.target

[Service]
ExecStart=/usr/local/bin/skald-server relay
DynamicUser=true
Restart=always

[Install]
WantedBy=multi-user.target
```

```sh
sudo systemctl daemon-reload
sudo systemctl enable --now skald-relay
```

## When something does not work

| | |
|---|---|
| Nobody can join, "nobody answers at this address" | Is the port open **for UDP** in both firewalls? `sudo ss -ulnp` on the server has to show `:7461`. Did you send the outer address? |
| "the files of the game differ", "the package '…' is … here and … on the server", "an older version of the engine", "a newer version of the engine" | Game and server were built from different states of the game, or with different versions of Skald. Build both again |
| "the game is full" | `players` in the settings, or in `net.toml`, which is the most the game allows |
| "that server runs another game" | The address is right, but another of your games answers there. Look at `port` |
| "too many players of that server share your address" | More than `per_address` people come from one house. For a school or a club write `per_address = 0` in `net.toml` |
| "this server does not let you in" | Somebody banned this person or their address: `/bans`, `/unban NAME` |
| "the password is wrong" | It has to be exactly the one in the settings, there in quotes |
| `This needs more rights: sudo sh install.sh` | |
| `There is no systemd here. Use the Dockerfile instead.` | A small system without services. See [In a container](#in-a-container) |
| `The server does not start on this computer (…). Nothing was changed.` | The lines above it say why: usually the wrong processor or a system that is too old |
| `The server ended at once. This is what it said:` | The last lines of the server follow. Usually the port is taken or a name in the settings is wrong |
| `… has no world.save that can be read. Is this the right folder?` | `backup.sh` ran before the first save, or without `sudo` |
| The service ends at once | `journalctl -u the-quiet-mill-server -n 50` ends with the reason. Usually a mistake in the settings, or the port belongs to another program |
| `version 'GLIBC_2.35' not found` | The system is too old. Take Ubuntu 22.04, Debian 12 or newer, or the container |
| `cannot execute binary file` | Wrong kind of processor. `uname -m` says `x86_64` or `aarch64`, the second one needs `--server linux-arm` |
| Everybody jerks when many play | `echo stats \| sudo tee /run/the-quiet-mill-server.in` prints lost packets, and in `sight_ms` and `send_ms` how much of a step went into them. `top` shows how busy the processor is. Lower `budget`, `send` or `tick`, see [Many players](networking.md#many-players). With dozens of people also give the network more room: `sudo sysctl -w net.core.rmem_max=4194304`, and the same line without `sudo sysctl -w` in `/etc/sysctl.d/90-skald.conf` to keep it |
| Players drift apart with `model = "rollback"` | There every computer calculates the whole match, and Windows and Linux are [not promised to stay equal](networking.md#rollback). Use a server on Linux with the default model |

## Make the program yourself

If you have built Skald from its sources, `skald build --server` on Linux compiles the server by itself. It needs only `build-essential` and Rust, none of the packages for sound and gamepads. On Windows and macOS Docker makes the program for Linux, in the folder of Skald:

```sh
docker build -f scripts/server/Dockerfile --output player .
```

Afterwards `skald build --server linux` finds it in `player/`. A program from somewhere else is named with `--program FILE`. Skald looks whether it is made for that system and belongs to the same version.

## What it costs

- **Memory and processor.** The server loads the scene without pictures and without sound. `skald net sim --players 16 --seconds 30` on your own computer shows the slowest step, and a rented core is often slower than yours: plan for twice as much.
- **Line.** `players` × `budget` kB per second upwards at most. Many companies count the traffic of a month: 8 people at 20 kB/s for four hours a day are about 70 GB in 30 days. `stats` shows what is really sent.
- **Disk.** The program, the game and the world. A backup is as large as the world, times 14.
- **Your time.** Updates of the system, and a copy of the backup at home now and then.

## Further

- [A world that stays](worlds.md): what is kept, who may do what
- [Playing together](networking.md): `net.toml`, rooms, many players, safety
- [Building the finished game](shipping.md)
