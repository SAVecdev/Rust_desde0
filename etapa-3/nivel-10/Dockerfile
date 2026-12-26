# Primera parte: compilar. Esta imagen no se publica.
FROM rust:1.95-slim-trixie AS taller
RUN apt-get update && apt-get install -y --no-install-recommends gcc libc6-dev
WORKDIR /obra
COPY Cargo.toml Cargo.lock build.rs ./
COPY migraciones migraciones
COPY src src
RUN cargo build --release --locked

# Segunda parte: solo el programa.
FROM debian:trixie-slim
RUN useradd --system --uid 10001 biblioteca \
    && mkdir /datos && chown biblioteca /datos
COPY --from=taller /obra/target/release/biblioteca /usr/local/bin/biblioteca
USER biblioteca
ENV BIBLIOTECA_DIRECCION=0.0.0.0:3000 \
    BIBLIOTECA_BASE=sqlite:///datos/biblioteca.db
VOLUME /datos
EXPOSE 3000
CMD ["biblioteca"]
