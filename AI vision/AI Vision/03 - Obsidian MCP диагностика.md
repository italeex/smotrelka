# Obsidian MCP — диагностика и фикс

## Симптом

OpenCode не видит инструменты `obsidian`. В логах:

```
WARN message="mcp connect failed" server=obsidian status.status=failed
error="EPROTO: The TLS handshake failed. Does the server speak TLS on this port?"
```

## Что нашлось

1. Плагин **Local REST API with MCP** (5.5.2) стоял в старом хранилище `Documents/Obsidian/Печати / задачи`, не в новом `Projects/AI vision/AI vision`. Сервер на 27124 отдавал корень старого хранилища (`Задачи/`, `Система/`).
2. Новое хранилище вообще не имело `.obsidian/plugins` и `community-plugins.json`.
3. TLS: сервер самоподписанный, Bun (движок opencode) отказывается от рукопожатия. `NODE_TLS_REJECT_UNAUTHORIZED=0` помогает только node, не Bun.

## Сделано

- Плагин 5.6.0 распакован в `AI vision/.obsidian/plugins/obsidian-local-rest-api` (main.js, manifest.json, styles.css).
- `data.json`: HTTPS 27125, HTTP 27126, `enableInsecureServer: true`, свежий `apiKey`.
- `community-plugins.json`: `["obsidian-local-rest-api"]`.
- `~/.config/opencode/opencode.jsonc`: MCP `obsidian` переведён на `http://127.0.0.1:27126/mcp/`, Bearer-токен обновлён.

## Где застряло

Obsidian хранит «Restricted mode» не в файле хранилища, а в **localStorage** под ключом `enable-plugin-<appId>` (см. `main.js`: `isEnabled(){return localStorage.getItem(_k(this.app.appId))==="true"}`). Для нового хранилища флаг выключен, поэтому общинные плагины не грузятся: тестовый плагин `hello` тоже не загрузился, порты 27125/27126 не слушаются.

## Что нужно один раз

В Obsidian: **Settings → Community plugins → Turn on community plugins**, затем перезапуск. После этого плагин поднимется на 27125/27126 и MCP заработает.

Обходной путь без плагина: писать `.md` прямо в папку хранилища — Obsidian подхватывает файлы на лету. Именно так записаны эти заметки.
