# Compiles skald-server for Linux from these sources, also on Windows and macOS with Docker. In the folder of Skald:
#   docker build -f scripts/server/Dockerfile --output player .
# Then 'skald build --server linux' finds it. For servers with ARM processors add --platform linux/arm64.
# Ubuntu 22.04 on purpose: a program runs with the C library it was made with and all later ones, so also on Debian 12
FROM ubuntu:22.04 AS build
RUN apt-get update && apt-get install -y --no-install-recommends build-essential ca-certificates curl
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
ENV PATH=/root/.cargo/bin:$PATH
WORKDIR /skald
COPY Cargo.toml Cargo.lock ./
# Its flags leave out the inner checks of the C++ parts
COPY .cargo .cargo
COPY crates crates
RUN cargo build --locked --profile dist -p skald-server \
    && install -D target/dist/skald-server "/out/skald-server-linux-$(uname -m)" \
    && "/out/skald-server-linux-$(uname -m)" --version

FROM scratch
COPY --from=build /out /
