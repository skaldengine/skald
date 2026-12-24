# {title} in a container: docker compose up -d
FROM debian:12-slim
RUN useradd --system --uid 10001 --no-create-home server && install -d -o server -g server -m 750 /world
COPY . /game
RUN chmod -R u=rwX,go=rX /game && chmod 755 /game/server && /game/server --version
USER server
WORKDIR /world
VOLUME /world
EXPOSE {port}/udp
ENTRYPOINT ["/game/server", "--world", "/world"]
