# Mirage и движок Cactus — технические факты

Собрано 2026-12-15 с HF, GitHub и замеров на локальной машине.

## Модель

- HF: `Cactus-Compute/mirage`, Apache-2.0, 51.3M параметров, 22 МБ в 2-bit (файл `mirage.cact` — 21.6 МБ).
- `mirage.safetensors`: 216 МБ, F32, 583 тензора, 54 078 804 параметра, `training_step` 1 100 000.
- Языки описания: en, de, fr, es, it, nl, pl. OCR — только латиница (306 символов: printable ASCII, À–ÿ без ×÷, Latin Extended-A, набор знаков).
- Один проход даёт: описание сцены, объекты с боксами и масками, текст (OCR), пространственные отношения, decision/форму, короткий `reasoning`.

## Архитектура (из config.json + блог)

```
image → conv stem (512 px, 5 стадий) → 16×16 сетка (256 ячеек)
      → 16 body-блоков: gated 3×3 mixing + HConvGLU (65-канальные banded conv + Walsh-Hadamard)
      → 12 attention-блоков: GQA + HConvGLU + level memory + 4 register tokens
      → детекция (64), маски (32 региона, shared prototypes), CTC reader (8 кропов)
      → decoder: 8 слоёв, Hadamard MLP, Engram (orders 2/3, 2 таблицы, 18432 слота), 4 mHC-лейна, cross-attention на память изображения
      → структурированный JSON
```

Квантизация: матрицы 2-bit, embedding и mHC-матрицы 4-bit, HConvGLU-полосы fp16.

## Движок

- Релизы: HF `Cactus-Compute/cactus`, тег 4.2.2, платформы без GPU.
- API (`cactus.h`): `cactus_load`, `cactus_models`, `cactus_describe`, `cactus_complete`, `cactus_transcribe`, `cactus_embed`, `cactus_render`, `cactus_set_threads`, `cactus_reset`, `cactus_last_error`.
- `cactus_describe(rgb, w, h, options_json, language, keywords, out, cap)` — единственная точка для vision.
- `options`: `sections`, `fields`, `conf`, `text_conf`, `mask_format` (`polygons` / `rle` / `bitmap`), `max_objects`, `max_text_lines`, `max_tokens`, `form`.
- Формы: `{"field": {"enum": [...]}}`, `{"field": {"type": "integer", "minimum": 0, "maximum": 4}}`, текст, ссылка на бокс.
- Бинарники: `windows-x86_64/cactus.exe` (CLI), `libcactus.a` (static), и `libcactus.dll` внутри Python-wheel `cactus_runtime-4.2.2-py3-none-win_amd64.whl`.
- Координаты боксов — шкала 0..1000 относительно изображения.

## Проверка на месте

DLL из wheel + `mirage.cact` + фото `coco-231049.jpg`: `load` 30 мс, `describe` 915–925 мс, JSON 3697 байт (parking lot, деревья, стоп-знак, маски полигонами).
