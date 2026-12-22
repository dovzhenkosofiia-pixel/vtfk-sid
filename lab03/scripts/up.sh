#!/usr/bin/env bash
set -euo pipefail

# 1. Мережа та том (ідемпотентно)
docker network inspect mission-net >/dev/null 2>&1 || docker network create mission-net
docker volume inspect mission-logs >/dev/null 2>&1 || docker volume create mission-logs

# 2. Видаляємо старі контейнери
docker rm -f storage >/dev/null 2>&1 || true
docker rm -f agent >/dev/null 2>&1 || true

# 3. storage — HTTP-сервер на 8000, віддає /data, з секретом через --env-file
docker run -d \
  --name storage \
  --network mission-net \
  -v mission-logs:/data \
  --env-file "$(dirname "$0")/../secrets.env" \
  python:3.12-slim \
  python3 -m http.server 8000 --directory /data

# 4. agent — фоновий процес, теж з томом
docker run -d \
  --name agent \
  --network mission-net \
  -v mission-logs:/data \
  python:3.12-slim \
  sleep infinity

sleep 1
