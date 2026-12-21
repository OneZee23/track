pub mod app_js;
pub mod styles;

use axum::http::header;
use axum::response::{Html, IntoResponse};

pub async fn index_html() -> Html<&'static str> {
    Html(INDEX_HTML)
}

pub async fn app_css() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        styles::APP_CSS,
    )
}

pub async fn app_js() -> impl IntoResponse {
    (
        [(
            header::CONTENT_TYPE,
            "application/javascript; charset=utf-8",
        )],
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
  "background_color": "#22252A",
  "theme_color": "#22252A",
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
  <meta name="theme-color" content="#22252A" />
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
        <img src="/icon.svg" alt="Trk" class="brand-icon" />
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
      <div class="sidebar-header">
        <div class="brand">
          <img src="/icon.svg" alt="Trk" class="brand-icon" />
          <div class="brand-text">
            <span class="brand-name">Trk</span>
          </div>
        </div>
        <button class="btn-icon" id="cmdTriggerBtn" title="Команды и поиск (⌘K)">
          <svg width="16" height="16" viewBox="0 0 16 16" fill="none"><circle cx="7" cy="7" r="4.8" stroke="currentColor" stroke-width="1.6"/><path d="M10.8 10.8L14 14" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/></svg>
        </button>
      </div>

      <div class="sidebar-scroll">
        <div>
          <div class="nav-list" id="smartNav"></div>
        </div>

        <div>
          <div class="nav-section-label">
            <span>Пространства</span>
            <button class="btn-icon" id="addSpaceBtn" style="width:24px;height:24px" title="Новое пространство">
              <svg width="14" height="14" viewBox="0 0 16 16" fill="none"><path d="M8 3v10M3 8h10" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>
            </button>
          </div>
          <div class="nav-list" id="spaceNav"></div>
        </div>
      </div>

      <div class="sidebar-footer">
        <button class="nav-item" id="openSettingsBtn">
          <svg width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M2.5 4.5h11M2.5 8h11M2.5 11.5h11" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/><circle cx="5.5" cy="4.5" r="1.4" fill="var(--bg-sidebar)" stroke="currentColor" stroke-width="1.4"/><circle cx="10.5" cy="8" r="1.4" fill="var(--bg-sidebar)" stroke="currentColor" stroke-width="1.4"/><circle cx="6.5" cy="11.5" r="1.4" fill="var(--bg-sidebar)" stroke="currentColor" stroke-width="1.4"/></svg>
          <span>Настройки и MCP</span>
        </button>
        <button class="nav-item" id="themeToggleBtn">
          <svg width="16" height="16" viewBox="0 0 16 16" fill="none"><circle cx="8" cy="8" r="5.5" stroke="currentColor" stroke-width="1.45"/><path d="M8 2.5a5.5 5.5 0 0 1 0 11V2.5z" fill="currentColor"/></svg>
          <span id="themeLabel">Светлая тема</span>
        </button>
        <div id="offlinePill" class="offline-pill">● Переподключение...</div>
      </div>
    </aside>

    <main class="main-area">
      <header class="page-header">
        <div class="header-top-row">
          <div class="header-title-group">
            <button class="mobile-menu-btn" id="mobileMenuBtn" aria-label="Меню">
              <svg width="19" height="19" viewBox="0 0 16 16" fill="none"><path d="M2.5 4.5h11M2.5 8h11M2.5 11.5h11" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/></svg>
            </button>
            <div class="view-title" id="viewTitle">Все задачи</div>
          </div>

          <div class="toolbar-right">
            <div class="segmented" id="viewModeSwitch">
              <button data-view="board" class="active">Доска</button>
              <button data-view="list">Список</button>
            </div>
            <button class="btn btn-primary" id="newTaskBtn">
              <svg width="14" height="14" viewBox="0 0 16 16" fill="none"><path d="M8 3v10M3 8h10" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>
              <span>Создать</span>
            </button>
          </div>
        </div>

        <div class="header-toolbar">
          <div class="toolbar-left">
            <div class="search-box">
              <span class="search-ico">
                <svg width="15" height="15" viewBox="0 0 16 16" fill="none"><circle cx="7" cy="7" r="4.8" stroke="currentColor" stroke-width="1.6"/><path d="M10.8 10.8L14 14" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/></svg>
              </span>
              <input id="boardSearchInput" type="text" placeholder="Поиск по доске..." autocomplete="off" />
              <button type="button" class="search-clear" id="boardSearchClear" title="Очистить">✕</button>
            </div>
            <div class="space-filter-pills" id="spaceFilterPills"></div>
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
  <aside id="taskDrawer" class="drawer" aria-hidden="true">
    <div class="drawer-header">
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
      <input id="drawerTitle" class="clean-title-input" placeholder="Название задачи" />
      <div id="drawerTiming" class="drawer-timing"></div>

      <div class="prop-bar" id="drawerProps"></div>

      <textarea id="drawerDescription" class="clean-desc-input" placeholder="Добавить описание..."></textarea>

      <div class="drawer-divider"></div>

      <div>
        <div class="section-label">
          <span>Подзадачи</span>
          <span id="drawerSubtaskProgress" class="tabular" style="color:var(--text-muted)"></span>
        </div>
        <div id="drawerSubtasks" class="subtask-list"></div>
        <form id="addSubtaskForm" style="margin-top:4px">
          <input id="newSubtaskInput" class="ghost-input" placeholder="+ Добавить подзадачу..." />
        </form>
      </div>

      <div class="drawer-divider"></div>

      <div>
        <div class="section-label"><span>Комментарии</span></div>
        <div id="drawerComments" class="comment-list"></div>
        <form id="addCommentForm" class="comment-composer">
          <input id="newCommentInput" class="ghost-input" placeholder="Написать комментарий..." />
          <button class="btn btn-ghost" type="submit" style="height:30px;border:none;font-size:13.5px">Отправить</button>
        </form>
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
        <textarea id="createDesc" class="clean-desc-input" style="min-height:76px;font-size:14.5px" placeholder="Добавить описание..."></textarea>
      </div>
      <div class="composer-pills">
        <div class="prop-bar" id="createProps"></div>
      </div>
      <div class="composer-footer">
        <label style="display:flex;align-items:center;gap:7px;font-size:13.5px;color:var(--text-secondary);cursor:pointer">
          <input type="checkbox" id="createMoreToggle" style="accent-color:var(--accent);width:15px;height:15px" /> Создать ещё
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
      <div class="composer-top" style="padding-bottom:14px;border-bottom:1px solid var(--border-subtle)">
        <span style="font-weight:650;font-size:16px">Настройки и AI-агенты (MCP)</span>
        <button type="button" class="btn-icon" data-close-modal="settingsModal">✕</button>
      </div>
      <div class="composer-body" style="max-height:74vh;overflow-y:auto;padding-top:16px;gap:20px">
        <div>
          <div class="section-label"><span>Колонки доски</span></div>
          <div id="columnsManagerList" style="display:flex;flex-direction:column;gap:8px"></div>
          <form id="addColumnForm" style="display:flex;gap:8px;margin-top:10px">
            <input id="newColName" class="field-input" style="flex:1" placeholder="Новая колонка" required />
            <input id="newColSlug" class="field-input mono" style="width:130px" placeholder="slug" required />
            <input id="newColColor" class="field-input" type="color" value="#38B26E" style="width:44px;padding:4px" />
            <button class="btn btn-ghost" type="submit">Добавить</button>
          </form>
        </div>

        <div class="drawer-divider"></div>

        <div style="display:flex;flex-direction:column;gap:14px">
          <div class="section-label" style="margin-bottom:0">
            <span>Подключение AI-агентов (Claude Code, Codex, Antigravity, T3 Code)</span>
          </div>

          <div class="mcp-agent-card">
            <div class="mcp-agent-head">
              <span>Claude Code</span>
              <button type="button" class="btn btn-ghost" id="copyClaudeMcpBtn" style="height:26px;font-size:12px;padding:0 10px">Копировать</button>
            </div>
            <div id="mcpClaudeSnippet" class="code-block"></div>
          </div>

          <div class="mcp-agent-card">
            <div class="mcp-agent-head">
              <span>Codex</span>
              <button type="button" class="btn btn-ghost" id="copyCodexMcpBtn" style="height:26px;font-size:12px;padding:0 10px">Копировать</button>
            </div>
            <div id="mcpCodexSnippet" class="code-block"></div>
          </div>

          <div class="mcp-agent-card">
            <div class="mcp-agent-head">
              <span>Antigravity / T3 Code / Cursor (JSON)</span>
              <button type="button" class="btn btn-ghost" id="copyJsonMcpBtn" style="height:26px;font-size:12px;padding:0 10px">Копировать</button>
            </div>
            <div id="mcpJsonSnippet" class="code-block"></div>
          </div>
        </div>
      </div>
      <div class="composer-footer">
        <span style="font-size:12.5px;color:var(--text-muted)">CLI: trk setup-mcp · iPhone: Safari → На экран Домой</span>
        <button type="button" class="btn btn-primary" data-close-modal="settingsModal">Готово</button>
      </div>
    </div>
  </div>

  <div id="toastContainer" class="toast-container"></div>
  <script src="/assets/app.js"></script>
</body>
</html>
"##;
