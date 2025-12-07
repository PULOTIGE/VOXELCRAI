# Adaptive Entity Engine v1.0

Высокопроизводительный воксельный движок на Rust с поддержкой Vulkan через wgpu, ECS системой, эволюционными алгоритмами и защитой ArchGuard Enterprise.

## 🆕 AI Chat & Training

**Новое графическое приложение для обучения и общения с AI моделью!**

- 🎨 **Минималистичный белый интерфейс** - чистый и современный дизайн
- 💬 **Режим разговора** - общение с обученной моделью
- 🎓 **Режим обучения** - загрузка файлов и дообучение модели
- 🧠 **FP64 точность** - высокоточное обучение
- 📁 **Загрузка файлов** - поддержка .txt, .md, .json, .csv

[📖 Подробная документация по AI Chat](AI_CHAT_README.md)

### Быстрый старт AI Chat

```bash
# Установите Rust nightly
rustup install nightly
rustup default nightly

# Соберите и запустите
cargo build --release
cargo run --release
```

## Особенности движка

- **Рендеринг**: wgpu (Vulkan) с fallback на HIP/ROCm для AMD Vega 20
- **ECS**: bevy_ecs для управления сущностями
- **Воксели**: 9-13 КБ на воксель с FP64/FP16/INT8/INT4, геномом и эволюцией
- **Освещение**: LightPattern структура ровно 1000 байт
- **Рендеринг**: Point cloud до 1.5 миллиардов точек, цвет по энергии (жёлтый = максимум)
- **Защита**: ArchGuard Enterprise (circuit-breaker, prometheus, empathy_ratio, детектор ритма 0.038 Гц)
- **UI**: egui + eframe
- **Bare-metal**: Поддержка AArch64 (boot.s в arm/)
- **AI**: Система обучения и генерации с FP64 точностью

## Структура проекта

```
adaptive-entity-engine/
├── src/
│   ├── main.rs              # Точка входа (AI Chat GUI)
│   ├── ai.rs                # AI модель с FP64 точностью
│   ├── chat_ui.rs           # Графический интерфейс чата
│   ├── voxel.rs             # Система вокселей
│   ├── evolution.rs         # NextGen Evolution
│   ├── lighting.rs          # Система освещения
│   ├── archguard.rs         # ArchGuard Enterprise
│   ├── ecs.rs               # ECS утилиты
│   ├── lib.rs               # Библиотека
│   └── shaders/
│       └── point_cloud.wgsl # Шейдер для point cloud
├── arm/
│   ├── boot.s               # Bare-metal AArch64 boot
│   └── linker.ld            # Linker script
├── Cargo.toml
├── README.md
└── AI_CHAT_README.md        # Документация AI Chat
```

## Сборка

### AI Chat приложение (основное)

```bash
# Установите Rust nightly
rustup install nightly
rustup default nightly

# Соберите проект
cargo build --release
```

Результирующий исполняемый файл будет в `target/release/adaptive-entity-engine`.

### Bare-metal AArch64 (опционально)

```bash
cargo build --target aarch64-unknown-none --release
```

## Использование

### AI Chat & Training (основной режим)

Запуск GUI приложения:
```bash
cargo run --release
```

**Возможности:**
- 💬 **Режим разговора** - общение с обученной моделью
- 🎓 **Режим обучения** - загрузка и обработка файлов для обучения
- 📁 Поддержка файлов: .txt, .md, .json, .csv
- 🧠 Обучение в FP64 для высокой точности

См. [AI_CHAT_README.md](AI_CHAT_README.md) для подробной инструкции.

### Тестирование компонентов

```bash
cargo run --bin test-components
```

## Технические детали

### Воксель (9-13 КБ)

- **FP64**: энергия, эмоции (валентность, возбуждение, доминирование)
- **FP16**: восприятие (визуальное, слуховое, тактильное, и др.)
- **INT8**: физика (скорость, ускорение, температура, давление)
- **INT4**: флаги состояния и материалов
- **Геном**: до 10 концептов (строки)
- **Echo + Resonance**: 16 байт echo + f16 resonance

### LightPattern (1000 байт)

- Direct/indirect: f16 (4 байта)
- Spherical Harmonics: i8[256] (256 байт)
- Материалы: u8[512] (512 байт)
- AO/reflection/refraction/emission: f16 + properties (228 байт)

### ArchGuard Enterprise

- Circuit-breaker для защиты от каскадных сбоев
- Prometheus метрики
- Empathy ratio (0.0 - 1.0)
- Детектор ритма 0.038 Гц (~26.3 секунды период)

## Лицензия

MIT OR Apache-2.0
