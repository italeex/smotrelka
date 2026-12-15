# AI Vision — design

Дата: 2026-12-15. Статус: на утверждении.

## 1. Intent

Локальное приложение на Rust для модели Cactus Mirage: принимать изображение из разных источников, прогонять модель на своей машине и показывать структурированный результат (сцена, объекты с боксами и масками, OCR, отношения, reasoning, решения по форме). Первый запуск — Windows 11 + RTX 3050; позже — другие машины, в том числе без GPU.

## 2. Why now / цель

Mirage даёт «всё в одном» (VLM + OCR + детекция + сегментация + decision) на 51M параметров и 22 МБ. Официальный движок уже работает локально (~0.92 с на кадр на CPU), но у него нет ни интерфейса, ни источников изображения. Нужен фреймворк, который закрывает эту дырку и остаётся живым при смене бэкенда или железа.

## 3. Goals

- G1. Источники изображения: файл, папка, веб-камера, видеофайл, сетевой поток (RTSP/HTTP), экран.
- G2. Полный набор возможностей модели: sections/fields/conf, форматы масок, языки (en/de/fr/es/it/nl/pl), формы (enum / integer range / text / ссылка на бокс).
- G3. UI с превью и оверлеями: боксы, подписи, маски, текст, отношения.
- G4. Headless-режимы: CLI (один кадр, папка, поток) и HTTP API.
- G5. Адаптация: конфиг, выбор бэкенда и устройства, без жёстко прописанных путей; переносимость на Linux/macOS и на другое железо.
- G6. Внятная деградация: нет DLL/весов/камеры — сообщение, а не паника.

## 4. Non-goals

- N1. Обучение/файнтюн модели.
- N2. Свой tokenizer и свой парсер `mirage.cact`.
- N3. Realtime 30 FPS: модель на CPU ~1 кадр/с.
- N4. Мобильные сборки в v1.

## 5. Anti-goals

- A1. UI, прибитый к одному бэкенду.
- A2. Абсолютные пути и виндовые костыли в ядре.
- A3. Свой велосипед там, где есть крейт (декодирование видео, камера, GUI).
- A4. «Умные» фичи без запроса: трекинг объектов между кадрами, база результатов, автозагрузка моделей из интернета без команды.

## 6. Constraints

- C1. Движок Cactus 4.2.2 — CPU-only; GPU в v1 не используется.
- C2. Визуальный энкодер Mirage закрыт; альтернатива — только FFI.
- C3. Модель отдаёт JSON; боксы в шкале 0..1000.
- C4. Windows 11 + MSVC toolchain; Rust stable.
- C5. `cactus_describe` не потокобезопасен (движок грузит одну модель глобально) — инференс сериализуется.

## 7. Approaches

1. Чистый Rust + wgpu (GPU сразу). Отброшено: визуальный энкодер не опубликован, риск месяцами не получить валидный forward.
2. Только FFI, монолит. Отброшено: нет пути к GPU и другим движкам.
3. **Гибрид (выбран):** Rust-каркас с трейтами `Backend` и `FrameSource`; v1 — FFI к `libcactus.dll`; v2 — свой бэкенд на wgpu за тем же трейтом.

## 8. Architecture

Workspace, 5 крейтов:

```
crates/core      типы, трейты, конфиг, маппинг опций, геометрия
crates/cactus    бэкенд FFI (libloading), поиск артефактов, сериализация опций
crates/sources   file, folder, webcam (nokhwa), video/stream (ffmpeg-sidecar), screen (xcap)
crates/ui        egui/eframe приложение, оверлеи, панель результата
crates/cli       clap CLI + axum HTTP сервер (headless)
```

### 8.1 Ключевые типы

```rust
pub struct Frame { pub width: u32, pub height: u32, pub rgb: Vec<u8>, pub seq: u64 }

pub trait FrameSource {
    fn info(&self) -> SourceInfo;                 // имя, размер, fps/hint
    fn next_frame(&mut self) -> Result<Frame>;    // блокирующее чтение
}

pub trait Backend {
    fn describe(&self, frame: &Frame, opts: &DescribeOptions) -> Result<VisionResult>;
    fn name(&self) -> &'static str;
}
```

`VisionResult` — типизированный, с `#[serde(flatten)] extra: Map<String, Value>` для неизвестных полей: `scene`, `objects: Vec<Object>`, `text: Vec<TextLine>`, `relations`, `reasoning`, `form`.

`Object { id, name, bbox: Bbox, score, mask: Option<Mask>, attributes, position }`, `Bbox` в 0..1000 + конверсия в пиксели кадра.

### 8.2 Бэкенд cactus

- `libloading` грузит `libcactus.dll` по пути из конфига (по умолчанию ищет рядом с exe, в `AIVISION_DLL`, в кэше).
- Ровно один `Load` на процесс: `cactus_load(bytes, len)`; проверка `cactus_models() & 4`.
- `describe` = RGB байты + JSON опций + язык → буфер, `serde_json`.
- Ошибки движка — через `cactus_last_error()`.
- Инференс под `Mutex` (C5).

### 8.3 Источники

- `file`: декодирование `image`, EXIF-поворот.
- `folder`: очередь файлов, курсор, обработка по одному.
- `webcam`: `nokhwa` (MediaFoundation на Windows), выбор индекса/разрешения.
- `video`/`stream`: `ffmpeg-sidecar` (ffmpeg скачивается командой `aivision fetch-ffmpeg`), кадры через pipe, для потока — drop-latest стратегия.
- `screen`: `xcap`, захват монитора/окна.

Каждый источник реализует `FrameSource`, поэтому UI и CLI про них не знают.

### 8.4 UI (egui)

- Левый столбец: выбор источника (tabs), параметры (камера/путь/URL), кнопка «снять кадр», авто-режим для потоков с интервалом.
- Центр: кадр + оверлеи (боксы, подписи, полигоны масок, текст), переключатели слоёв.
- Правый столбец: вкладки JSON / Объекты / Текст / Форма (конструктор формы: enum, integer min/max, текст, bbox-ref), язык, sections/fields, conf.
- Нижняя строка: время инференса, размер кадра, бэкенд.

### 8.5 CLI и API

```
aivision describe <path> [--json] [--form form.json]
aivision watch --source webcam:0 --interval 1000
aivision serve --port 7070            # POST /describe (image bytes), GET /health
aivision gui
aivision fetch-model                  # скачать mirage.cact + libcactus.dll в кэш
```

### 8.6 Конфиг

`config.toml` + env `AIVISION_CONFIG`, CLI-флаги поверх:

```toml
[backend]
kind = "cactus"            # cactus | rust (позже)
dll = ""                   # пусто = поиск по умолчанию
weights = ""               # пусто = кэш

[inference]
language = "auto"          # "auto" = не задавать (NULL-автоопределение); иначе en/de/fr/es/it/nl/pl
sections = ["scene", "objects", "text", "relations", "reasoning"]
fields = ["bbox", "score", "mask"]
mask_format = "polygons"   # largest | merged | polygons | bitmap
conf = 0.5
text_conf = 0.5

[ui]
overlay_masks = true
max_fps = 1.0
```

### 8.7 Адаптация под другие машины

- Никаких абсолютных путей в коде: поиск по env, рядом с бинарём, в кэше платформы (`directories`).
- Бэкенд выбирается конфигом; добавление нового = новый крейт + `impl Backend`.
- `aivision doctor`: печатает найденные DLL, веса, камеры, ffmpeg, версию движка.
- Цели сборки: `x86_64-pc-windows-msvc` (основная), `x86_64-unknown-linux-gnu` (после v1).

## 9. Что решено мной (можно оспорить)

- GUI — egui, не Tauri: проще рисовать оверлеи и текстуры, один бинарь, нет webview.
- Видео — через `ffmpeg-sidecar`, не `ffmpeg-next`: не нужен локальный ffmpeg SDK при сборке.
- Формы — конструктор в UI + файл формы в CLI; генератор форм «из документа» не делаем.
- Результаты не сохраняются в БД; экспорт в JSON/JSONL по кнопке и флагом CLI.

## 10. Testing

- Юнит: маппинг `DescribeOptions` → JSON (порядок полей формы сохраняется), конверсия bbox 0..1000 ↔ пиксели, парсинг полигонов, загрузка конфига с дефолтами.
- Интеграционный (ignored, нужен движок): `describe` на тестовом кадре, проверка непустых `objects`/`text`.
- Smoke CLI: `describe` без модели возвращает понятную ошибку (код 2), не паникует.

## 11. Milestones

- M1: workspace, core-типы, бэкенд cactus, CLI `describe` на файле. Проверка: JSON на тестовом фото.
- M2: источники folder/webcam/video/stream/screen + `watch`.
- M3: egui UI с оверлеями и панелью результата.
- M4: HTTP API, `doctor`, `fetch-model`, конфиг, README, упаковка.
- M5 (отдельный трек): wgpu-бэкенд, сверка выходов с эталоном cactus.

## 12. Risks

- R1. Закрытый движок = единственный поставщик инференса; при поломке обновления остаёмся на текущей версии (4.2.2 фиксируется в конфиге/кэше).
- R2. `nokhwa` на Windows капризна к драйверам; fallback — video-источник через ffmpeg (dshow).
- R3. Потоки требуют ffmpeg: без него источник отключён с сообщением.
- R4. 1 FPS на CPU: UI обязан не блокироваться (инференс в рабочем потоке, drop-latest).
- R5. wgpu-порт может не сойтись численно: остаётся как эксперимент, не как обещание.

## 13. Проверенный контракт движка (2026-12-15)

Полные детали — в заметке хранилища `05 - API контракт (проверено)`. Кратко, что фиксируется в коде:

- Коды: `load` 0/<0; `describe` `>=0` = число токенов, `<0` = ошибка; текст в `cactus_last_error()`. Это НЕ байты.
- Буфер: NUL-terminated, 16 МБ по умолчанию; grow-retry по `(\d+) bytes needed`.
- `language`: NULL = авто. Строка `"auto"` — ошибка. Только `en de fr es it nl pl`.
- `mask_format`: `largest` (дефолт) | `merged` | `polygons` | `bitmap` (RLE `{size:[H,W],counts}`). `rle` не существует.
- JSON: `bbox` = `[x1,y1,x2,y2]` 0..1000; `score` 0..1; `text: [{string,bbox,score}]`; `relations: [{subject,predicate,object}]` ссылаются на `id`, но `id` не уникален (одна сущность — много боксов с одним `id`).
- Формы: choice `{"enum":[..]}` → `{value|null, probabilities{..,"-":p}}`; count `{"type":"integer","minimum","maximum"}` → `{value, probabilities}`. text/box — уточнить в M2.
- Изображение: packed RGB 8-bit `w*h*3`, любой размер; движок ресайзит к 512 сам; EXIF-поворот делает вызывающий.
- `cactus_load` копирует данные (буфер можно ронять после). Все вызовы сериализуются глобальным локом → `Mutex`.
- Артефакты качать с HF по пину: веса `Cactus-Compute/mirage@76c1e9e…` sha256 `4249a0f…`; движок `Cactus-Compute/cactus@7a7cda…`, `releases/4.2.2/manifest.json` sha256 `bf121e6…`, wheel `cactus_runtime-4.2.2-py3-none-win_amd64.whl` → `cactus/libcactus.dll`. Не бандлить.
- `libcactus.dll` тянет только `KERNEL32.dll` + UCRT. Остальное статически слинковано.
