pub const APP_JS: &str = r##"(() => {
  const state = {
    spaces: [],
    columns: [],
    tasks: [],
    labels: [],
    authEnabled: false,
    activeNav: 'all', // all | focus | archive | space:<id>
    viewMode: localStorage.getItem('trk_view') || 'board',
    mobileColSlug: localStorage.getItem('trk_mobile_col') || 'backlog',
    searchQuery: '',
    activeTaskDetail: null,
    createDraft: { spaceId: '', statusId: '', priority: 0, labels: [] },
    draggingTaskId: null,
    cmdSelectedIdx: 0,
    inlineAddColId: null,
    saveTimer: null,
    sse: null,
  };

  const PRIORITIES = [
    { value: 0, label: 'Без приоритета' },
    { value: 1, label: 'Срочно' },
    { value: 2, label: 'Высокий' },
    { value: 3, label: 'Средний' },
    { value: 4, label: 'Низкий' },
  ];

  // Things 3 harmonized tag palette (calm soft chips, crisp contrast in both dark & light)
  const T3_TAG_PALETTE_DARK = [
    { bg: 'rgba(56, 178, 110, 0.18)', fg: '#73E2A2' }, // Warm Green
    { bg: 'rgba(59, 158, 255, 0.18)', fg: '#7CC0FF' }, // Things Blue
    { bg: 'rgba(255, 213, 46, 0.16)', fg: '#FFE066' }, // Things Yellow
    { bg: 'rgba(42, 195, 178, 0.18)', fg: '#68DED0' }, // Things Teal
    { bg: 'rgba(255, 59, 102, 0.17)', fg: '#FF809B' }, // Things Coral
    { bg: 'rgba(217, 190, 132, 0.17)', fg: '#E6CFA0' }, // Things Sand
  ];

  const T3_TAG_PALETTE_LIGHT = [
    { bg: 'rgba(46, 163, 99, 0.14)', fg: '#1E7A47' },
    { bg: 'rgba(59, 158, 255, 0.14)', fg: '#0E66C2' },
    { bg: 'rgba(234, 179, 8, 0.18)', fg: '#946200' },
    { bg: 'rgba(42, 195, 178, 0.16)', fg: '#0F766E' },
    { bg: 'rgba(255, 59, 102, 0.13)', fg: '#C81E47' },
    { bg: 'rgba(180, 145, 78, 0.16)', fg: '#7C5D22' },
  ];

  function tagColors(label) {
    let h = 2166136261;
    const s = String(label || '').toLowerCase();
    for (let i = 0; i < s.length; i++) {
      h ^= s.charCodeAt(i);
      h = Math.imul(h, 16777619);
    }
    const isLight = document.documentElement.getAttribute('data-theme') === 'light';
    const pal = isLight ? T3_TAG_PALETTE_LIGHT : T3_TAG_PALETTE_DARK;
    return pal[Math.abs(h) % pal.length];
  }

  const $ = (id) => document.getElementById(id);

  // Theme — defaults to Things 3 Dark Mode exact graphite palette
  applyTheme(localStorage.getItem('trk_theme_v1') || 'dark');
  function applyTheme(theme) {
    document.documentElement.setAttribute('data-theme', theme);
    localStorage.setItem('trk_theme_v1', theme);
    const lbl = $('themeLabel');
    if (lbl) lbl.textContent = theme === 'dark' ? 'Светлая тема' : 'Тёмная тема';
    const metaTheme = document.querySelector('meta[name="theme-color"]');
    if (metaTheme) metaTheme.content = theme === 'dark' ? '#22252A' : '#FFFFFF';
    if (state.tasks.length) renderView();
  }

  function escapeHtml(str) {
    return String(str ?? '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');
  }

  function toast(msg) {
    const c = $('toastContainer');
    const el = document.createElement('div');
    el.className = 'toast';
    el.textContent = msg;
    c.appendChild(el);
    setTimeout(() => {
      el.style.opacity = '0';
      el.style.transition = 'opacity 0.2s ease';
      setTimeout(() => el.remove(), 220);
    }, 2200);
  }

  async function api(path, opts = {}) {
    const res = await fetch(path, {
      headers: { 'Content-Type': 'application/json', ...(opts.headers || {}) },
      ...opts,
    });
    if (res.status === 401) {
      $('authGate').classList.add('open');
      throw new Error('Unauthorized');
    }
    if (!res.ok) {
      let msg = `HTTP ${res.status}`;
      try { const j = await res.json(); if (j.error) msg = j.error; } catch (_) {}
      throw new Error(msg);
    }
    return res.json();
  }

  // ===== Things 3 1-to-1 Icon Set =====

  // Things 3 Blue Inbox tray
  function iconT3Inbox(size = 18) {
    return `<svg width="${size}" height="${size}" viewBox="0 0 20 20" fill="none">
      <path d="M4.2 3.2h11.6a1.6 1.6 0 0 1 1.56 1.25l1.34 5.8A1.8 1.8 0 0 1 18.74 11v4.4a1.8 1.8 0 0 1-1.8 1.8H3.06a1.8 1.8 0 0 1-1.8-1.8V11c0-.25.02-.5.08-.75l1.3-5.8A1.6 1.6 0 0 1 4.2 3.2Z" fill="#3B9EFF"/>
      <path d="M2.6 10.6h4.2a.8.8 0 0 1 .76.55c.36 1.05 1.32 1.75 2.44 1.75s2.08-.7 2.44-1.75a.8.8 0 0 1 .76-.55h4.2" fill="#191B1F" fill-opacity="0.28"/>
      <path d="M4.7 4.7h10.6l1.05 4.8h-3.5a2.85 2.85 0 0 1-5.7 0H3.65L4.7 4.7Z" fill="#182A3E" fill-opacity="0.34"/>
    </svg>`;
  }

  // Things 3 Warm Yellow Star (Today / Focus)
  function iconT3Star(size = 18) {
    return `<svg width="${size}" height="${size}" viewBox="0 0 20 20" fill="none">
      <path d="M10 2.1l2.38 4.92 5.42.75-3.95 3.8.96 5.38L10 14.38 5.19 16.95l.96-5.38-3.95-3.8 5.42-.75L10 2.1Z" fill="#FFD52E" stroke="#FFD52E" stroke-width="0.9" stroke-linejoin="round"/>
    </svg>`;
  }

  // Things 3 Warm Green Logbook Checkmark Box (Logbook / Done / Archive)
  function iconT3Logbook(size = 18) {
    return `<svg width="${size}" height="${size}" viewBox="0 0 20 20" fill="none">
      <rect x="2.6" y="2.6" width="14.8" height="14.8" rx="3.8" fill="#4CD964"/>
      <path d="M6.4 10.3l2.4 2.5 5-5.3" stroke="#16261B" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>
    </svg>`;
  }

  // Things 3 Area Open 3D Wireframe Cube (exact match to Media / Work / House in screenshot!)
  function iconT3AreaCube(color = '#8E95A2', size = 17) {
    return `<svg width="${size}" height="${size}" viewBox="0 0 20 20" fill="none">
      <path d="M10 2.6 16.8 6.4v7.2L10 17.4 3.2 13.6V6.4L10 2.6Z" stroke="${escapeHtml(color)}" stroke-width="1.45" stroke-linejoin="round"/>
      <path d="M3.4 6.5 10 10.2l6.6-3.7M10 10.2v7.1" stroke="${escapeHtml(color)}" stroke-width="1.35" stroke-linecap="round" stroke-linejoin="round"/>
    </svg>`;
  }

  // Things 3 Pie-Chart Progress Circle (exact match to project circles in screenshot!)
  function statusIcon(col, size = 16) {
    const c = col?.color || '#8E95A2';
    const kind = col?.kind || (col?.is_done ? 'completed' : 'unstarted');
    if (col?.is_done || kind === 'completed') {
      return iconT3Logbook(size);
    }
    if (kind === 'backlog') {
      // Things 3 Teal Anytime / Backlog layers icon
      return `<svg width="${size}" height="${size}" viewBox="0 0 20 20" fill="none">
        <path d="M10 3.2 17 7.1 10 11 3 7.1 10 3.2Z" fill="${c}"/>
        <path d="M3.6 10.3 10 13.8l6.4-3.5" stroke="${c}" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" opacity="0.8"/>
        <path d="M3.6 13.6 10 17.1l6.4-3.5" stroke="${c}" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" opacity="0.52"/>
      </svg>`;
    }
    if (kind === 'unstarted') {
      // Things 3 hollow project ring with tiny wedge
      return `<svg width="${size}" height="${size}" viewBox="0 0 20 20" fill="none">
        <circle cx="10" cy="10" r="7" stroke="${c}" stroke-width="1.65"/>
        <path d="M10 4.8A5.2 5.2 0 0 1 13.8 6.4L10 10V4.8Z" fill="${c}"/>
      </svg>`;
    }
    if (kind === 'started') {
      // Things 3 45% pie progress
      return `<svg width="${size}" height="${size}" viewBox="0 0 20 20" fill="none">
        <circle cx="10" cy="10" r="7" stroke="${c}" stroke-width="1.65"/>
        <path d="M10 4.6a5.4 5.4 0 0 1 0 10.8V4.6Z" fill="${c}"/>
      </svg>`;
    }
    if (kind === 'review') {
      // Things 3 72% pie progress
      return `<svg width="${size}" height="${size}" viewBox="0 0 20 20" fill="none">
        <circle cx="10" cy="10" r="7" stroke="${c}" stroke-width="1.65"/>
        <path d="M10 4.6a5.4 5.4 0 1 1-5.4 5.4H10V4.6Z" fill="${c}"/>
      </svg>`;
    }
    // Testing ~85% pie progress
    return `<svg width="${size}" height="${size}" viewBox="0 0 20 20" fill="none">
      <circle cx="10" cy="10" r="7" stroke="${c}" stroke-width="1.65"/>
      <path d="M10 4.6a5.4 5.4 0 1 1-3.8 1.6L10 10V4.6Z" fill="${c}"/>
    </svg>`;
  }

  // Things 3 subtle task checkbox / status mark for card footer & drawer
  function spaceBadge(color, title = '') {
    return `<span title="${escapeHtml(title)}" style="display:inline-flex;align-items:center">${iconT3AreaCube(color || '#38B26E', 16)}</span>`;
  }

  function priorityIcon(p, showEmpty = false) {
    if (p === 1) {
      return `<svg width="15" height="15" viewBox="0 0 16 16" fill="none" title="Срочно"><rect x="2" y="2" width="12" height="12" rx="3.2" fill="#FF3B66"/><path d="M8 4.8v3.8M8 11.2h.01" stroke="#fff" stroke-width="1.9" stroke-linecap="round"/></svg>`;
    }
    if (p === 2) {
      return `<svg width="15" height="15" viewBox="0 0 16 16" fill="none" title="Высокий"><path d="M3.5 10.5L8 6l4.5 4.5" stroke="#FF6B4A" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M3.5 13.5L8 9l4.5 4.5" stroke="#FF6B4A" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" opacity="0.5"/></svg>`;
    }
    if (p === 3) {
      return `<svg width="15" height="15" viewBox="0 0 16 16" fill="none" title="Средний"><path d="M3.5 6.2h9M3.5 9.8h9" stroke="#FFD52E" stroke-width="2" stroke-linecap="round"/></svg>`;
    }
    if (p === 4) {
      return `<svg width="15" height="15" viewBox="0 0 16 16" fill="none" title="Низкий"><path d="M3.5 6.5L8 11l4.5-4.5" stroke="#3B9EFF" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
    }
    if (!showEmpty) return '';
    return `<svg width="15" height="15" viewBox="0 0 16 16" fill="none"><path d="M3 8h2M7 8h2M11 8h2" stroke="currentColor" stroke-opacity="0.5" stroke-width="1.7" stroke-linecap="round"/></svg>`;
  }

  const ICON_TAG = `<svg width="14" height="14" viewBox="0 0 16 16" fill="none"><path d="M6.2 3L4.4 13M11.6 3L9.8 13M2.8 6h10.8M2.2 10h10.8" stroke="currentColor" stroke-width="1.45" stroke-linecap="round"/></svg>`;
  const ICON_CHECK = `<svg width="12" height="12" viewBox="0 0 16 16" fill="none"><rect x="2.2" y="2.2" width="11.6" height="11.6" rx="2.8" stroke="currentColor" stroke-width="1.45"/><path d="M5.2 8.2l2 2 3.8-4.2" stroke="currentColor" stroke-width="1.45" stroke-linecap="round" stroke-linejoin="round"/></svg>`;

  function formatCreatedDate(iso) {
    if (!iso) return '';
    const d = new Date(iso);
    if (isNaN(d.getTime())) return '';
    const months = ['янв','фев','мар','апр','май','июн','июл','авг','сен','окт','ноя','дек'];
    const nowYear = new Date().getFullYear();
    const base = `${d.getDate()} ${months[d.getMonth()]}`;
    return d.getFullYear() === nowYear ? base : `${base} ${d.getFullYear()}`;
  }

  function getColumnAge(iso, isDone) {
    const ts = new Date(iso || Date.now()).getTime();
    const diffMs = Math.max(0, Date.now() - (isNaN(ts) ? Date.now() : ts));
    const mins = Math.floor(diffMs / 60000);
    const hours = Math.floor(diffMs / 3600000);
    const days = Math.floor(diffMs / 86400000);

    let shortLabel;
    let longLabel;
    if (days >= 1) {
      shortLabel = `${days}д`;
      longLabel = `${days} дн.`;
    } else if (hours >= 1) {
      shortLabel = `${hours}ч`;
      longLabel = `${hours} ч.`;
    } else {
      shortLabel = mins < 1 ? 'сейчас' : `${mins}м`;
      longLabel = mins < 1 ? 'меньше минуты' : `${mins} мин.`;
    }

    let cls = '';
    if (!isDone) {
      if (days >= 10) cls = 'age-stale';
      else if (days >= 4) cls = 'age-warm';
    }
    return { shortLabel, longLabel, days, cls };
  }

  function formatRelativeTime(iso) {
    if (!iso) return '';
    const diff = (Date.now() - new Date(iso).getTime()) / 1000;
    if (diff < 60) return 'сейчас';
    if (diff < 3600) return `${Math.floor(diff / 60)} мин`;
    if (diff < 86400) return `${Math.floor(diff / 3600)} ч`;
    return new Date(iso).toLocaleDateString('ru-RU', { day: 'numeric', month: 'short' });
  }

  function autoResizeTextarea(el) {
    if (!el) return;
    el.style.height = 'auto';
    el.style.height = Math.max(el.scrollHeight, 76) + 'px';
  }

  // Popover engine
  function closePopover() {
    const p = $('popover');
    p.classList.remove('open');
    p.innerHTML = '';
  }

  function openPopover(anchorEl, html, bindFn) {
    const p = $('popover');
    p.innerHTML = html;
    p.classList.add('open');
    const rect = anchorEl.getBoundingClientRect();
    const popRect = p.getBoundingClientRect();
    let top = rect.bottom + 6;
    let left = rect.left;
    if (top + popRect.height > window.innerHeight - 12) {
      top = Math.max(12, rect.top - popRect.height - 6);
    }
    if (left + popRect.width > window.innerWidth - 12) {
      left = Math.max(12, window.innerWidth - popRect.width - 12);
    }
    p.style.top = `${top}px`;
    p.style.left = `${left}px`;
    if (bindFn) bindFn(p);
  }

  document.addEventListener('mousedown', (e) => {
    const p = $('popover');
    if (p.classList.contains('open') && !p.contains(e.target) && !e.target.closest('.prop-pill') && !e.target.closest('#drawerMoreBtn')) {
      closePopover();
    }
  });

  function openSpacePicker(anchor, currentId, onSelect) {
    const html = state.spaces
      .map(
        (s) => `
      <button type="button" class="popover-item ${s.id === currentId ? 'active' : ''}" data-pick="${s.id}">
        ${iconT3AreaCube(s.color, 16)}
        <span>${escapeHtml(s.name)}</span>
        ${s.id === currentId ? '<span class="check">✓</span>' : ''}
      </button>`
      )
      .join('');
    openPopover(anchor, html, (p) => {
      p.querySelectorAll('[data-pick]').forEach((b) => {
        b.onclick = () => { closePopover(); onSelect(b.dataset.pick); };
      });
    });
  }

  function openStatusPicker(anchor, currentId, onSelect) {
    const html = state.columns
      .map(
        (c) => `
      <button type="button" class="popover-item ${c.id === currentId ? 'active' : ''}" data-pick="${c.id}">
        ${statusIcon(c, 16)}
        <span>${escapeHtml(c.name)}</span>
        ${c.id === currentId ? '<span class="check">✓</span>' : ''}
      </button>`
      )
      .join('');
    openPopover(anchor, html, (p) => {
      p.querySelectorAll('[data-pick]').forEach((b) => {
        b.onclick = () => { closePopover(); onSelect(b.dataset.pick); };
      });
    });
  }

  function openPriorityPicker(anchor, currentPrio, onSelect) {
    const html = PRIORITIES.map(
      (pr) => `
      <button type="button" class="popover-item ${pr.value === currentPrio ? 'active' : ''}" data-pick="${pr.value}">
        ${priorityIcon(pr.value, true)}
        <span>${pr.label}</span>
        ${pr.value === currentPrio ? '<span class="check">✓</span>' : ''}
      </button>`
    ).join('');
    openPopover(anchor, html, (p) => {
      p.querySelectorAll('[data-pick]').forEach((b) => {
        b.onclick = () => { closePopover(); onSelect(parseInt(b.dataset.pick, 10)); };
      });
    });
  }

  function openTagsPicker(anchor, currentLabels, onSave) {
    const val = (currentLabels || []).join(', ');
    const html = `
      <form class="popover-input-wrap" id="popTagsForm">
        <input class="field-input" id="popTagsInput" placeholder="теги через запятую..." value="${escapeHtml(val)}" autocomplete="off" />
        <button type="submit" class="btn btn-primary" style="height:32px;font-size:13.5px">Сохранить</button>
      </form>`;
    openPopover(anchor, html, (p) => {
      const inp = p.querySelector('#popTagsInput');
      setTimeout(() => { inp.focus(); inp.select(); }, 10);
      p.querySelector('#popTagsForm').onsubmit = (e) => {
        e.preventDefault();
        const next = inp.value.split(',').map((s) => s.trim()).filter(Boolean);
        closePopover();
        onSave(next);
      };
    });
  }

  // Data loading
  async function loadBootstrap() {
    const includeArchived = state.activeNav === 'archive';
    const data = await api(`/api/bootstrap?include_archived=${includeArchived ? 'true' : 'false'}`);
    state.spaces = data.spaces;
    state.columns = data.columns;
    state.tasks = data.tasks;
    state.labels = data.labels;
    state.authEnabled = data.auth_enabled;

    if (!state.columns.some((c) => c.slug === state.mobileColSlug) && state.columns.length) {
      state.mobileColSlug = state.columns[0].slug;
    }

    renderAll();

    if (state.activeTaskDetail) {
      if (state.tasks.some((t) => t.id === state.activeTaskDetail.id)) {
        refreshOpenDrawer(state.activeTaskDetail.id);
      }
    }
  }

  function getFilteredTasks() {
    const doneIds = new Set(state.columns.filter((c) => c.is_done).map((c) => c.id));

    return state.tasks.filter((t) => {
      if (state.activeNav === 'archive') {
        if (!t.archived) return false;
      } else if (t.archived) {
        return false;
      }

      if (state.activeNav === 'focus') {
        const isDone = doneIds.has(t.status_id);
        const isUrgent = t.priority === 1 || t.priority === 2;
        const isWip = t.status_slug === 'in_progress' || t.status_slug === 'review' || t.status_slug === 'testing';
        if (isDone || (!isUrgent && !isWip)) return false;
      } else if (state.activeNav.startsWith('space:')) {
        if (t.space_id !== state.activeNav.slice(6)) return false;
      }

      if (state.searchQuery) {
        const q = state.searchQuery.toLowerCase();
        const hay = `${t.key} ${t.title} ${t.description} ${t.space_name} ${(t.labels || []).join(' ')}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });
  }

  function renderAll() {
    renderSidebar();
    renderHeader();
    renderSpaceFilterPills();
    renderMobileTabs();
    renderView();
  }

  function renderSidebar() {
    const active = state.tasks.filter((t) => !t.archived);
    const doneIds = new Set(state.columns.filter((c) => c.is_done).map((c) => c.id));
    const focusCount = active.filter(
      (t) => !doneIds.has(t.status_id) && (t.priority === 1 || t.priority === 2 || t.status_slug === 'in_progress' || t.status_slug === 'review' || t.status_slug === 'testing')
    ).length;

    const smartItems = [
      { id: 'all', label: 'Все задачи', count: active.length, icon: iconT3Inbox(18) },
      { id: 'focus', label: 'Фокус', count: focusCount, icon: iconT3Star(18) },
      { id: 'archive', label: 'Журнал', count: '', icon: iconT3Logbook(17) },
    ];

    $('smartNav').innerHTML = smartItems
      .map(
        (item) => `
      <button class="nav-item ${state.activeNav === item.id ? 'active' : ''}" data-nav="${item.id}">
        ${item.icon}
        <span>${item.label}</span>
        ${item.count !== '' ? `<span class="count">${item.count}</span>` : ''}
      </button>`
      )
      .join('');

    $('spaceNav').innerHTML = state.spaces
      .map((sp) => {
        const cnt = active.filter((t) => t.space_id === sp.id).length;
        const navId = `space:${sp.id}`;
        return `
        <button class="nav-item ${state.activeNav === navId ? 'active' : ''}" data-nav="${navId}">
          ${iconT3AreaCube(sp.color, 17)}
          <span>${escapeHtml(sp.name)}</span>
          <span class="count">${cnt}</span>
        </button>`;
      })
      .join('');

    document.querySelectorAll('[data-nav]').forEach((btn) => {
      btn.onclick = () => selectNav(btn.dataset.nav);
    });
  }

  async function selectNav(navId) {
    const prev = state.activeNav;
    state.activeNav = navId;
    closeMobileSidebar();
    if (prev === 'archive' || state.activeNav === 'archive') {
      await loadBootstrap();
    } else {
      renderAll();
    }
  }

  function renderHeader() {
    let html = `${iconT3Inbox(24)}<span>Все задачи</span>`;
    if (state.activeNav === 'focus') {
      html = `${iconT3Star(24)}<span>Фокус</span>`;
    } else if (state.activeNav === 'archive') {
      html = `${iconT3Logbook(23)}<span>Журнал</span>`;
    } else if (state.activeNav.startsWith('space:')) {
      const sp = state.spaces.find((s) => s.id === state.activeNav.slice(6));
      if (sp) {
        html = `${iconT3AreaCube(sp.color, 24)}<span>${escapeHtml(sp.name)}</span>`;
      }
    }
    $('viewTitle').innerHTML = html;

    const clearBtn = $('boardSearchClear');
    if (clearBtn) clearBtn.classList.toggle('visible', Boolean(state.searchQuery));

    document.querySelectorAll('#viewModeSwitch button').forEach((b) => {
      b.classList.toggle('active', b.dataset.view === state.viewMode);
    });
  }

  function renderSpaceFilterPills() {
    const wrap = $('spaceFilterPills');
    if (!wrap) return;
    if (state.activeNav === 'archive' || state.activeNav === 'focus') {
      wrap.innerHTML = '';
      return;
    }
    const pills = [
      `<button type="button" class="filter-pill ${state.activeNav === 'all' ? 'active' : ''}" data-quick-nav="all">Все</button>`,
      ...state.spaces.map((sp) => {
        const navId = `space:${sp.id}`;
        return `<button type="button" class="filter-pill ${state.activeNav === navId ? 'active' : ''}" data-quick-nav="${navId}">
          ${iconT3AreaCube(sp.color, 15)}
          <span>${escapeHtml(sp.name)}</span>
        </button>`;
      }),
    ];
    wrap.innerHTML = pills.join('');
    wrap.querySelectorAll('[data-quick-nav]').forEach((b) => {
      b.onclick = () => selectNav(b.dataset.quickNav);
    });
  }

  function renderMobileTabs() {
    const tasks = getFilteredTasks();
    const tabs = $('mobileColTabs');
    tabs.style.display = state.viewMode === 'board' ? '' : 'none';
    tabs.innerHTML = state.columns
      .map((col) => {
        const cnt = tasks.filter((t) => t.status_id === col.id).length;
        const active = col.slug === state.mobileColSlug;
        return `
          <button class="mobile-col-tab ${active ? 'active' : ''}" data-mobile-col="${escapeHtml(col.slug)}">
            ${statusIcon(col, 15)}
            <span>${escapeHtml(col.name)}</span>
            <span class="tabular" style="opacity:0.7">${cnt}</span>
          </button>`;
      })
      .join('');

    tabs.querySelectorAll('[data-mobile-col]').forEach((btn) => {
      btn.onclick = () => {
        state.mobileColSlug = btn.dataset.mobileCol;
        localStorage.setItem('trk_mobile_col', state.mobileColSlug);
        renderMobileTabs();
        renderBoard();
      };
    });
  }

  function renderView() {
    if (state.viewMode === 'list' || state.activeNav === 'archive') {
      $('boardContainer').style.display = 'none';
      $('listContainer').style.display = 'block';
      renderList();
    } else {
      $('boardContainer').style.display = 'flex';
      $('listContainer').style.display = 'none';
      renderBoard();
    }
  }

  function renderCardHtml(t, col) {
    const isDone = col?.is_done;
    const prio = priorityIcon(t.priority, false);
    const createdStr = formatCreatedDate(t.created_at);
    const age = getColumnAge(t.status_changed_at || t.updated_at || t.created_at, isDone);

    const tagEls = [];
    (t.labels || []).slice(0, 3).forEach((l) => {
      const c = tagColors(l);
      tagEls.push(`<span class="t3-tag" style="background:${c.bg};color:${c.fg}">${escapeHtml(l)}</span>`);
    });
    if (t.subtask_total > 0) {
      tagEls.push(`<span class="subtask-pill">${ICON_CHECK}<span>${t.subtask_done}/${t.subtask_total}</span></span>`);
    }

    const tagsBlock = tagEls.length ? `<div class="card-tags">${tagEls.join('')}</div>` : '';
    const ageTitle = `Создана ${createdStr} · В колонке «${col?.name || ''}»: ${age.longLabel}`;

    return `
      <article class="card ${isDone ? 'done-card' : ''}" draggable="true" data-task-id="${t.id}" data-pos="${t.position}">
        <div class="card-title">${escapeHtml(t.title)}</div>
        ${tagsBlock}
        <div class="card-footer">
          <div class="card-key-group">
            ${spaceBadge(t.space_color, t.space_name)}
            <span class="card-key">${escapeHtml(t.key)}</span>
          </div>
          <div class="card-meta-right">
            ${prio}
            <span class="card-age" title="${escapeHtml(ageTitle)}">
              <span>${createdStr}</span>
              <span class="age-pill ${age.cls}">${age.shortLabel}</span>
            </span>
          </div>
        </div>
      </article>`;
  }

  function renderBoard() {
    const tasks = getFilteredTasks();
    const wrap = $('boardContainer');

    wrap.innerHTML = state.columns
      .map((col) => {
        const colTasks = tasks
          .filter((t) => t.status_id === col.id)
          .sort((a, b) => a.position - b.position);
        const mobileActive = col.slug === state.mobileColSlug ? 'mobile-active' : '';
        const archiveBtn =
          col.is_done && colTasks.length > 0
            ? `<button class="btn-icon archive-done-btn" title="Убрать готовые в журнал" style="width:28px;height:28px">
                 ${iconT3Logbook(15)}
               </button>`
            : '';

        const inlineForm =
          state.inlineAddColId === col.id
            ? `<form data-inline-col="${col.id}"><input class="inline-add-input" placeholder="Название задачи..." autocomplete="off" /></form>`
            : `<button class="quick-add-btn" data-quick-add="${col.id}">+ Добавить задачу</button>`;

        return `
          <div class="column ${mobileActive}" data-col-id="${col.id}">
            <div class="column-header">
              ${statusIcon(col, 16)}
              <span class="column-title">${escapeHtml(col.name)}</span>
              <span class="column-count">${colTasks.length}</span>
              <div class="column-actions">
                ${archiveBtn}
                <button class="btn-icon" data-col-modal-add="${col.id}" title="Создать задачу" style="width:28px;height:28px">
                  <svg width="14" height="14" viewBox="0 0 16 16" fill="none"><path d="M8 3v10M3 8h10" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>
                </button>
              </div>
            </div>
            <div class="column-body" data-drop-col="${col.id}">
              ${colTasks.map((t) => renderCardHtml(t, col)).join('')}
            </div>
            ${inlineForm}
          </div>`;
      })
      .join('');

    bindBoardInteractions();
  }

  function bindBoardInteractions() {
    document.querySelectorAll('.card').forEach((card) => {
      card.onclick = () => openTaskDrawer(card.dataset.taskId);
      card.addEventListener('dragstart', (e) => {
        state.draggingTaskId = card.dataset.taskId;
        card.classList.add('dragging');
        e.dataTransfer.effectAllowed = 'move';
        e.dataTransfer.setData('text/plain', card.dataset.taskId);
      });
      card.addEventListener('dragend', () => {
        card.classList.remove('dragging');
        state.draggingTaskId = null;
        document.querySelectorAll('.column.drag-over').forEach((c) => c.classList.remove('drag-over'));
      });
    });

    document.querySelectorAll('.column').forEach((colEl) => {
      const colId = colEl.dataset.colId;
      colEl.addEventListener('dragover', (e) => {
        e.preventDefault();
        colEl.classList.add('drag-over');
      });
      colEl.addEventListener('dragleave', (e) => {
        if (!colEl.contains(e.relatedTarget)) colEl.classList.remove('drag-over');
      });
      colEl.addEventListener('drop', async (e) => {
        e.preventDefault();
        colEl.classList.remove('drag-over');
        const taskId = state.draggingTaskId || e.dataTransfer.getData('text/plain');
        if (!taskId) return;

        const body = colEl.querySelector('.column-body');
        const cards = [...body.querySelectorAll('.card:not(.dragging)')];
        let prevPos = null, nextPos = null;
        for (const c of cards) {
          const rect = c.getBoundingClientRect();
          const pos = parseFloat(c.dataset.pos);
          if (e.clientY < rect.top + rect.height / 2) { nextPos = pos; break; }
          prevPos = pos;
        }
        let newPos = prevPos === null && nextPos === null ? 1000
          : prevPos === null ? nextPos - 500
          : nextPos === null ? prevPos + 1000
          : (prevPos + nextPos) / 2;

        const task = state.tasks.find((t) => t.id === taskId);
        const targetCol = state.columns.find((c) => c.id === colId);
        if (task && targetCol) {
          if (task.status_id !== colId) {
            task.status_changed_at = new Date().toISOString();
          }
          task.status_id = colId;
          task.status_slug = targetCol.slug;
          task.position = newPos;
          renderAll();
        }
        try {
          await api(`/api/tasks/${taskId}/move`, {
            method: 'POST',
            body: JSON.stringify({ status: colId, position: newPos }),
          });
        } catch (err) {
          toast('Ошибка: ' + err.message);
          loadBootstrap();
        }
      });
    });

    document.querySelectorAll('[data-quick-add]').forEach((btn) => {
      btn.onclick = () => {
        state.inlineAddColId = btn.dataset.quickAdd;
        renderBoard();
        const inp = document.querySelector('.inline-add-input');
        if (inp) inp.focus();
      };
    });

    document.querySelectorAll('[data-inline-col]').forEach((form) => {
      const inp = form.querySelector('input');
      inp.addEventListener('keydown', (e) => {
        if (e.key === 'Escape') { state.inlineAddColId = null; renderBoard(); }
      });
      inp.addEventListener('blur', () => {
        if (!inp.value.trim()) { state.inlineAddColId = null; renderBoard(); }
      });
      form.onsubmit = async (e) => {
        e.preventDefault();
        const title = inp.value.trim();
        if (!title) return;
        const space = state.activeNav.startsWith('space:') ? state.activeNav.slice(6) : undefined;
        try {
          await api('/api/tasks', {
            method: 'POST',
            body: JSON.stringify({ title, status: form.dataset.inlineCol, space }),
          });
          state.inlineAddColId = null;
          await loadBootstrap();
        } catch (err) {
          toast('Ошибка: ' + err.message);
        }
      };
    });

    document.querySelectorAll('[data-col-modal-add]').forEach((btn) => {
      btn.onclick = () => openCreateModal(btn.dataset.colModalAdd);
    });

    document.querySelectorAll('.archive-done-btn').forEach((btn) => {
      btn.onclick = async (e) => {
        e.stopPropagation();
        const res = await api('/api/tasks/archive-done', {
          method: 'POST',
          body: JSON.stringify({ older_than_days: 0 }),
        });
        await loadBootstrap();
        toast(`Перенесено в журнал: ${res.archived_count}`);
      };
    });
  }

  function renderList() {
    const tasks = getFilteredTasks();
    const wrap = $('listContainer');

    if (state.activeNav === 'archive') {
      wrap.innerHTML = tasks.length
        ? `<div class="list-group-header">${iconT3Logbook(15)}<span>Журнал</span><span class="column-count">${tasks.length}</span></div>${tasks.map(renderListRow).join('')}`
        : `<div style="padding:56px;text-align:center;color:var(--text-muted);font-size:15px">Журнал пуст</div>`;
    } else {
      const sections = state.columns
        .map((col) => {
          const colTasks = tasks.filter((t) => t.status_id === col.id);
          if (!colTasks.length) return '';
          return `
            <div>
              <div class="list-group-header">${statusIcon(col, 16)}<span>${escapeHtml(col.name)}</span><span class="column-count">${colTasks.length}</span></div>
              ${colTasks.map(renderListRow).join('')}
            </div>`;
        })
        .join('');
      wrap.innerHTML = sections || `<div style="padding:56px;text-align:center;color:var(--text-muted);font-size:15px">Задач пока нет</div>`;
    }

    wrap.querySelectorAll('[data-list-task]').forEach((row) => {
      row.onclick = () => openTaskDrawer(row.dataset.listTask);
    });
  }

  function renderListRow(t) {
    const col = state.columns.find((c) => c.id === t.status_id);
    const createdStr = formatCreatedDate(t.created_at);
    const age = getColumnAge(t.status_changed_at || t.updated_at || t.created_at, col?.is_done);
    const tags = (t.labels || [])
      .slice(0, 2)
      .map((l) => {
        const c = tagColors(l);
        return `<span class="t3-tag desktop-only" style="background:${c.bg};color:${c.fg}">${escapeHtml(l)}</span>`;
      })
      .join('');

    return `
      <div class="list-row" data-list-task="${t.id}">
        ${spaceBadge(t.space_color, t.space_name)}
        <span class="card-key" style="min-width:60px">${escapeHtml(t.key)}</span>
        <span class="list-row-title">${escapeHtml(t.title)}</span>
        ${tags}
        ${priorityIcon(t.priority, false)}
        ${t.subtask_total > 0 ? `<span class="subtask-pill">${t.subtask_done}/${t.subtask_total}</span>` : ''}
        <span class="card-age" title="Создана ${createdStr} · В колонке: ${age.longLabel}">
          <span class="desktop-only">${createdStr}</span>
          <span class="age-pill ${age.cls}">${age.shortLabel}</span>
        </span>
      </div>`;
  }

  // Task Detail Drawer
  async function openTaskDrawer(taskId) {
    try {
      state.activeTaskDetail = await api(`/api/tasks/${taskId}`);
      renderDrawer();
      $('backdrop').classList.add('open');
      $('taskDrawer').classList.add('open');
    } catch (err) {
      toast('Ошибка: ' + err.message);
    }
  }

  async function refreshOpenDrawer(taskId) {
    try {
      state.activeTaskDetail = await api(`/api/tasks/${taskId}`);
      const activeEl = document.activeElement;
      if (!activeEl || !$('taskDrawer').contains(activeEl)) renderDrawer();
      else renderDrawerListsOnly();
    } catch (_) {}
  }

  function closeTaskDrawer() {
    closePopover();
    state.activeTaskDetail = null;
    $('taskDrawer').classList.remove('open');
    $('backdrop').classList.remove('open');
  }

  function renderDrawer() {
    const d = state.activeTaskDetail;
    if (!d) return;

    const col = state.columns.find((c) => c.id === d.status_id);
    const sp = state.spaces.find((s) => s.id === d.space_id);
    const prioObj = PRIORITIES.find((p) => p.value === (d.priority || 0)) || PRIORITIES[0];
    const hasLabels = (d.labels || []).length > 0;
    const createdStr = formatCreatedDate(d.created_at);
    const age = getColumnAge(d.status_changed_at || d.updated_at || d.created_at, col?.is_done);

    $('drawerKeyBadge').innerHTML = spaceBadge(sp?.color || '#38B26E', sp?.name || '');
    $('drawerKey').textContent = d.key;
    $('drawerSaveState').textContent = '';
    $('drawerTitle').value = d.title;
    $('drawerDescription').value = d.description || '';
    autoResizeTextarea($('drawerDescription'));

    $('drawerTiming').textContent = `Создана ${createdStr} · В колонке «${col?.name || ''}»: ${age.longLabel}`;

    $('drawerProps').innerHTML = `
      <button type="button" class="prop-pill filled" id="dStatusPill">${statusIcon(col, 15)}<span>${escapeHtml(col?.name || '')}</span></button>
      <button type="button" class="prop-pill ${d.priority ? 'filled' : ''}" id="dPrioPill">${priorityIcon(d.priority || 0, true)}<span>${prioObj.label}</span></button>
      <button type="button" class="prop-pill filled" id="dSpacePill">${iconT3AreaCube(sp?.color || '#38B26E', 15)}<span>${escapeHtml(sp?.name || '')}</span></button>
      <button type="button" class="prop-pill ${hasLabels ? 'filled' : ''}" id="dTagsPill">${ICON_TAG}<span>${hasLabels ? escapeHtml(d.labels.join(', ')) : 'Теги'}</span></button>
    `;

    $('dStatusPill').onclick = (e) => openStatusPicker(e.currentTarget, d.status_id, (id) => patchActiveTask({ status: id }));
    $('dPrioPill').onclick = (e) => openPriorityPicker(e.currentTarget, d.priority || 0, (p) => patchActiveTask({ priority: p }));
    $('dSpacePill').onclick = (e) => openSpacePicker(e.currentTarget, d.space_id, (id) => patchActiveTask({ space: id }));
    $('dTagsPill').onclick = (e) => openTagsPicker(e.currentTarget, d.labels || [], (lbls) => patchActiveTask({ labels: lbls }));

    renderDrawerListsOnly();
  }

  function renderDrawerListsOnly() {
    const d = state.activeTaskDetail;
    if (!d) return;
    const sts = d.subtasks || [];
    $('drawerSubtaskProgress').textContent = sts.length ? `${sts.filter((s) => s.done).length}/${sts.length}` : '';

    $('drawerSubtasks').innerHTML = sts
      .map(
        (st) => `
      <div class="subtask-row ${st.done ? 'done' : ''}">
        <input type="checkbox" ${st.done ? 'checked' : ''} data-toggle-st="${st.id}" />
        <span style="flex:1;font-size:14.5px">${escapeHtml(st.title)}</span>
        <button type="button" class="btn-icon del-st" data-del-st="${st.id}" style="width:26px;height:26px;font-size:12px">✕</button>
      </div>`
      )
      .join('');

    $('drawerSubtasks').querySelectorAll('[data-toggle-st]').forEach((cb) => {
      cb.onchange = async () => {
        await api(`/api/subtasks/${cb.dataset.toggleSt}`, { method: 'PATCH', body: JSON.stringify({ done: cb.checked }) });
        await refreshAndReload();
      };
    });
    $('drawerSubtasks').querySelectorAll('[data-del-st]').forEach((btn) => {
      btn.onclick = async () => {
        await api(`/api/subtasks/${btn.dataset.delSt}`, { method: 'DELETE' });
        await refreshAndReload();
      };
    });

    const cms = d.comments || [];
    $('drawerComments').innerHTML = cms
      .map((c) => {
        if (c.kind === 'activity') {
          return `<div class="comment-item activity"><span>${escapeHtml(c.body)}</span><span>${formatRelativeTime(c.created_at)}</span></div>`;
        }
        return `
          <div class="comment-item">
            <div class="comment-meta"><span>${escapeHtml(c.author)}</span><span>${formatRelativeTime(c.created_at)}</span></div>
            <div class="comment-body">${escapeHtml(c.body)}</div>
          </div>`;
      })
      .join('');
  }

  async function refreshAndReload() {
    if (!state.activeTaskDetail) return;
    state.activeTaskDetail = await api(`/api/tasks/${state.activeTaskDetail.id}`);
    renderDrawer();
    await loadBootstrap();
  }

  async function patchActiveTask(patch) {
    if (!state.activeTaskDetail) return;
    $('drawerSaveState').textContent = 'Сохранение…';
    try {
      state.activeTaskDetail = await api(`/api/tasks/${state.activeTaskDetail.id}`, {
        method: 'PATCH',
        body: JSON.stringify(patch),
      });
      renderDrawer();
      await loadBootstrap();
      $('drawerSaveState').textContent = '';
    } catch (err) {
      $('drawerSaveState').textContent = 'Ошибка';
      toast(err.message);
    }
  }

  function scheduleTextSave() {
    clearTimeout(state.saveTimer);
    state.saveTimer = setTimeout(() => {
      patchActiveTask({
        title: $('drawerTitle').value,
        description: $('drawerDescription').value,
      });
    }, 450);
  }

  // Create Composer
  function openCreateModal(defaultColId) {
    const defaultSpaceId = state.activeNav.startsWith('space:')
      ? state.activeNav.slice(6)
      : state.spaces[0]?.id || '';
    const defaultStatusId = defaultColId || state.columns[0]?.id || '';

    state.createDraft = {
      spaceId: defaultSpaceId,
      statusId: defaultStatusId,
      priority: 0,
      labels: [],
    };
    $('createTitle').value = '';
    $('createDesc').value = '';
    autoResizeTextarea($('createDesc'));
    renderCreatePills();
    $('createModal').classList.add('open');
    setTimeout(() => $('createTitle').focus(), 20);
  }

  function renderCreatePills() {
    const dr = state.createDraft;
    const sp = state.spaces.find((s) => s.id === dr.spaceId) || state.spaces[0];
    const col = state.columns.find((c) => c.id === dr.statusId) || state.columns[0];
    const prioObj = PRIORITIES.find((p) => p.value === dr.priority) || PRIORITIES[0];

    const spPill = $('createSpacePill');
    spPill.innerHTML = `${iconT3AreaCube(sp?.color || '#38B26E', 16)}<span style="font-weight:600;color:var(--text-primary)">${escapeHtml(sp?.name || 'Пространство')}</span>`;
    spPill.onclick = (e) => openSpacePicker(e.currentTarget, dr.spaceId, (id) => { dr.spaceId = id; renderCreatePills(); });

    $('createProps').innerHTML = `
      <button type="button" class="prop-pill filled" id="cStatusPill">${statusIcon(col, 15)}<span>${escapeHtml(col?.name || '')}</span></button>
      <button type="button" class="prop-pill ${dr.priority ? 'filled' : ''}" id="cPrioPill">${priorityIcon(dr.priority, true)}<span>${dr.priority ? prioObj.label : 'Приоритет'}</span></button>
      <button type="button" class="prop-pill ${dr.labels.length ? 'filled' : ''}" id="cTagsPill">${ICON_TAG}<span>${dr.labels.length ? escapeHtml(dr.labels.join(', ')) : 'Теги'}</span></button>
    `;

    $('cStatusPill').onclick = (e) => openStatusPicker(e.currentTarget, dr.statusId, (id) => { dr.statusId = id; renderCreatePills(); });
    $('cPrioPill').onclick = (e) => openPriorityPicker(e.currentTarget, dr.priority, (p) => { dr.priority = p; renderCreatePills(); });
    $('cTagsPill').onclick = (e) => openTagsPicker(e.currentTarget, dr.labels, (lbls) => { dr.labels = lbls; renderCreatePills(); });
  }

  // Command Palette
  function openCmdPalette() {
    $('cmdModal').classList.add('open');
    $('cmdInput').value = '';
    state.cmdSelectedIdx = 0;
    renderCmdList();
    setTimeout(() => $('cmdInput').focus(), 15);
  }

  function getCmdItems(q) {
    const query = q.trim().toLowerCase();
    const actions = [
      { type: 'action', label: 'Создать задачу', hint: 'C', run: () => openCreateModal() },
      { type: 'action', label: 'Переключить тему', hint: '', run: toggleTheme },
      { type: 'action', label: 'Настройки и AI-агенты (MCP)', hint: '', run: openSettingsModal },
      { type: 'action', label: 'Убрать «Готово» в журнал', hint: '', run: async () => {
        const res = await api('/api/tasks/archive-done', { method: 'POST', body: JSON.stringify({ older_than_days: 0 }) });
        await loadBootstrap();
        toast(`В журнале: ${res.archived_count}`);
      }},
      ...state.spaces.map((s) => ({
        type: 'action',
        label: `Открыть: ${s.name}`,
        hint: s.key,
        run: () => selectNav(`space:${s.id}`),
      })),
    ];

    const tasks = state.tasks
      .filter((t) => !t.archived)
      .filter((t) => !query || `${t.key} ${t.title} ${(t.labels || []).join(' ')}`.toLowerCase().includes(query))
      .slice(0, 10)
      .map((t) => ({ type: 'task', task: t, label: t.title, hint: t.key, run: () => openTaskDrawer(t.id) }));

    const filterOption = query
      ? [{ type: 'action', label: `Отфильтровать доску по «${q.trim()}»`, hint: 'Enter', run: () => {
          state.searchQuery = q.trim();
          $('boardSearchInput').value = state.searchQuery;
          renderAll();
        }}]
      : [];

    return [...tasks, ...filterOption, ...actions.filter((a) => !query || a.label.toLowerCase().includes(query))];
  }

  function renderCmdList() {
    const items = getCmdItems($('cmdInput').value);
    state.cmdSelectedIdx = Math.min(state.cmdSelectedIdx, Math.max(0, items.length - 1));
    $('cmdList').innerHTML =
      items
        .map(
          (item, i) => `
        <button class="cmd-item ${i === state.cmdSelectedIdx ? 'selected' : ''}" data-cmd-idx="${i}">
          ${item.type === 'task' ? spaceBadge(item.task.space_color, item.task.space_name) : '<span style="opacity:0.55;width:16px;text-align:center">→</span>'}
          <span style="flex:1;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${escapeHtml(item.label)}</span>
          ${item.hint ? `<span class="kbd">${escapeHtml(item.hint)}</span>` : ''}
        </button>`
        )
        .join('') || `<div style="padding:20px;text-align:center;color:var(--text-muted)">Ничего не найдено</div>`;

    $('cmdList').querySelectorAll('[data-cmd-idx]').forEach((btn) => {
      btn.onclick = () => {
        $('cmdModal').classList.remove('open');
        items[parseInt(btn.dataset.cmdIdx, 10)]?.run();
      };
    });
  }

  // Settings & Universal AI-Agent MCP Modal
  function openSettingsModal() {
    const mcpUrl = `${window.location.origin}/mcp`;
    const authHeader = state.authEnabled ? ` --header "Authorization: Bearer YOUR_TRK_TOKEN"` : '';
    const claudeCmd = `claude mcp add trk -- trk mcp\n# или live HTTP:\nclaude mcp add --transport http trk ${mcpUrl}${authHeader}`;
    const codexCmd = `codex mcp add trk -- trk mcp\n# или live HTTP:\ncodex mcp add trk --url ${mcpUrl}`;
    const jsonCfg = JSON.stringify({
      mcpServers: {
        trk: { command: 'trk', args: ['mcp'] }
      }
    }, null, 2);

    $('mcpClaudeSnippet').textContent = claudeCmd;
    $('mcpCodexSnippet').textContent = codexCmd;
    $('mcpJsonSnippet').textContent = jsonCfg;

    $('copyClaudeMcpBtn').onclick = () => { navigator.clipboard.writeText(`claude mcp add trk -- trk mcp`); toast('Команда для Claude скопирована'); };
    $('copyCodexMcpBtn').onclick = () => { navigator.clipboard.writeText(`codex mcp add trk -- trk mcp`); toast('Команда для Codex скопирована'); };
    $('copyJsonMcpBtn').onclick = () => { navigator.clipboard.writeText(jsonCfg); toast('JSON конфиг скопирован'); };

    renderColumnsManager();
    $('settingsModal').classList.add('open');
  }

  function renderColumnsManager() {
    $('columnsManagerList').innerHTML = state.columns
      .map(
        (col) => `
      <div style="display:flex;align-items:center;gap:10px">
        ${statusIcon(col, 16)}
        <input class="field-input" style="flex:1" value="${escapeHtml(col.name)}" data-col-rename="${col.id}" />
        <label style="font-size:13.5px;color:var(--text-secondary);display:flex;align-items:center;gap:5px;white-space:nowrap;cursor:pointer">
          <input type="checkbox" ${col.is_done ? 'checked' : ''} data-col-done="${col.id}" style="accent-color:var(--accent);width:15px;height:15px" /> Готово
        </label>
        <button type="button" class="btn-icon" data-col-del="${col.id}">✕</button>
      </div>`
      )
      .join('');

    $('columnsManagerList').querySelectorAll('[data-col-rename]').forEach((inp) => {
      inp.onchange = async () => {
        await api(`/api/columns/${inp.dataset.colRename}`, { method: 'PATCH', body: JSON.stringify({ name: inp.value }) });
        await loadBootstrap();
      };
    });
    $('columnsManagerList').querySelectorAll('[data-col-done]').forEach((cb) => {
      cb.onchange = async () => {
        await api(`/api/columns/${cb.dataset.colDone}`, { method: 'PATCH', body: JSON.stringify({ is_done: cb.checked }) });
        await loadBootstrap();
      };
    });
    $('columnsManagerList').querySelectorAll('[data-col-del]').forEach((btn) => {
      btn.onclick = async () => {
        if (!confirm('Удалить колонку? Задачи перенесутся в первую колонку.')) return;
        await api(`/api/columns/${btn.dataset.colDel}`, { method: 'DELETE' });
        await loadBootstrap();
        renderColumnsManager();
      };
    });
  }

  function toggleTheme() {
    applyTheme(document.documentElement.getAttribute('data-theme') === 'dark' ? 'light' : 'dark');
  }

  function closeMobileSidebar() {
    $('sidebar').classList.remove('mobile-open');
    if (!state.activeTaskDetail) $('backdrop').classList.remove('open');
  }

  // SSE Live Sync + silent focus refresh for stdio MCP agents
  function connectSse() {
    if (state.sse) state.sse.close();
    const es = new EventSource('/api/events');
    state.sse = es;
    es.onopen = () => $('offlinePill').classList.remove('visible');
    es.addEventListener('board', () => loadBootstrap().catch(() => {}));
    es.onerror = () => $('offlinePill').classList.add('visible');
  }

  window.addEventListener('focus', () => {
    loadBootstrap().catch(() => {});
  });

  // Bindings
  $('authForm').onsubmit = async (e) => {
    e.preventDefault();
    try {
      await api('/api/auth/login', { method: 'POST', body: JSON.stringify({ token: $('authTokenInput').value }) });
      $('authGate').classList.remove('open');
      await loadBootstrap();
      connectSse();
    } catch (err) {
      $('authError').textContent = err.message;
      $('authError').style.display = 'block';
    }
  };

  $('boardSearchInput').oninput = (e) => {
    state.searchQuery = e.target.value.trim();
    $('boardSearchClear').classList.toggle('visible', Boolean(state.searchQuery));
    renderMobileTabs();
    renderView();
  };

  $('boardSearchClear').onclick = () => {
    state.searchQuery = '';
    $('boardSearchInput').value = '';
    $('boardSearchClear').classList.remove('visible');
    renderMobileTabs();
    renderView();
    $('boardSearchInput').focus();
  };

  $('themeToggleBtn').onclick = toggleTheme;
  $('openSettingsBtn').onclick = () => { closeMobileSidebar(); openSettingsModal(); };
  $('cmdTriggerBtn').onclick = openCmdPalette;
  $('newTaskBtn').onclick = () => openCreateModal();
  $('mobileFab').onclick = () => openCreateModal(state.columns.find((c) => c.slug === state.mobileColSlug)?.id);
  $('addSpaceBtn').onclick = () => {
    $('spaceNameInput').value = '';
    $('spaceKeyInput').value = '';
    $('spaceModal').classList.add('open');
    setTimeout(() => $('spaceNameInput').focus(), 20);
  };
  $('mobileMenuBtn').onclick = () => { $('sidebar').classList.add('mobile-open'); $('backdrop').classList.add('open'); };
  $('backdrop').onclick = () => { closeMobileSidebar(); closeTaskDrawer(); };
  $('drawerCloseBtn').onclick = closeTaskDrawer;

  $('drawerMoreBtn').onclick = (e) => {
    const d = state.activeTaskDetail;
    if (!d) return;
    const html = `
      <button type="button" class="popover-item" id="actArchive">${d.archived ? 'Вернуть из журнала' : 'Убрать в журнал'}</button>
      <button type="button" class="popover-item btn-danger" id="actDelete">Удалить задачу</button>`;
    openPopover(e.currentTarget, html, (p) => {
      p.querySelector('#actArchive').onclick = async () => {
        closePopover();
        await patchActiveTask({ archived: !d.archived });
        closeTaskDrawer();
        toast(d.archived ? 'Возвращено' : 'В журнале');
      };
      p.querySelector('#actDelete').onclick = async () => {
        closePopover();
        if (!confirm(`Удалить ${d.key}?`)) return;
        await api(`/api/tasks/${d.id}`, { method: 'DELETE' });
        closeTaskDrawer();
        await loadBootstrap();
        toast('Удалено');
      };
    });
  };

  document.querySelectorAll('[data-close-modal]').forEach((btn) => {
    btn.onclick = () => { closePopover(); $(btn.dataset.closeModal).classList.remove('open'); };
  });
  document.querySelectorAll('.modal-overlay').forEach((ov) => {
    ov.addEventListener('click', (e) => { if (e.target === ov) { closePopover(); ov.classList.remove('open'); } });
  });
  document.querySelectorAll('#viewModeSwitch button').forEach((btn) => {
    btn.onclick = () => {
      state.viewMode = btn.dataset.view;
      localStorage.setItem('trk_view', state.viewMode);
      renderHeader(); renderMobileTabs(); renderView();
    };
  });

  $('drawerTitle').oninput = scheduleTextSave;
  $('drawerDescription').oninput = (e) => { autoResizeTextarea(e.target); scheduleTextSave(); };
  $('createDesc').oninput = (e) => autoResizeTextarea(e.target);

  $('addSubtaskForm').onsubmit = async (e) => {
    e.preventDefault();
    const title = $('newSubtaskInput').value.trim();
    if (!title || !state.activeTaskDetail) return;
    await api(`/api/tasks/${state.activeTaskDetail.id}/subtasks`, { method: 'POST', body: JSON.stringify({ title }) });
    $('newSubtaskInput').value = '';
    await refreshAndReload();
  };

  $('addCommentForm').onsubmit = async (e) => {
    e.preventDefault();
    const body = $('newCommentInput').value.trim();
    if (!body || !state.activeTaskDetail) return;
    await api(`/api/tasks/${state.activeTaskDetail.id}/comments`, { method: 'POST', body: JSON.stringify({ body, author: 'user' }) });
    $('newCommentInput').value = '';
    await refreshAndReload();
  };

  $('createTaskForm').onsubmit = async (e) => {
    e.preventDefault();
    const title = $('createTitle').value.trim();
    if (!title) return;
    const dr = state.createDraft;
    try {
      await api('/api/tasks', {
        method: 'POST',
        body: JSON.stringify({
          title,
          description: $('createDesc').value,
          space: dr.spaceId || undefined,
          status: dr.statusId || undefined,
          priority: dr.priority,
          due_date: null,
          labels: dr.labels,
        }),
      });
      await loadBootstrap();
      if ($('createMoreToggle').checked) {
        $('createTitle').value = '';
        $('createDesc').value = '';
        autoResizeTextarea($('createDesc'));
        $('createTitle').focus();
        toast('Задача добавлена');
      } else {
        closePopover();
        $('createModal').classList.remove('open');
      }
    } catch (err) {
      toast('Ошибка: ' + err.message);
    }
  };

  $('createTaskForm').addEventListener('keydown', (e) => {
    if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') $('createTaskForm').requestSubmit();
  });

  $('createSpaceForm').onsubmit = async (e) => {
    e.preventDefault();
    try {
      const sp = await api('/api/spaces', {
        method: 'POST',
        body: JSON.stringify({
          name: $('spaceNameInput').value,
          key: $('spaceKeyInput').value,
          color: $('spaceColorInput').value,
        }),
      });
      $('spaceModal').classList.remove('open');
      state.activeNav = `space:${sp.id}`;
      await loadBootstrap();
    } catch (err) {
      toast(err.message);
    }
  };

  $('addColumnForm').onsubmit = async (e) => {
    e.preventDefault();
    await api('/api/columns', {
      method: 'POST',
      body: JSON.stringify({ name: $('newColName').value, slug: $('newColSlug').value, color: $('newColColor').value }),
    });
    $('newColName').value = '';
    $('newColSlug').value = '';
    await loadBootstrap();
    renderColumnsManager();
  };

  $('cmdInput').oninput = () => { state.cmdSelectedIdx = 0; renderCmdList(); };
  $('cmdInput').onkeydown = (e) => {
    const items = getCmdItems($('cmdInput').value);
    if (e.key === 'ArrowDown') { e.preventDefault(); state.cmdSelectedIdx = (state.cmdSelectedIdx + 1) % Math.max(1, items.length); renderCmdList(); }
    else if (e.key === 'ArrowUp') { e.preventDefault(); state.cmdSelectedIdx = (state.cmdSelectedIdx - 1 + Math.max(1, items.length)) % Math.max(1, items.length); renderCmdList(); }
    else if (e.key === 'Enter') { e.preventDefault(); $('cmdModal').classList.remove('open'); items[state.cmdSelectedIdx]?.run(); }
  };

  document.addEventListener('keydown', (e) => {
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); openCmdPalette(); return; }
    if (e.key === 'Escape') {
      if ($('popover').classList.contains('open')) { closePopover(); return; }
      document.querySelectorAll('.modal-overlay.open').forEach((m) => m.classList.remove('open'));
      closeTaskDrawer();
      closeMobileSidebar();
      return;
    }
    const tag = (e.target?.tagName || '').toLowerCase();
    if (tag === 'input' || tag === 'textarea' || tag === 'select') return;
    if (document.querySelector('.modal-overlay.open')) return;

    if (e.key.toLowerCase() === 'c' && !e.metaKey && !e.ctrlKey) { e.preventDefault(); openCreateModal(); }
    else if (e.key === '/') { e.preventDefault(); $('boardSearchInput').focus(); }
    else if (e.key.toLowerCase() === 'b' && !e.metaKey && !e.ctrlKey) { state.viewMode = 'board'; localStorage.setItem('trk_view', 'board'); renderAll(); }
    else if (e.key.toLowerCase() === 'l' && !e.metaKey && !e.ctrlKey) { state.viewMode = 'list'; localStorage.setItem('trk_view', 'list'); renderAll(); }
  });

  if ('serviceWorker' in navigator) navigator.serviceWorker.register('/sw.js').catch(() => {});

  loadBootstrap().then(connectSse).catch(() => {});
})();
"##;
