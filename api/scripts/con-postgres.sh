#!/usr/bin/env bash
# Levanta un PostgreSQL 16 vacío, ejecuta un comando y borra la base siempre.
#
#   scripts/con-postgres.sh cargo test --workspace
#
# PG_MODO=local usa los programas instalados; PG_MODO=docker usa la imagen.
# Sin PG_MODO: local si existe; si no, Docker.
set -euo pipefail

if [ "$#" -eq 0 ]; then
  echo "Uso: scripts/con-postgres.sh COMANDO..." >&2
  exit 2
fi

# Carpeta con initdb y pg_ctl de la versión 16; falla si no hay.
buscar_bin() {
  local carpeta initdb
  initdb="$(command -v initdb || true)"
  for carpeta in /usr/lib/postgresql/16/bin ${initdb:+"$(dirname "$initdb")"}; do
    if [ -x "$carpeta/pg_ctl" ] && "$carpeta/pg_ctl" --version | grep -q ' 16\.'; then
      echo "$carpeta"
      return 0
    fi
  done
  return 1
}

# Un puerto de 127.0.0.1 en el que nadie contesta.
puerto_libre() {
  local puerto
  while true; do
    puerto=$((20000 + RANDOM % 20000))
    if ! (exec 3<>"/dev/tcp/127.0.0.1/$puerto") 2>/dev/null; then
      echo "$puerto"
      return 0
    fi
  done
}

bin=""
modo="${PG_MODO:-}"
if [ "$modo" != docker ]; then
  bin="$(buscar_bin || true)"
  if [ -z "$modo" ]; then
    if [ -n "$bin" ]; then modo=local; else modo=docker; fi
  fi
fi

carpeta=""
contenedor=""

limpiar() {
  if [ -n "$contenedor" ]; then
    docker rm -f -v "$contenedor" >/dev/null 2>&1 || true
  fi
  if [ -n "$carpeta" ]; then
    como_postgres "$bin/pg_ctl" -D "$carpeta/datos" -m immediate stop >/dev/null 2>&1 || true
    rm -rf "$carpeta"
  fi
}
trap limpiar EXIT
trap 'exit 130' INT
trap 'exit 143' TERM HUP

# initdb y postgres se niegan a correr como root.
como_postgres() {
  if [ "$(id -u)" -eq 0 ]; then
    (cd "$carpeta" && runuser -u postgres -- "$@")
  else
    "$@"
  fi
}

case "$modo" in
local)
  if [ -z "$bin" ]; then
    echo "No encuentro PostgreSQL 16 instalado." >&2
    exit 1
  fi
  carpeta="$(mktemp -d /tmp/mb-pg.XXXXXX)"
  if [ "$(id -u)" -eq 0 ]; then
    chown postgres "$carpeta"
  fi
  if ! como_postgres "$bin/initdb" -D "$carpeta/datos" -U mb_migra --auth=trust \
    --encoding=UTF8 --locale=C.UTF-8 >"$carpeta/initdb.log" 2>&1; then
    cat "$carpeta/initdb.log" >&2
    exit 1
  fi
  # Otro proceso puede ocupar el puerto entre elegirlo y usarlo: se reintenta.
  arrancado=""
  for _ in 1 2 3; do
    puerto="$(puerto_libre)"
    if como_postgres "$bin/pg_ctl" -D "$carpeta/datos" -l "$carpeta/postgres.log" -w \
      -o "-p $puerto -c listen_addresses=127.0.0.1 -c unix_socket_directories=''" \
      start >/dev/null 2>&1; then
      arrancado=si
      break
    fi
  done
  if [ -z "$arrancado" ]; then
    echo "PostgreSQL no arrancó:" >&2
    cat "$carpeta/postgres.log" >&2
    exit 1
  fi
  ;;
docker)
  contenedor="mb-pg-$$-$RANDOM"
  docker run -d --name "$contenedor" \
    -e POSTGRES_USER=mb_migra -e POSTGRES_DB=postgres -e POSTGRES_HOST_AUTH_METHOD=trust \
    -p 127.0.0.1::5432 postgres:16.16 >/dev/null
  puerto="$(docker port "$contenedor" 5432/tcp | head -n 1)"
  puerto="${puerto##*:}"
  # Con -h se espera al servidor definitivo: el de arranque no escucha por TCP.
  listo=""
  for _ in $(seq 60); do
    if docker exec "$contenedor" pg_isready -h 127.0.0.1 -U mb_migra >/dev/null 2>&1; then
      listo=si
      break
    fi
    sleep 1
  done
  if [ -z "$listo" ]; then
    echo "PostgreSQL no arrancó:" >&2
    docker logs "$contenedor" >&2
    exit 1
  fi
  ;;
*)
  echo "PG_MODO debe ser local o docker." >&2
  exit 2
  ;;
esac

export DATABASE_URL="postgres://mb_migra@127.0.0.1:$puerto/postgres"
export SQLX_OFFLINE=true

codigo=0
"$@" || codigo=$?
exit "$codigo"
