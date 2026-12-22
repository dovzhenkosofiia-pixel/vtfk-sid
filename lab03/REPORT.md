# Звіт ЛР3 — Рівні 2 і 3

## Мережа та том
- Створено user-defined bridge-мережу `mission-net`.
- Створено том `mission-logs`, змонтований у `/data` в обидва контейнери.

## Рівень 2 — обмін даними через том
- Запис з `agent`: `docker exec agent sh -c 'echo "encrypted log data" > /data/mission.log'`
- Читання зі `storage`: `docker exec storage cat /data/mission.log` → `encrypted log data`
- Після `docker rm -f storage agent` дані збереглися: `docker run --rm -v mission-logs:/data alpine cat /data/mission.log` → `encrypted log data`

## Рівень 3 — передача секрету через --env-file
- Файл `lab03/secrets.env` (у `.gitignore`, не комітиться) містить `STORAGE_ACCESS_KEY=super_secret_key_lab03`.
- Перевірка всередині контейнера: `docker exec storage sh -c 'echo "$STORAGE_ACCESS_KEY"'` → `super_secret_key_lab03`
- Перевірка безпеки: `docker inspect storage --format '{{.Config.Cmd}}'` → `[python3 -m http.server 8000 --directory /data]` (ключа немає в команді запуску)



