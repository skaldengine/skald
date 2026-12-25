FROM ubuntu:22.04 AS build
RUN apt-get update && apt-get install -y --no-install-recommends build-essential ca-certificates curl
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
ENV PATH=/root/.cargo/bin:$PATH
WORKDIR /skald
COPY Cargo.toml Cargo.lock ./
COPY .cargo .cargo
COPY crates crates
RUN cargo build --locked --profile dist -p skald-server \
    && install -D target/dist/skald-server "/out/skald-server-linux-$(uname -m)" \
    && "/out/skald-server-linux-$(uname -m)" --version

FROM scratch
COPY --from=build /out /
