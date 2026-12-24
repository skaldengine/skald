{title}

A server for Linux without a graphics card, a screen or sound. It needs no packages beyond those of a usual Debian 12,
Ubuntu 22.04 or newer system.

Try it
  chmod +x server
  ./server --help
  ./server --world myworld

As a service that starts with the computer (systemd), also to update it
  sudo sh install.sh

In a container
  docker compose up -d

Open UDP port {port} in the firewall. Everything step by step:
https://vibec-studios.github.io/skald/docs/your-own-server.html
