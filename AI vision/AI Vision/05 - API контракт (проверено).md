# API движка Cactus — проверено на месте

Дата: 2026-12-15. Источники: `cactus.h`, клиент `cactus_compute-4.3.1` (mirage.py, runtime.py, fetch.py), real прогон на этой машине.

## Возвращаемые коды

- `cactus_load(bytes, n)`: `0` успех, `<0` ошибка.
- `cactus_models()`: битовая маска; `& 4` = CACTUS_VISION (Mirage).
- `cactus_describe(...)`: `>=0` — число сгенерированных токенов (**не байт**); `<0` — ошибка.
- `cactus_last_error()`: валиден при `<0`, текст на английском.

## Буфер вывода

- `out` — NUL-terminated строка, `out_capacity` в байтах.
- Мало места: rc `<0`, `last_error` = `output buffer is too small: 3699 bytes needed`.
- Рабочая стратегия: буфер 16 МБ (как в клиенте). На всякий случай — grow-retry по regex `(\d+) bytes needed`.
- Для формы с 4 полями ответ был 3–6 токенов и ~200 байт; обычный describe — 264 токена, 3697 байт.

## Опции `cactus_describe(rgb, w, h, options_json, language, keywords, out, cap)`

- `options_json` — объект: `sections`, `fields`, `conf`, `text_conf`, `max_objects`, `max_text_lines`, `max_tokens`, `mask_format`, `form`. `{}` = дефолты.
- `language` — `NULL` = автоопределение. Явно: `en de fr es it nl pl`. Строка `"auto"` → ошибка `unsupported language: auto`. Неизвестный код → ошибка.
- `keywords` — `NULL` или UTF-8 строка.
- Неизвестная опция → `<0`, `invalid options: ...`.

### mask_format

| значение | форма `mask` |
|---|---|
| `largest` (дефолт) | плоский `[x0,y0,x1,y1,...]` — один контур |
| `merged` | плоский массив — объединённый контур |
| `polygons` | `[[x0,y0,...],[...]]` — массив контуров |
| `bitmap` | `{"size":[H,W],"counts":[...]}` — RLE |

`"rle"` НЕ существует (это была ошибка ранних заметок).

## Формат результата (дефолт `{}`)

```json
{
  "scene": { "setting": "...", "background": "...", "lighting": "...", "...": "..." },
  "objects": [{
    "id": 4, "name": "stop sign",
    "bbox": [x1, y1, x2, y2],          // 0..1000, абсолютные углы
    "score": 0.644,                     // 0..1
    "mask": [x,y, ...],                 // формат = mask_format
    "position": "center",
    "description": { "color": "red", "shape": "octagonal" }
  }],
  "regions": [],
  "text": [{ "string": "ARRÉT", "bbox": [x1,y1,x2,y2], "score": 0.857 }],
  "relations": [{ "subject": 4, "predicate": "attached_to", "object": 2 }],
  "events": [],
  "reasoning": "lang: en | ... | cannot know ..."
}
```

Важно: `id` НЕ уникален по объектам — одна сущность с несколькими экземплярами (два дерева) делит `id`. Связи (`relations`) ссылаются на `id`.

## Формы (`form`)

- choice: `{"enum": ["stop", "yield"]}` → `{"value": "stop"|null, "probabilities": {"stop":p,"yield":p,"-":p}}`; ключ `"-"` — вероятность «ничего не подходит».
- count: `{"type": "integer", "minimum": 0, "maximum": 5}` → `{"value": 0, "probabilities": {"0":p,...,"5":p}}`.
- text и box: синтаксис НЕ подтверждён (проверить в M2/M3). `{"type":"text"}`, `{"type":"box"}`, `{"type":"bbox"}` отвергаются.

## Изображение

- Вход: packed RGB, 8 бит, длина = `w*h*3`. Любой размер.
- Движок сам ресайзит к 512 px внутри. Звать ресайз не нужно.
- EXIF-ориентацию применяет ВЫЗЫВАЮЩИЙ (клиент делает `ImageOps.exif_transpose` до `convert("RGB")`). Порядок каналов — RGB (не BGR).

## Загрузка и потоки

- `cactus_load` копирует данные: клиент читает файл, передаёт в load и сразу роняет буфер. Хранить `Vec` после load не нужно.
- Можно звать load повторно для смены модели.
- Все вызовы клиента под одним глобальным `RLock` → движок не реентерабелен. Нужен `Mutex`.
- `cactus_set_threads(n)` глобальный, `0` = авто.

## Скачивание артефактов (для `fetch-model`)

- Веса: HF `Cactus-Compute/mirage`, revision `76c1e9e53381aca8fc3843c636216c96ff220122`, файл `mirage.cact`, sha256 `4249a0f7515272ff76b9414bec17d7e7daf84b15b66c7fb4f17fce1e66f9f237`, Apache-2.0.
- Движок: HF `Cactus-Compute/cactus`, revision `7a7cdaecce37d83bea9060a1b8be81daba02c00c`, `releases/4.2.2/manifest.json` sha256 `bf121e6c66e933b0a310d39e36606509aff1e1aa4ff63aa7544683ee32b5e1a7`, wheel `releases/4.2.2/python/cactus_runtime-4.2.2-py3-none-win_amd64.whl`, из него `cactus/libcactus.dll`.
- Паковать в репозиторий не нужно/нельзя — качать и сверять sha256 при первом запуске.

## Зависимости libcactus.dll

Только `KERNEL32.dll` и UCRT (`api-ms-win-crt-*`). MSVC redistributable, OpenMP, pthread НЕ нужны. На Windows 10/11 UCRT системный.
