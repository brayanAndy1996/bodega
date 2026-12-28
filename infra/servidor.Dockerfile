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
# uid fijo: docker-compose.yml (servicio clave) le da la clave con ese uid.
RUN groupadd --system --gid 10001 servidor && useradd --system --uid 10001 --gid servidor --no-create-home servidor
# Las fotos (spec 019). Un volumen vacío montado aquí nace con este dueño y estos permisos.
# El servidor no crea la carpeta.
RUN install -d -o servidor -g servidor -m 0700 /fotos
COPY --from=compilar /usr/local/bin/servidor /usr/local/bin/servidor
# Sin certificados, toda consulta por HTTPS (los nombres de Open Food Facts) falla.
COPY --from=compilar /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
USER servidor
EXPOSE 8080
ENTRYPOINT ["servidor"]
