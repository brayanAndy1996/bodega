# Imagen del servidor: compila con Rust y corre sin privilegios en una imagen mínima.
FROM rust:1.97-slim-trixie AS compilar
WORKDIR /obra
ENV SQLX_OFFLINE=true
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/obra/target \
    cargo build --release --locked -p servidor \
    && cp target/release/servidor /usr/local/bin/servidor

FROM debian:trixie-slim
RUN groupadd --system servidor && useradd --system --gid servidor --no-create-home servidor
COPY --from=compilar /usr/local/bin/servidor /usr/local/bin/servidor
USER servidor
EXPOSE 8080
ENTRYPOINT ["servidor"]
