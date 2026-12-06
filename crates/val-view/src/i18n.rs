//! Minimal UI localisation. English strings are the keys; unknown keys fall back to English.

use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Ru,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::En, Lang::Ru];

    pub fn label(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Ru => "Русский",
        }
    }
}

static LANG: AtomicU8 = AtomicU8::new(0);
const LANG_FILE: &str = "val-lang.txt";

pub fn get() -> Lang {
    if LANG.load(Ordering::Relaxed) == 1 { Lang::Ru } else { Lang::En }
}

pub fn set(lang: Lang) {
    LANG.store(if lang == Lang::Ru { 1 } else { 0 }, Ordering::Relaxed);
    let _ = std::fs::write(LANG_FILE, if lang == Lang::Ru { "ru" } else { "en" });
}

/// Restore the saved language (call once at startup).
pub fn load() {
    if let Ok(value) = std::fs::read_to_string(LANG_FILE) {
        LANG.store(if value.trim() == "ru" { 1 } else { 0 }, Ordering::Relaxed);
    }
}

/// Translate an English UI string; returns the input when no translation exists.
pub fn tr<'a>(text: &'a str) -> &'a str {
    if get() == Lang::En {
        return text;
    }
    RU.iter().find(|(key, _)| *key == text).map(|(_, value)| *value).unwrap_or(text)
}

static RU: &[(&str, &str)] = &[
    ("Results", "Результаты"),
    ("Save configuration…", "Сохранить конфигурацию…"),
    ("Configuration editing is in the Properties panel", "Редактирование конфигурации — на панели «Свойства»"),
    ("Viewport layouts", "Раскладки вьюпорта"),
    ("Apply & rebuild", "Применить и пересобрать"),
    ("Virtual Acoustic Laboratory", "Виртуальная акустическая лаборатория"),
    ("Run / Pause", "Пуск / Пауза"),
    ("Reset", "Сброс"),
    ("Save", "Сохранить"),
    ("Preset", "Пресет"),
    ("Language", "Язык"),
    ("Scene", "Сцена"),
    ("Properties", "Свойства"),
    ("Interface theme", "Тема интерфейса"),
    ("MP3 or PCM WAV recording", "Запись MP3 или PCM WAV"),
    ("Browse…", "Обзор…"),
    ("Load", "Загрузить"),
    ("Create 8-band emitter set", "Создать набор из 8 излучателей"),
    ("The 8-band emitter set is a static average-spectrum approximation. The listener audio pass below instead processes the decoded recording as a broadband signal.", "Набор из 8 излучателей — статическое приближение среднего спектра. Расчёт для слушателя ниже обрабатывает декодированную запись как широкополосный сигнал."),
    ("Propagate recording through material -> listener", "Пропустить запись через материал -> слушатель"),
    ("Reconstructed listener WAV path", "Путь к восстановленному WAV слушателя"),
    ("Export listener WAV", "Экспорт WAV слушателя"),
    ("Listener spectrum CSV path", "Путь к CSV спектра слушателя"),
    ("Export listener spectrum CSV", "Экспорт CSV спектра слушателя"),
    ("Absorbing receiver position (mm)", "Положение поглощающего приёмника (мм)"),
    ("Face normal (points toward source)", "Нормаль грани (направлена к источнику)"),
    ("The listener is an absorbing measurement plane. Captured GPU packet energy is recorded and does not continue beyond the receiver.", "Слушатель — поглощающая измерительная плоскость. Энергия пакетов записывается и дальше приёмника не распространяется."),
    ("Packet listener CSV path", "Путь к CSV слушателя пакетов"),
    ("Export packet listener CSV", "Экспорт CSV слушателя пакетов"),
    ("+ Add emitter", "+ Добавить излучатель"),
    ("Select emitters in the Scene list on the left.", "Выбирайте излучатели в списке «Сцена» слева."),
    ("Identity", "Название"),
    ("Position (mm)", "Положение (мм)"),
    ("Emission direction", "Направление излучения"),
    ("Emitter changes require a transport rebuild. Amplitudes are relative, not calibrated watts.", "Изменения излучателей требуют пересборки переноса. Амплитуды относительные, не калиброванные ватты."),
    ("+ Add material", "+ Добавить материал"),
    ("Select materials in the Scene list on the left.", "Выбирайте материалы в списке «Сцена» слева."),
    ("Bounds · millimetres · half-open AABB", "Границы · миллиметры · полуоткрытый AABB"),
    ("Transport properties", "Свойства переноса"),
    ("Structure laws", "Законы структуры"),
    ("Appearance", "Внешний вид"),
    ("Material geometry and transport coefficients are regenerated on Apply.", "Геометрия и коэффициенты переноса материала пересоздаются при применении."),
    ("World dimensions (mm)", "Размеры мира (мм)"),
    ("Look-at target (mm)", "Точка обзора (мм)"),
    ("Save val.toml", "Сохранить val.toml"),
    ("Save as preset", "Сохранить как пресет"),
    ("Refresh", "Обновить"),
    ("Presets are TOML files in configs/. Loading replaces the draft; unsaved edits are discarded.", "Пресеты — TOML-файлы в configs/. Загрузка заменяет черновик; несохранённые правки теряются."),
    ("Apply rebuilds the material field and precomputed GPU transport history. Save writes the current draft to val.toml.", "«Применить» пересобирает поле материала и историю переноса на GPU. «Сохранить» записывает черновик в val.toml."),
    ("Timeline", "Временная шкала"),
    ("Diagnostics", "Диагностика"),
    ("Viewport", "Вьюпорт"),
    ("Perspective · 3D", "Перспектива · 3D"),
    ("Slice", "Срез"),
    ("No packet listener captures available. Configure an emitter and rebuild the transport solve.", "Нет данных слушателя пакетов. Настройте излучатель и пересоберите расчёт переноса."),
    ("Listener transmission versus frequency (dB)", "Пропускание слушателя от частоты (дБ)"),
    ("0 dB = unchanged power; -80 dB = near silence", "0 дБ = мощность без изменений; -80 дБ = почти тишина"),
    ("Input, received and lost spectral power (relative scale)", "Входная, принятая и потерянная спектральная мощность (отн. шкала)"),
    ("Power curves use a logarithmic dB scale relative to the strongest input bin.", "Кривые мощности — в логарифмической шкале дБ относительно сильнейшего входного бина."),
    ("Non-woven felt", "Нетканый войлок"),
    ("Woven", "Тканый"),
    ("Smooth", "Гладкий"),
    ("Random fibres", "Случайные волокна"),
    ("1  Packet paths", "1  Траектории пакетов"),
    ("2  Wave field", "2  Волновое поле"),
    ("Show all emitters in wave field", "Показывать все излучатели в волновом поле"),
    ("Show world/material boundaries", "Показывать границы мира/материалов"),
    ("Override world-derived seed", "Задать своё зерно вместо мирового"),
    ("Pause on focus loss", "Пауза при потере фокуса"),
    ("Apply & rebuild immediately on load", "Применять и пересобирать сразу при загрузке"),
    ("FPS cap", "Лимит FPS"),
    ("Speed", "Скорость"),
    ("Frequency (Hz)", "Частота (Гц)"),
    ("Time (µs)", "Время (мкс)"),
    ("Wave opacity", "Прозрачность волны"),
    ("Wave gain", "Усиление волны"),
    ("Ray opacity", "Прозрачность лучей"),
    ("Thickness (voxels)", "Толщина (воксели)"),
    ("Environment", "Окружение"),
    ("Viewport overlays", "Наложения вьюпорта"),
    ("Audio source", "Источник звука"),
    ("World listener", "Слушатель в мире"),
    ("GPU listener capture by emitter frequency", "Захват слушателя на GPU по частоте излучателя"),
    ("Sound emitters", "Излучатели звука"),
    ("Felt materials", "Войлочные материалы"),
    ("World and air", "Мир и воздух"),
    ("Camera", "Камера"),
    ("Transport and time", "Перенос и время"),
    ("Visualization", "Визуализация"),
    ("Rendering", "Рендеринг"),
    ("Presets & macros", "Пресеты и макросы"),
    ("Previous preset", "Предыдущий пресет"),
    ("Next preset", "Следующий пресет"),
    ("Show properties", "Показать свойства"),
    ("Collapse properties", "Свернуть свойства"),
    ("Look straight along the slice normal. Normal Z or Y shows the thin side of a slab that is thin along X.", "Смотреть строго вдоль нормали среза. Нормаль Z или Y показывает тонкую сторону пластины, тонкой по X."),
    ("File", "Файл"),
    ("Edit", "Правка"),
    ("View", "Вид"),
    ("Theme", "Тема"),
    ("Simulation", "Симуляция"),
    ("Help", "Справка"),
    ("Material seed ", "Зерно материала "),
    ("Seed ", "Зерно "),
    ("Packets / emitter ", "Пакетов / излучатель "),
    ("Max segments / packet ", "Макс. сегментов / пакет "),
    ("Time bins ", "Бинов времени "),
    ("Max width ", "Макс. ширина "),
    ("Max height ", "Макс. высота "),
    (" min", " мин"),
    (" max", " макс"),
    ("Aperture radius (mm)", "Радиус апертуры (мм)"),
    ("Source radius (mm)", "Радиус источника (мм)"),
    ("Relative amplitude", "Относительная амплитуда"),
    ("Cone half-angle (degrees)", "Полуугол конуса (градусы)"),
    ("Absorption sigma_a (1/m)", "Поглощение sigma_a (1/м)"),
    ("Scattering sigma_s (1/m)", "Рассеяние sigma_s (1/м)"),
    ("Anisotropy g", "Анизотропия g"),
    ("Sound speed (m/s)", "Скорость звука (м/с)"),
    ("Bulk density (kg/m^3)", "Объёмная плотность (кг/м³)"),
    ("Effective density (kg/m^3)", "Эффективная плотность (кг/м³)"),
    ("Porosity", "Пористость"),
    ("Absorption frequency exponent", "Частотный показатель поглощения"),
    ("Scattering frequency exponent", "Частотный показатель рассеяния"),
    ("Gradient strength", "Сила градиента"),
    ("Clump scale (1/m)", "Масштаб комков (1/м)"),
    ("Clump strength", "Сила комков"),
    ("Base opacity", "Базовая непрозрачность"),
    ("Fibre scale (mm)", "Масштаб волокон (мм)"),
    ("Texture contrast", "Контраст текстуры"),
    ("Fibre direction (deg)", "Направление волокон (град)"),
    ("Voxel size (mm)", "Размер вокселя (мм)"),
    ("Air sound speed (m/s)", "Скорость звука в воздухе (м/с)"),
    ("Air density (kg/m^3)", "Плотность воздуха (кг/м³)"),
    ("Air absorption (1/m)", "Поглощение воздуха (1/м)"),
    ("Air absorption frequency exponent", "Частотный показатель поглощения воздуха"),
    ("Yaw (rad)", "Рыскание (рад)"),
    ("Pitch (rad)", "Тангаж (рад)"),
    ("Distance (mm)", "Расстояние (мм)"),
    ("Minimum distance", "Минимальное расстояние"),
    ("Maximum distance", "Максимальное расстояние"),
    ("Movement speed (m/s)", "Скорость движения (м/с)"),
    ("Step length (mm)", "Длина шага (мм)"),
    ("Timeline rate (µs/s)", "Скорость шкалы (мкс/с)"),
    ("Time-bin width (µs)", "Ширина бина времени (мкс)"),
    ("Shell thickness (mm)", "Толщина оболочки (мм)"),
    ("Air energy gain", "Усиление энергии воздуха"),
    ("Material energy gain", "Усиление энергии материала"),
    ("Source glow", "Свечение источника"),
    ("Material base opacity multiplier", "Множитель базовой непрозрачности материала"),
    ("Visual fade (ms)", "Затухание визуала (мс)"),
    ("Material max opacity", "Макс. непрозрачность материала"),
    ("Air max opacity", "Макс. непрозрачность воздуха"),
    ("Resolution scale", "Масштаб разрешения"),
    ("Remove", "Удалить"),
    ("Off", "Выкл"),
    ("Thin slab", "Тонкая пластина"),
    ("Cut half", "Половинный разрез"),
    ("Light", "Светлая"),
    ("Dark", "Тёмная"),
    ("Palette 1 — Ocean / Orange", "Палитра 1 — океан / оранжевый"),
    ("Palette 2 — Teal / Coral", "Палитра 2 — бирюза / коралл"),
    ("Palette 3 — Crimson", "Палитра 3 — малиновая"),
    ("Normal X", "Нормаль X"),
    ("Normal Y", "Нормаль Y"),
    ("Normal Z", "Нормаль Z"),
    ("(none)", "(нет)"),
    ("Editing: ", "Редактирование: "),
    ("Ray/wave opacity and gain sliders are in the viewport toolbar. Packet paths: up to ", "Ползунки прозрачности и усиления — в панели вьюпорта. Траектории пакетов: до "),
];
