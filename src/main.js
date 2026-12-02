import "./styles.css";
import { invoke } from "@tauri-apps/api/core";
import { mountFileManager } from "./file-manager.js";
import { mountWorkbench } from "./workbench.js";
import { mountProcessor } from "./processor.js";

const translations = {
  uk: {
    tagline: "Легке робоче середовище для Windows",
    home: "Головна",
    files: "Файли",
    documents: "Документи",
    tables: "Таблиці",
    editor: "Редактор",
    converter: "Конвертер",
    wordpress: "WordPress Studio",
    server: "UAServer",
    settings: "Налаштування",
    welcome: "Усе необхідне. Нічого зайвого.",
    intro: "Ваш портативний робочий простір — швидкий, зрозумілий і доступний офлайн.",
    workspace: "Робочий простір",
    quickAccess: "Швидкий доступ",
    openFiles: "Файловий менеджер",
    convert: "Перетворити файл",
    manageServer: "Керування локальним сервером",
    comingSoon: "Модуль готується до підключення",
    language: "Мова інтерфейсу",
    languageAuto: "Автоматично за мовою Windows",
    ukrainian: "Українська",
    english: "English",
    appearance: "Вигляд",
    systemInfo: "Інформація",
    version: "Версія",
    portable: "Портативна збірка",
    enabledModules: "Модульна система",
    enabledModulesText: "Функції підключатимуться окремо, коли вони потрібні.",
    settingsSaved: "Налаштування збережено",
    homeDescription: "Оберіть інструмент у меню ліворуч.",
    status: "Початкова збірка",
    minimizeHint: "Щоб повернутися до Windows, натисніть «Перейти до Windows». UA OS залишиться в системному треї — натисніть її значок, щоб повернутися."
  },
  en: {
    tagline: "A lightweight desktop environment for Windows",
    home: "Home",
    files: "Files",
    documents: "Documents",
    tables: "Tables",
    editor: "Editor",
    converter: "Converter",
    wordpress: "WordPress Studio",
    server: "UAServer",
    settings: "Settings",
    welcome: "Everything you need. Nothing you don't.",
    intro: "Your portable workspace — fast, simple, and available offline.",
    workspace: "Workspace",
    quickAccess: "Quick access",
    openFiles: "File manager",
    convert: "Convert a file",
    manageServer: "Manage local server",
    comingSoon: "Module is being prepared",
    language: "Interface language",
    languageAuto: "Automatic — follow Windows language",
    ukrainian: "Українська",
    english: "English",
    appearance: "Appearance",
    systemInfo: "Information",
    version: "Version",
    portable: "Portable build",
    enabledModules: "Modular system",
    enabledModulesText: "Features will be loaded separately when needed.",
    settingsSaved: "Settings saved",
    homeDescription: "Choose a tool from the menu on the left.",
    status: "Starter build",
    minimizeHint: "Select “Switch to Windows” to show your Windows desktop. UA OS stays in the system tray; select its icon to return."
  }
};

let detectedLanguage = (navigator.languages || [navigator.language || "en"])
  .some((value) => String(value).toLowerCase().startsWith("uk")) ? "uk" : "en";

let settings = { language: "auto", startup: false, modules: { files:true, processor:true, documents:true, tables:true, editor:true, converter:true, wordpress:true, server:true } };

let currentPage = "home";
const app = document.querySelector("#app");

function language() {
  return settings.language === "auto" ? detectedLanguage : settings.language;
}

function t(key) {
  return translations[language()][key] || translations.en[key] || key;
}

const navigation = [
  { id: "home", icon: "⌂", key: "home" },
  { id: "files", icon: "▤", key: "files" },
  { id: "processor", icon: "⇧", key: "processor" },
  { id: "documents", icon: "▧", key: "documents" },
  { id: "tables", icon: "▦", key: "tables" },
  { id: "editor", icon: "</>", key: "editor" },
  { id: "converter", icon: "⇄", key: "converter" },
  { id: "wordpress", icon: "W", key: "wordpress" },
  { id: "server", icon: "◉", key: "server" }
];

function iconButton(label, symbol) {
  return `<button class="icon-button" type="button" aria-label="${label}" title="${label}">${symbol}</button>`;
}

function render() {
  document.documentElement.lang = language();
  app.innerHTML = `
    <div class="shell">
      <aside class="sidebar">
        <div class="brand">
          <div class="brand-mark">UA</div>
          <div><div class="brand-name">UA OS</div><div class="brand-caption">${t("tagline")}</div></div>
        </div>
        <div class="nav-label">${t("workspace")}</div>
        <nav class="navigation">
          ${navigation.filter((item) => item.id === "home" || settings.modules?.[item.id] !== false).map((item) => `
            <button class="nav-item ${currentPage === item.id ? "active" : ""}" data-page="${item.id}">
              <span class="nav-icon">${item.icon}</span><span>${t(item.key)}</span>
            </button>`).join("")}
        </nav>
        <div class="sidebar-bottom">
          <button class="nav-item ${currentPage === "settings" ? "active" : ""}" data-page="settings">
            <span class="nav-icon">⚙</span><span>${t("settings")}</span>
          </button>
          <div class="sidebar-version">UA OS · 0.2.0</div>
        </div>
      </aside>
      <main class="main">
        <header class="topbar">
          <div class="breadcrumb">UA OS <span>/</span> ${t(currentPage === "home" ? "home" : currentPage === "settings" ? "settings" : navigation.find(x => x.id === currentPage)?.key || currentPage)}</div>
          <div class="topbar-actions"><span class="status-dot"></span><span class="status-text">${t("status")}</span><button class="switch-windows" id="switch-windows" type="button">${language() === "uk" ? "↙ Перейти до Windows" : "↙ Switch to Windows"}</button>${iconButton(t("settings"), "⚙")}</div>
        </header>
        <section class="content">${renderPage()}</section>
      </main>
    </div>`;
  if (currentPage === "files") mountFileManager(app.querySelector("#file-manager-root"), invoke, language(), window.__uaosOpenPath || null);
  if (currentPage === "processor") mountProcessor(app.querySelector("#processor-root"), invoke, language());
  if (["documents", "tables", "editor", "converter", "wordpress", "server"].includes(currentPage)) mountWorkbench(app.querySelector("#workbench-root"), invoke, currentPage, language());
  app.querySelectorAll("[data-page]").forEach((button) => {
    button.addEventListener("click", () => {
      currentPage = button.dataset.page;
      render();
    });
  });
  app.querySelector("#switch-windows")?.addEventListener("click", async () => {
    const button = app.querySelector("#switch-windows");
    button.disabled = true;
    try { await invoke("switch_to_windows"); }
    catch (error) { button.disabled = false; button.textContent = String(error); }
  });
  app.querySelector(".topbar .icon-button")?.addEventListener("click", () => {
    currentPage = "settings";
    render();
  });
  app.querySelector("#startup-toggle")?.addEventListener("change", async (event) => {
    const enabled = event.target.checked;
    try { await invoke("set_startup", { enabled }); settings.startup = enabled; saveSettings(); }
    catch (error) { event.target.checked = !enabled; window.alert(String(error)); }
  });
  app.querySelector("#context-install")?.addEventListener("click", async () => {
    try { await invoke("install_context_menu"); window.alert(language() === "uk" ? "Пункти меню Провідника додано." : "Explorer menu items installed."); }
    catch (error) { window.alert(String(error)); }
  });
  app.querySelector("#context-remove")?.addEventListener("click", async () => {
    try { await invoke("remove_context_menu"); window.alert(language() === "uk" ? "Пункти меню Провідника видалено." : "Explorer menu items removed."); }
    catch (error) { window.alert(String(error)); }
  });
  app.querySelector("#shortcut-create")?.addEventListener("click", async () => {
    try { await invoke("create_desktop_shortcut"); window.alert(language() === "uk" ? "Ярлик створено." : "Shortcut created."); }
    catch (error) { window.alert(String(error)); }
  });
  app.querySelectorAll("[data-module-toggle]").forEach((control) => control.addEventListener("change", () => {
    settings.modules = { ...settings.modules, [control.dataset.moduleToggle]: control.checked };
    if (!control.checked && currentPage === control.dataset.moduleToggle) currentPage = "home";
    saveSettings();
    render();
  }));
  app.querySelector("#language-select")?.addEventListener("change", (event) => {
    settings.language = event.target.value;
    saveSettings();
    render();
  });
}

function renderPage() {
  if (currentPage === "files") return '<div id="file-manager-root"></div>';
  if (currentPage === "processor") return '<div id="processor-root"></div>';
  if (currentPage === "home") {
    return `
      <div class="welcome-block">
        <div class="eyebrow">PORTABLE WORKSPACE</div>
        <h1>${t("welcome")}</h1>
        <p>${t("intro")}</p>
      </div>
      <div class="section-heading"><h2>${t("quickAccess")}</h2><span>04</span></div>
      <div class="quick-grid">
        <button class="quick-card" data-page="files"><span class="card-icon green">▤</span><strong>${t("openFiles")}</strong><small>${t("homeDescription")}</small><span class="card-arrow">↗</span></button>
        <button class="quick-card" data-page="converter"><span class="card-icon blue">⇄</span><strong>${t("convert")}</strong><small>PDF · Images · Documents · Data</small><span class="card-arrow">↗</span></button>
        <button class="quick-card" data-page="server"><span class="card-icon amber">◉</span><strong>UAServer</strong><small>${t("manageServer")}</small><span class="card-arrow">↗</span></button>
        <button class="quick-card" data-page="wordpress"><span class="card-icon violet">W</span><strong>WordPress Studio</strong><small>PHP · CSS · JS · GitHub</small><span class="card-arrow">↗</span></button>
      </div>
      <div class="info-panel"><div class="info-symbol">✦</div><div><strong>${t("enabledModules")}</strong><p>${t("enabledModulesText")}</p></div></div>
      <p class="hint">${t("minimizeHint")}</p>`;
  }
  if (currentPage === "settings") {
    return `
      <div class="page-heading"><div class="eyebrow">UA OS</div><h1>${t("settings")}</h1><p>${t("systemInfo")}</p></div>
      <div class="settings-card">
        <div class="setting-copy"><strong>${t("language")}</strong><p>${t("languageAuto")}</p></div>
        <select id="language-select" class="select-control">
          <option value="auto" ${settings.language === "auto" ? "selected" : ""}>${t("languageAuto")}</option>
          <option value="uk" ${settings.language === "uk" ? "selected" : ""}>${t("ukrainian")}</option>
          <option value="en" ${settings.language === "en" ? "selected" : ""}>${t("english")}</option>
        </select>
      </div>
      <div class="settings-card">
        <div class="setting-copy"><strong>${language() === "uk" ? "Автозапуск із Windows" : "Start with Windows"}</strong><p>${language() === "uk" ? "Запускати UA OS під час входу у Windows. Можна вимкнути будь-коли." : "Launch UA OS when you sign in to Windows. You can disable this anytime."}</p></div>
        <input id="startup-toggle" type="checkbox" ${settings.startup ? "checked" : ""} aria-label="Start UA OS with Windows">
      </div>
      <div class="settings-card">
        <div class="setting-copy"><strong>${language() === "uk" ? "Ярлик на робочому столі" : "Desktop shortcut"}</strong><p>${language() === "uk" ? "Створити ярлик UA OS на робочому столі." : "Create a UA OS shortcut on your desktop."}</p></div>
        <button id="shortcut-create" class="tool-button">${language() === "uk" ? "Створити ярлик" : "Create shortcut"}</button>
      </div>
      <div class="settings-card">
        <div class="setting-copy"><strong>${language() === "uk" ? "Контекстне меню Провідника" : "File Explorer context menu"}</strong><p>${language() === "uk" ? "Додати або прибрати пункт «Відкрити в UA OS» для файлів і тек." : "Add or remove “Open in UA OS” for files and folders."}</p></div>
        <div class="wb-toolbar"><button id="context-install" class="tool-button">${language() === "uk" ? "Увімкнути" : "Install"}</button><button id="context-remove" class="tool-button">${language() === "uk" ? "Вимкнути" : "Remove"}</button></div>
      </div>
      <div class="page-heading"><h2>${language() === "uk" ? "Модулі робочого простору" : "Workspace modules"}</h2><p>${language() === "uk" ? "Увімкніть лише потрібні інструменти." : "Enable only the tools you need."}</p></div>
      ${[
        ["files", language() === "uk" ? "Файловий менеджер" : "File manager"],
        ["processor", language() === "uk" ? "Центр обробки файлів" : "File processing center"],
        ["documents", language() === "uk" ? "Документи" : "Documents"],
        ["tables", language() === "uk" ? "Таблиці" : "Tables"],
        ["editor", language() === "uk" ? "Редактор" : "Editor"],
        ["converter", language() === "uk" ? "Конвертер" : "Converter"],
        ["wordpress", "WordPress Studio"],
        ["server", "UAServer"]
      ].map(([id, label]) => `<div class="settings-card"><div class="setting-copy"><strong>${label}</strong></div><input type="checkbox" data-module-toggle="${id}" ${settings.modules?.[id] !== false ? "checked" : ""} aria-label="${label}"></div>`).join("")}
      <div class="settings-card">
        <div class="setting-copy"><strong>${t("version")}</strong><p>0.2.0 · ${t("portable")}</p></div>
        <span class="pill">Tauri 2</span>
      </div>`;
  }
  return `<div id="workbench-root" data-module="${currentPage}"></div>`;
}

function saveSettings() {
  invoke("save_settings", { settings }).catch(() => {});
}

render();

invoke("load_settings").then((saved) => {
  if (saved && typeof saved === "object") {
    settings = { ...settings, ...saved };
    render();
  }
}).catch(() => {});

invoke("get_open_argument").then((path) => {
  if (path) {
    window.__uaosOpenPath = path;
    currentPage = "files";
    render();
  }
}).catch(() => {});

invoke("get_startup").then((enabled) => {
  settings.startup = Boolean(enabled);
  if (currentPage === "settings") render();
}).catch(() => {});

// Prefer the actual Windows system locale supplied by the native Rust layer.
// The browser locale remains a safe fallback when running the frontend in a browser.
invoke("system_language").then((value) => {
  if (value === "uk" || value === "en") {
    detectedLanguage = value;
    if (settings.language === "auto") render();
  }
}).catch(() => {});
