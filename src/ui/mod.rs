pub mod app_js;
pub mod styles;

use axum::http::header;
use axum::response::{Html, IntoResponse};

pub async fn index_html() -> Html<&'static str> {
    Html(INDEX_HTML)
}

pub async fn app_css() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        styles::APP_CSS,
    )
}

pub async fn app_js() -> impl IntoResponse {
    (
        [
            (
                header::CONTENT_TYPE,
                "application/javascript; charset=utf-8",
            ),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        app_js::APP_JS,
    )
}

pub async fn manifest_json() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "application/manifest+json")],
        MANIFEST_JSON,
    )
}

pub async fn service_worker_js() -> impl IntoResponse {
    (
        [(
            header::CONTENT_TYPE,
            "application/javascript; charset=utf-8",
        )],
        SERVICE_WORKER_JS,
    )
}

pub async fn icon_svg() -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "image/svg+xml")], ICON_SVG)
}

const ICON_SVG: &str = include_str!("../../assets/icon.svg");

const MANIFEST_JSON: &str = r##"{
  "name": "Track",
  "short_name": "Trk",
  "description": "Local-first Kanban & MCP task tracker",
  "start_url": "/",
  "display": "standalone",
  "background_color": "#1C1E23",
  "theme_color": "#1C1E23",
  "icons": [
    {
      "src": "/icon.svg",
      "sizes": "any",
      "type": "image/svg+xml",
      "purpose": "any maskable"
    }
  ]
}"##;

const SERVICE_WORKER_JS: &str = r##"self.addEventListener('install', () => self.skipWaiting());
self.addEventListener('activate', (e) => e.waitUntil(clients.claim()));
self.addEventListener('fetch', (e) => {
  if (e.request.method !== 'GET') return;
  const url = new URL(e.request.url);
  if (url.pathname.startsWith('/api/') || url.pathname.startsWith('/mcp')) return;
  e.respondWith(fetch(e.request).catch(() => caches.match(e.request)));
});
"##;

const INDEX_HTML: &str = r##"<!doctype html>
<html lang="ru">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1, viewport-fit=cover" />
  <title>Track</title>
  <meta name="theme-color" content="#1C1E23" />
  <meta name="apple-mobile-web-app-capable" content="yes" />
  <meta name="apple-mobile-web-app-status-bar-style" content="black-translucent" />
  <meta name="apple-mobile-web-app-title" content="Trk" />
  <link rel="manifest" href="/manifest.json" />
  <link rel="icon" type="image/svg+xml" href="/icon.svg" />
  <link rel="apple-touch-icon" href="/icon.svg" />
  <link rel="stylesheet" href="/assets/app.css" />
</head>
<body>
  <div id="authGate" class="auth-gate">
    <form id="authForm" class="auth-box">
      <div class="brand">
        <img src="/icon.svg" alt="" draggable="false" class="brand-icon" />
        <div class="brand-text">
          <span class="brand-name">Trk</span>
          <span class="brand-sub">Track</span>
        </div>
      </div>
      <input id="authTokenInput" class="field-input" type="password" placeholder="Введи TRK_TOKEN" required autocomplete="current-password" />
      <div id="authError" style="font-size:13px;color:var(--danger);display:none"></div>
      <button class="btn btn-primary" type="submit">Войти</button>
    </form>
  </div>

  <div class="app-shell">
    <aside id="sidebar" class="sidebar">
      <div class="sidebar-header" data-window-drag>
        <div class="brand">
          <img src="/icon.svg" alt="" draggable="false" class="brand-icon" />
          <div class="brand-text">
            <span class="brand-name">Trk</span>
          </div>
        </div>
        <button id="cmdTriggerBtn" class="kbd" title="Команды и поиск (⌘K)" aria-label="Команды и поиск">⌘ K</button>
      </div>

      <div class="sidebar-scroll">
        <div>
          <div class="nav-list" id="smartNav"></div>
        </div>

        <div>
          <div class="nav-section-label">Пространства</div>
          <div class="nav-list" id="spaceNav"></div>
        </div>
      </div>

      <div class="sidebar-footer">
        <div id="offlinePill" class="offline-pill">● Переподключение...</div>
        <button class="nav-item" id="addSpaceBtn">
          <svg width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M8 3v10M3 8h10" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg>
          <span>Новое пространство</span>
        </button>
        <button class="nav-item" id="openSettingsBtn">
          <svg width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M2.5 4.5h11M2.5 8h11M2.5 11.5h11" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/><circle cx="5.5" cy="4.5" r="1.4" fill="var(--bg-sidebar)" stroke="currentColor" stroke-width="1.4"/><circle cx="10.5" cy="8" r="1.4" fill="var(--bg-sidebar)" stroke="currentColor" stroke-width="1.4"/><circle cx="6.5" cy="11.5" r="1.4" fill="var(--bg-sidebar)" stroke="currentColor" stroke-width="1.4"/></svg>
          <span>Настройки и MCP</span>
        </button>
        <button class="btn-icon" id="themeToggleBtn" aria-labelledby="themeLabel">
          <svg width="16" height="16" viewBox="0 0 16 16" fill="none"><circle cx="8" cy="8" r="5.5" stroke="currentColor" stroke-width="1.45"/><path d="M8 2.5a5.5 5.5 0 0 1 0 11V2.5z" fill="currentColor"/></svg>
          <span id="themeLabel">Светлая тема</span>
        </button>
      </div>
    </aside>

    <main class="main-area">
      <header class="page-header" data-window-drag>
        <div class="header-top-row">
          <div class="header-title-group">
            <button class="mobile-menu-btn" id="mobileMenuBtn" aria-label="Меню">
              <svg width="19" height="19" viewBox="0 0 16 16" fill="none"><path d="M2.5 4.5h11M2.5 8h11M2.5 11.5h11" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/></svg>
            </button>
            <div class="view-title" id="viewTitle">Все задачи</div>
          </div>

          <div class="search-box">
            <span class="search-ico">
              <svg width="15" height="15" viewBox="0 0 16 16" fill="none"><circle cx="7" cy="7" r="4.8" stroke="currentColor" stroke-width="1.6"/><path d="M10.8 10.8L14 14" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/></svg>
            </span>
            <input id="boardSearchInput" type="text" aria-label="Поиск по доске" placeholder="Поиск по доске" autocomplete="off" />
            <button type="button" class="search-clear" id="boardSearchClear" title="Очистить">✕</button>
          </div>

          <div class="toolbar-right">
            <div class="segmented" id="viewModeSwitch">
              <button data-view="board" class="active">Доска</button>
              <button data-view="list">Список</button>
            </div>
            <button class="btn btn-primary" id="newTaskBtn" title="Создать задачу (N)">
              <svg width="14" height="14" viewBox="0 0 16 16" fill="none"><path d="M8 3v10M3 8h10" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>
              <span>Создать</span>
            </button>
          </div>
        </div>

        <div class="header-toolbar">
          <div class="space-filter-pills" id="spaceFilterPills"></div>
          <div id="boardScroll" hidden>
            <button type="button" class="btn-icon" id="prevColumn" title="Предыдущая колонка">
              <svg width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M10 3.5L5.5 8l4.5 4.5" stroke="currentColor" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round"/></svg>
            </button>
            <button type="button" class="btn-icon" id="nextColumn" title="Следующая колонка">
              <svg width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M6 3.5L10.5 8 6 12.5" stroke="currentColor" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round"/></svg>
            </button>
          </div>
        </div>
      </header>

      <div class="mobile-col-tabs" id="mobileColTabs"></div>

      <section id="boardContainer" class="board-wrap"></section>
      <section id="listContainer" class="list-wrap" style="display:none"></section>
    </main>
  </div>

  <button class="fab" id="mobileFab" aria-label="Новая задача">
    <svg width="22" height="22" viewBox="0 0 16 16" fill="none"><path d="M8 3v10M3 8h10" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>
  </button>

  <div id="backdrop" class="backdrop"></div>
  <div id="popover" class="popover"></div>

  <!-- Task Detail Drawer -->
  <aside id="taskDrawer" class="drawer" aria-hidden="true" inert>
    <div class="drawer-header" data-window-drag>
      <div style="display:flex;align-items:center;gap:10px;min-width:0">
        <span id="drawerKeyBadge"></span>
        <span id="drawerKey" class="card-key" style="font-size:14px">WRK-1</span>
        <span id="drawerSaveState" style="font-size:12.5px;color:var(--text-muted)"></span>
      </div>
      <div style="display:flex;align-items:center;gap:6px">
        <button class="btn-icon" id="drawerMoreBtn" title="Действия">
          <svg width="17" height="17" viewBox="0 0 16 16" fill="none"><circle cx="3.5" cy="8" r="1.3" fill="currentColor"/><circle cx="8" cy="8" r="1.3" fill="currentColor"/><circle cx="12.5" cy="8" r="1.3" fill="currentColor"/></svg>
        </button>
        <button class="btn-icon" id="drawerCloseBtn" title="Закрыть (Esc)">
          <svg width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M4 4l8 8M12 4l-8 8" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/></svg>
        </button>
      </div>
    </div>

    <div class="drawer-body">
      <div class="drawer-intro">
        <textarea id="drawerTitle" class="clean-title-input" rows="1" aria-label="Название задачи" placeholder="Название задачи"></textarea>
        <div id="drawerTiming" class="drawer-timing"></div>
        <div class="desc-block" id="drawerDescBlock">
          <div class="desc-head">
            <span class="desc-head-hint" id="drawerDescHint">Markdown</span>
            <button type="button" class="text-action desc-edit-btn" id="toggleDescEditBtn">Редактировать</button>
          </div>
          <div id="drawerDescView" class="md-content desc-preview" tabindex="0" role="button" aria-label="Описание задачи. Нажмите для редактирования"></div>
          <textarea id="drawerDescription" class="clean-desc-input" rows="3" aria-label="Описание" placeholder="Добавить описание (поддерживается Markdown)…"></textarea>
        </div>
      </div>

      <section>
        <h2 class="section-label">Свойства</h2>
        <div class="group" id="drawerProps"></div>
      </section>

      <section id="drawerAttachmentsSection">
        <h2 class="section-label">
          <span>Файлы и папки</span>
          <span id="drawerAttachmentCount" class="mono"></span>
        </h2>
        <div class="group attachment-group" id="drawerAttachmentsGroup">
          <div id="drawerAttachments"></div>
          <button type="button" class="group-row attach-pick-row text-action" id="pickAttachmentBtn">
            <svg width="15" height="15" viewBox="0 0 16 16" fill="none"><path d="M2 4.5A1.5 1.5 0 0 1 3.5 3h3.1l1.4 1.5h4.5A1.5 1.5 0 0 1 14 6v5.5A1.5 1.5 0 0 1 12.5 13h-9A1.5 1.5 0 0 1 2 11.5v-7z" stroke="currentColor" stroke-width="1.35" stroke-linejoin="round"/></svg>
            <span>Выбрать файлы или папки…</span>
            <span class="attach-drop-hint">или перетащи из Finder</span>
          </button>
          <form id="addAttachmentForm" class="group-row">
            <span class="attach-plus" aria-hidden="true">+</span>
            <input id="newAttachmentPath" class="ghost-input mono" placeholder="Вставить путь (~/Projects/…)" autocomplete="off" />
            <button class="text-action" type="submit">Прикрепить</button>
          </form>
        </div>
      </section>

      <section>
        <h2 class="section-label">
          <span>Подзадачи</span>
          <span id="drawerSubtaskProgress" class="mono"></span>
        </h2>
        <div class="group">
          <div id="drawerSubtasks"></div>
          <form id="addSubtaskForm" class="group-row">
            <span aria-hidden="true">+</span>
            <input id="newSubtaskInput" class="ghost-input" placeholder="Добавить подзадачу" />
          </form>
        </div>
      </section>

      <section>
        <h2 class="section-label">Комментарии</h2>
        <div class="group">
          <div id="drawerComments"></div>
          <form id="addCommentForm" class="group-row comment-composer">
            <input id="newCommentInput" class="ghost-input" placeholder="Написать комментарий (поддерживается Markdown)…" />
            <button class="text-action" type="submit">Отправить</button>
          </form>
        </div>
      </section>
    </div>
    <div id="drawerDropOverlay" class="drop-overlay" aria-hidden="true">
      <div class="drop-overlay-card">
        <svg width="26" height="26" viewBox="0 0 16 16" fill="none"><path d="M2 4.5A1.5 1.5 0 0 1 3.5 3h3.1l1.4 1.5h4.5A1.5 1.5 0 0 1 14 6v5.5A1.5 1.5 0 0 1 12.5 13h-9A1.5 1.5 0 0 1 2 11.5v-7z" stroke="currentColor" stroke-width="1.35" stroke-linejoin="round"/></svg>
        <span id="drawerDropText">Отпусти, чтобы прикрепить к задаче</span>
      </div>
    </div>
  </aside>

  <!-- Create Composer -->
  <div id="createModal" class="modal-overlay">
    <form id="createTaskForm" class="modal">
      <div class="composer-top">
        <button type="button" class="prop-pill" id="createSpacePill" style="border:none;padding:0 8px;height:30px"></button>
        <button type="button" class="btn-icon" data-close-modal="createModal" title="Esc">
          <svg width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M4 4l8 8M12 4l-8 8" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/></svg>
        </button>
      </div>
      <div class="composer-body">
        <input id="createTitle" class="clean-title-input" style="font-size:20px" placeholder="Что нужно сделать?" required autocomplete="off" />
        <textarea id="createDesc" class="clean-desc-input" style="min-height:76px;font-size:14.5px" placeholder="Добавить описание (Markdown)…"></textarea>
        <div id="createAttachments" class="create-attachments"></div>
      </div>
      <div class="composer-pills">
        <div class="prop-bar" id="createProps"></div>
      </div>
      <div class="composer-footer">
        <label style="display:flex;align-items:center;gap:7px;font-size:13.5px;color:var(--text-secondary);cursor:pointer">
          <input type="checkbox" id="createMoreToggle" class="task-check" /> Создать ещё
        </label>
        <button type="submit" class="btn btn-primary">Создать</button>
      </div>
    </form>
  </div>

  <!-- Create Space Modal -->
  <div id="spaceModal" class="modal-overlay">
    <form id="createSpaceForm" class="modal" style="width:min(420px,100%)">
      <div class="composer-top" style="padding-bottom:12px;border-bottom:1px solid var(--border-subtle)">
        <span style="font-weight:650;font-size:16px">Новое пространство</span>
        <button type="button" class="btn-icon" data-close-modal="spaceModal">✕</button>
      </div>
      <div class="composer-body" style="padding-top:16px;gap:12px">
        <input id="spaceNameInput" class="field-input" placeholder="Название (например: Пет-проекты)" required />
        <div style="display:flex;gap:10px">
          <input id="spaceKeyInput" class="field-input mono" placeholder="Ключ (PET)" maxlength="6" required />
          <input id="spaceColorInput" class="field-input" type="color" value="#38B26E" style="width:52px;padding:4px" />
        </div>
      </div>
      <div class="composer-footer">
        <span></span>
        <button type="submit" class="btn btn-primary">Создать</button>
      </div>
    </form>
  </div>

  <!-- Command Palette -->
  <div id="cmdModal" class="modal-overlay">
    <div class="modal">
      <input id="cmdInput" class="cmd-input" placeholder="Поиск задач или действие..." />
      <div id="cmdList" class="cmd-list"></div>
    </div>
  </div>

  <!-- Settings & Universal AI-Agent MCP Modal -->
  <div id="settingsModal" class="modal-overlay">
    <div class="modal modal-lg">
      <div class="settings-header">
        <h1>Настройки и MCP</h1>
        <button type="button" class="btn-icon" data-close-modal="settingsModal" aria-label="Закрыть">✕</button>
      </div>
      <div class="settings-body">
        <section>
          <h2 class="section-label">Подключение AI-агентов</h2>
          <div class="group">
            <details class="mcp-agent-card">
              <summary class="group-row">Claude Code<span>CLI</span></summary>
              <div id="mcpClaudeSnippet" class="code-block"></div>
              <button type="button" class="text-action" id="copyClaudeMcpBtn">Копировать команду stdio</button>
            </details>
            <details class="mcp-agent-card">
              <summary class="group-row">Codex<span>CLI</span></summary>
              <div id="mcpCodexSnippet" class="code-block"></div>
              <button type="button" class="text-action" id="copyCodexMcpBtn">Копировать команду stdio</button>
            </details>
            <details class="mcp-agent-card">
              <summary class="group-row">Antigravity / T3 Code / Cursor<span>JSON</span></summary>
              <div id="mcpJsonSnippet" class="code-block"></div>
              <button type="button" class="text-action" id="copyJsonMcpBtn">Копировать JSON</button>
            </details>
          </div>
        </section>

        <section>
          <h2 class="section-label">Пространства</h2>
          <div class="group">
            <div id="settingsSpaces"></div>
            <button type="button" id="settingsAddSpaceBtn" class="group-row text-action">+ Новое пространство</button>
          </div>
        </section>

        <section>
          <h2 class="section-label">Колонки доски</h2>
          <div class="group">
            <div id="columnsManagerList"></div>
            <form id="addColumnForm" class="group-row">
              <input id="newColName" class="field-input" placeholder="Новая колонка" required />
              <input id="newColSlug" class="field-input mono" placeholder="slug" required />
              <input id="newColColor" class="field-input" type="color" value="#38B26E" aria-label="Цвет колонки" />
              <button class="text-action" type="submit">Добавить</button>
            </form>
          </div>
        </section>
      </div>
      <div class="composer-footer">
        <span>CLI: trk setup-mcp · iPhone: Safari → На экран Домой</span>
        <button type="button" class="btn btn-primary" data-close-modal="settingsModal">Готово</button>
      </div>
    </div>
  </div>

  <div id="toastContainer" class="toast-container"></div>
  <script src="/assets/app.js"></script>
</body>
</html>
"##;
