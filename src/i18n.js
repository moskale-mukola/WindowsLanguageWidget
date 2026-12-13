const I18N = {
  en: {
    ui_lang: "Interface language",
    h_widget: "Widget settings",
    theme: "Theme",
    theme_default: "Default",
    theme_win11_light: "Windows 11 Light",
    theme_win11_dark: "Windows 11 Dark",
    theme_minimal: "Minimal",
    theme_futuristic: "Futuristic",
    size: "Size",
    opacity: "Opacity",
    radius: "Corner radius",
    bg_color: "Background color",
    aot: "Always on top",
    autostart: "Start with Windows",
    block_hotkeys: "Hard-block layout switch while locked",
    block_hotkeys_warn: `⚠ Experimental. While locked, this fully disables the Windows language hotkey — via a
    keyboard hook and by temporarily editing the registry (<code>HKCU\\Keyboard Layout\\Toggle</code> +
    <code>SPI_SETLANGTOGGLE</code>) — so <code>Alt+Shift</code> / <code>Ctrl+Shift</code> never fire a switch and
    games never see a language change. <code>Win+Space</code> and the taskbar indicator keep working. Your
    original settings are restored on unlock, exit, and the next launch/logon after a crash. If the hotkey ever
    stays off: Settings → Time &amp; language → Typing → Advanced keyboard settings → Input language hot keys.`,
    update_available: "Update available:",
    update_title: "Update available:",
    update_now: "Install now",
    update_later: "Later",
    whats_new: "Updated to",
    ok: "OK",
    notes_link: "Release notes",
    auto_update: "Install updates automatically",
    auto_update_hint: "Checks on start and every 6 hours. Installs only while the layout is not locked; the widget restarts for a few seconds.",
    update_downloading: "Downloading…",
    update_installing: "Installing… the app will restart",
    update_error: "Update failed.",
    update_manual: "Download manually",
    h_buttons: "Visible buttons",
    btn_lock: "Lock button",
    btn_pin: "Pin button",
    btn_settings: "Settings button",
    h_css: "Custom CSS",
    css_label: "Advanced styling",
    css_placeholder: "/* e.g. #card { font-family: monospace; } */",
    reset: "Reset to defaults",
    check_update: "Check for updates",
    exit: "Exit app",
    checking: "Checking…",
    up_to_date: "Up to date",
    update_failed: "Check failed",
    hint: "Changes apply instantly. Right-click the widget to open settings.",
    h_lock: "Lock",
    lock_lang: "Lock to",
    lock_lang_current: "Current layout",
    lock_hotkey: "Lock hotkey",
    hotkey_placeholder: "Click and press keys",
    hotkey_clear: "Turn off",
    hotkey_error: "This hotkey could not be registered (another app may use it). Choose another one.",
    hotkey_hint: "Toggles the lock from anywhere, also inside games.",
    hide_fullscreen: "Hide in fullscreen apps",
    h_apps: "Apps",
    apps_hint: "When one of these apps becomes active, its language is switched (and locked, if checked). Leaving the app releases that lock.",
    rule_exe_placeholder: "game.exe",
    rule_lang_default: "Lock language",
    rule_lock: "Lock",
    add_current_app: "Add current app",
    add_rule: "Add",
    remove: "Remove",
    open_log: "Open log folder",
  },
  uk: {
    ui_lang: "Мова інтерфейсу",
    h_widget: "Налаштування віджета",
    theme: "Тема",
    theme_default: "Стандартна",
    theme_win11_light: "Windows 11 Світла",
    theme_win11_dark: "Windows 11 Темна",
    theme_minimal: "Мінімалістична",
    theme_futuristic: "Футуристична",
    size: "Розмір",
    opacity: "Прозорість",
    radius: "Заокруглення кутів",
    bg_color: "Колір фону",
    aot: "Поверх усіх вікон",
    autostart: "Запускати з Windows",
    block_hotkeys: "Жорстке блокування зміни мови під час блокування",
    block_hotkeys_warn: `⚠ Експериментально. Під час блокування повністю вимикає системну гарячу клавішу мови —
    через клавіатурний хук і тимчасову зміну реєстру (<code>HKCU\\Keyboard Layout\\Toggle</code> +
    <code>SPI_SETLANGTOGGLE</code>) — тому <code>Alt+Shift</code> / <code>Ctrl+Shift</code> взагалі не перемикають
    мову, і гра не бачить зміни. <code>Win+Space</code> і індикатор на панелі задач працюють. Оригінальні
    значення відновлюються при розблокуванні, закритті та наступному запуску після збою. Якщо клавіша лишиться
    вимкненою: Параметри → Час і мова → Введення тексту → Додаткові параметри клавіатури → Комбінації клавіш.`,
    update_available: "Доступне оновлення:",
    update_title: "Доступне оновлення:",
    update_now: "Встановити зараз",
    update_later: "Пізніше",
    whats_new: "Оновлено до",
    ok: "Гаразд",
    notes_link: "Що нового",
    auto_update: "Встановлювати оновлення автоматично",
    auto_update_hint: "Перевірка при запуску і кожні 6 годин. Встановлюється, лише коли мова не заблокована; віджет перезапуститься на кілька секунд.",
    update_downloading: "Завантаження…",
    update_installing: "Встановлення… додаток перезапуститься",
    update_error: "Не вдалося оновити.",
    update_manual: "Завантажити вручну",
    h_buttons: "Видимі кнопки",
    btn_lock: "Кнопка блокування",
    btn_pin: "Кнопка закріплення",
    btn_settings: "Кнопка налаштувань",
    h_css: "Власний CSS",
    css_label: "Розширене стилізування",
    css_placeholder: "/* напр. #card { font-family: monospace; } */",
    reset: "Скинути до типових",
    check_update: "Перевірити оновлення",
    exit: "Вийти з додатку",
    checking: "Перевірка…",
    up_to_date: "Найновіша версія",
    update_failed: "Не вдалося перевірити",
    hint: "Зміни застосовуються миттєво. ПКМ по віджету відкриває налаштування.",
    h_lock: "Блокування",
    lock_lang: "Блокувати на",
    lock_lang_current: "Поточна розкладка",
    lock_hotkey: "Гаряча клавіша блокування",
    hotkey_placeholder: "Клікни і натисни клавіші",
    hotkey_clear: "Вимкнути",
    hotkey_error: "Не вдалося зареєструвати цю комбінацію (можливо, її використовує інша програма). Обери іншу.",
    hotkey_hint: "Вмикає й вимикає блокування звідусіль, зокрема в іграх.",
    hide_fullscreen: "Ховати в повноекранних програмах",
    h_apps: "Програми",
    apps_hint: "Коли одна з цих програм стає активною, мова перемикається (і блокується, якщо позначено). Коли виходиш із програми, це блокування знімається.",
    rule_exe_placeholder: "game.exe",
    rule_lang_default: "Мова блокування",
    rule_lock: "Блок.",
    add_current_app: "Додати поточну програму",
    add_rule: "Додати",
    remove: "Видалити",
    open_log: "Відкрити папку журналу",
  },
};

function applyI18n(lang) {
  const dict = I18N[lang] || I18N.en;
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.dataset.i18n;
    if (dict[key] != null) el.innerHTML = dict[key];
  });
  document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
    const key = el.dataset.i18nPlaceholder;
    if (dict[key] != null) el.setAttribute("placeholder", dict[key]);
  });
  document.documentElement.lang = lang;
}

function getUiLang() {
  return localStorage.getItem("ui_lang") || "en";
}

function setUiLang(lang) {
  localStorage.setItem("ui_lang", lang);
  applyI18n(lang);
}

if (typeof module !== "undefined") {
  module.exports = { I18N };
}
