pub const APP_JS: &str = r##"(() => {
  const state = {
    spaces: [],
    columns: [],
    tasks: [],
    labels: [],
    authEnabled: false,
    localDesktop: false,
    activeNav: 'all', // all | focus | archive | space:<id>
    viewMode: localStorage.getItem('trk_view') || 'board',
    mobileColSlug: localStorage.getItem('trk_mobile_col') || 'backlog',
    searchQuery: '',
    activeTaskDetail: null,
    descEditing: false,
    createDraft: { spaceId: '', statusId: '', priority: 0, labels: [], attachments: [] },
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

  function renderTag(label) {
    const tones = ['green', 'blue', 'gold', 'teal', 'rose', 'sand'];
    let h = 2166136261;
    const s = String(label || '').toLowerCase();
    for (let i = 0; i < s.length; i++) {
      h ^= s.charCodeAt(i);
      h = Math.imul(h, 16777619);
    }
    return `<span class="t3-tag ${tones[Math.abs(h) % tones.length]}">${escapeHtml(label)}</span>`;
  }

  const $ = (id) => document.getElementById(id);

  if (window.__TRK_MACOS__) {
    document.documentElement.classList.add('is-macos-app');
    document.addEventListener('mousedown', (event) => {
      if (event.button !== 0 || event.ctrlKey || !event.target.closest('[data-window-drag]')) return;
      if (event.target.closest('button, input, textarea, select, a, label, [contenteditable]')) return;
      event.preventDefault();
      window.ipc.postMessage('drag');
    });
  }

  const scrollTimers = new WeakMap();
  document.addEventListener('scroll', ({ target }) => {
    if (!(target instanceof HTMLElement)) return;
    target.classList.add('scrolling');
    clearTimeout(scrollTimers.get(target));
    scrollTimers.set(target, setTimeout(() => target.classList.remove('scrolling'), 750));
  }, { capture: true, passive: true });

  applyTheme(localStorage.getItem('trk_theme_v1') || 'dark');
  function applyTheme(theme) {
    document.documentElement.setAttribute('data-theme', theme);
    localStorage.setItem('trk_theme_v1', theme);
    const lbl = $('themeLabel');
    lbl.textContent = theme === 'dark' ? 'Светлая тема' : 'Тёмная тема';
    $('themeToggleBtn').title = lbl.textContent;
    const metaTheme = document.querySelector('meta[name="theme-color"]');
    if (metaTheme) metaTheme.content = getComputedStyle(document.documentElement).getPropertyValue('--bg-app').trim();
  }

  function escapeHtml(str) {
    return String(str ?? '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');
  }

  function sanitizeHref(raw) {
    const trimmed = String(raw || '').trim();
    if (/^(https?:\/\/|mailto:)/i.test(trimmed)) return trimmed;
    return null;
  }

  function renderInlineMarkdown(text) {
    const tokens = [];
    const hold = (html) => {
      const idx = tokens.length;
      tokens.push(html);
      return `\u0000T${idx}\u0000`;
    };

    // 1) Inline code first so nothing inside backticks is parsed
    let s = escapeHtml(text).replace(/`([^`\n]+)`/g, (_, code) => hold(`<code>${code}</code>`));

    // 2) Markdown links [label](url)
    s = s.replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, (m, label, url) => {
      const safe = sanitizeHref(url.replace(/&amp;/g, '&'));
      if (!safe) return m;
      return hold(`<a href="${escapeHtml(safe)}" target="_blank" rel="noopener noreferrer">${label}</a>`);
    });

    // 3) Bare http(s) URLs
    s = s.replace(/(^|[\s(])(https?:\/\/[^\s<]+)/g, (m, pre, url) => {
      let clean = url;
      let tail = '';
      while (/[.,;:!?)]$/.test(clean)) {
        tail = clean.slice(-1) + tail;
        clean = clean.slice(0, -1);
      }
      const safe = sanitizeHref(clean.replace(/&amp;/g, '&'));
      if (!safe) return m;
      return pre + hold(`<a href="${escapeHtml(safe)}" target="_blank" rel="noopener noreferrer">${clean}</a>`) + tail;
    });

    // 4) Bold, strikethrough, italic (safe for Cyrillic & snake_case)
    s = s.replace(/\*\*([^\n*](?:[\s\S]*?[^\n*])?)\*\*/g, '<strong>$1</strong>');
    s = s.replace(/__([^\n_](?:[\s\S]*?[^\n_])?)__/g, '<strong>$1</strong>');
    s = s.replace(/~~([^\n~](?:[\s\S]*?[^\n~])?)~~/g, '<del>$1</del>');
    s = s.replace(/(^|[\s([{"«])\*([^\s*](?:[^*\n]*?[^\s*])?)\*(?=$|[\s.,;:!?)\]}"»])/g, '$1<em>$2</em>');
    s = s.replace(/(^|[\s([{"«])_([^\s_](?:[^_\n]*?[^\s_])?)_(?=$|[\s.,;:!?)\]}"»])/g, '$1<em>$2</em>');

    return s.replace(/\u0000T(\d+)\u0000/g, (_, i) => tokens[Number(i)]);
  }

  function renderMarkdown(src, opts = {}) {
    const raw = String(src || '').replace(/\r\n?/g, '\n');
    if (!raw.trim()) return '';
    const lines = raw.split('\n');
    const out = [];
    let i = 0;

    const isBlockStart = (ln) =>
      /^\s*```/.test(ln) ||
      /^\s{0,3}#{1,4}\s+/.test(ln) ||
      /^\s*([-*_])\1{2,}\s*$/.test(ln) ||
      /^\s*>\s?/.test(ln) ||
      /^\s*[-*+•]\s+/.test(ln) ||
      /^\s*\d+\.\s+/.test(ln);

    while (i < lines.length) {
      const line = lines[i];
      if (!line.trim()) {
        i++;
        continue;
      }

      // Fenced code block
      if (/^\s*```/.test(line)) {
        i++;
        const codeLines = [];
        while (i < lines.length && !/^\s*```/.test(lines[i])) {
          codeLines.push(lines[i]);
          i++;
        }
        if (i < lines.length) i++;
        out.push(`<pre><code>${escapeHtml(codeLines.join('\n'))}</code></pre>`);
        continue;
      }

      // Heading
      const hm = line.match(/^\s{0,3}(#{1,4})\s+(.*)$/);
      if (hm) {
        const lvl = hm[1].length;
        out.push(`<h${lvl}>${renderInlineMarkdown(hm[2].trim())}</h${lvl}>`);
        i++;
        continue;
      }

      // Horizontal rule
      if (/^\s*([-*_])\1{2,}\s*$/.test(line)) {
        out.push('<hr />');
        i++;
        continue;
      }

      // GFM Table
      if (line.includes('|') && i + 1 < lines.length && /^\s*\|?(\s*:?-+:?\s*\|)+\s*:?-+:?\s*\|?\s*$/.test(lines[i + 1])) {
        const splitRow = (r) => r.trim().replace(/^\|/, '').replace(/\|$/, '').split('|').map((c) => c.trim());
        const headers = splitRow(line);
        i += 2;
        const rows = [];
        while (i < lines.length && lines[i].trim() && lines[i].includes('|')) {
          rows.push(splitRow(lines[i]));
          i++;
        }
        const thead = `<thead><tr>${headers.map((h) => `<th>${renderInlineMarkdown(h)}</th>`).join('')}</tr></thead>`;
        const tbody = rows.length
          ? `<tbody>${rows.map((r) => `<tr>${headers.map((_, idx) => `<td>${renderInlineMarkdown(r[idx] || '')}</td>`).join('')}</tr>`).join('')}</tbody>`
          : '';
        out.push(`<table>${thead}${tbody}</table>`);
        continue;
      }

      // Blockquote
      if (/^\s*>\s?/.test(line)) {
        const qLines = [];
        while (i < lines.length && /^\s*>\s?/.test(lines[i])) {
          qLines.push(lines[i].replace(/^\s*>\s?/, ''));
          i++;
        }
        out.push(`<blockquote>${renderMarkdown(qLines.join('\n'), { ...opts, interactiveCheckboxes: false })}</blockquote>`);
        continue;
      }

      // Unordered / Checklist
      if (/^\s*[-*+•]\s+/.test(line)) {
        const items = [];
        let allCheck = true;
        while (i < lines.length && /^\s*[-*+•]\s+/.test(lines[i])) {
          const lineIdx = i;
          const body = lines[i].replace(/^\s*[-*+•]\s+/, '');
          const cb = body.match(/^\[( |x|X)\]\s+(.*)$/);
          if (cb) {
            const checked = cb[1].toLowerCase() === 'x';
            items.push({ check: true, checked, text: cb[2], lineIdx });
          } else {
            allCheck = false;
            items.push({ check: false, text: body, lineIdx });
          }
          i++;
        }
        const cls = allCheck ? ' class="md-checklist"' : '';
        const lis = items
          .map((it) => {
            if (it.check) {
              const attr = opts.interactiveCheckboxes ? `data-md-cb-line="${it.lineIdx}"` : 'disabled';
              return `<li class="md-check-item ${it.checked ? 'checked' : ''}"><input type="checkbox" class="task-check" ${it.checked ? 'checked' : ''} ${attr} /><span>${renderInlineMarkdown(it.text)}</span></li>`;
            }
            return `<li>${renderInlineMarkdown(it.text)}</li>`;
          })
          .join('');
        out.push(`<ul${cls}>${lis}</ul>`);
        continue;
      }

      // Ordered list
      if (/^\s*\d+\.\s+/.test(line)) {
        const items = [];
        while (i < lines.length && /^\s*\d+\.\s+/.test(lines[i])) {
          items.push(lines[i].replace(/^\s*\d+\.\s+/, ''));
          i++;
        }
        out.push(`<ol>${items.map((t) => `<li>${renderInlineMarkdown(t)}</li>`).join('')}</ol>`);
        continue;
      }

      // Paragraph
      const pLines = [];
      while (i < lines.length && lines[i].trim() && !isBlockStart(lines[i])) {
        pLines.push(lines[i]);
        i++;
      }
      out.push(`<p>${pLines.map(renderInlineMarkdown).join('<br />')}</p>`);
    }

    return out.join('');
  }

  function toggleMarkdownCheckbox(src, lineIndex, checked) {
    const lines = String(src || '').replace(/\r\n?/g, '\n').split('\n');
    if (lineIndex < 0 || lineIndex >= lines.length) return src;
    lines[lineIndex] = lines[lineIndex].replace(/^(\s*[-*+•]\s+)\[( |x|X)\]/, `$1[${checked ? 'x' : ' '}]`);
    return lines.join('\n');
  }

  function formatBytes(bytes) {
    if (bytes == null) return '';
    if (bytes < 1024) return `${bytes} Б`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1).replace(/\.0$/, '')} КБ`;
    if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1).replace(/\.0$/, '')} МБ`;
    return `${(bytes / (1024 * 1024 * 1024)).toFixed(1)} ГБ`;
  }

  const ICON_CLIP = `<svg width="11" height="11" viewBox="0 0 16 16" fill="none"><path d="M11.2 4.8L6.1 9.9a1.6 1.6 0 1 0 2.3 2.3l5.1-5.1a3.2 3.2 0 1 0-4.5-4.5L3.6 8a4.8 4.8 0 0 0 6.8 6.8l4.2-4.2" stroke="currentColor" stroke-width="1.45" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
  const ICON_FOLDER = `<svg width="15" height="15" viewBox="0 0 16 16" fill="none"><path d="M1.8 4.5A1.5 1.5 0 0 1 3.3 3h3l1.4 1.5h5A1.5 1.5 0 0 1 14.2 6v5.5A1.5 1.5 0 0 1 12.7 13H3.3a1.5 1.5 0 0 1-1.5-1.5v-7z" stroke="currentColor" stroke-width="1.35" stroke-linejoin="round"/></svg>`;
  const ICON_FILE = `<svg width="15" height="15" viewBox="0 0 16 16" fill="none"><path d="M4 2.2h5.2L12.5 5.5v8.3a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V3.2a1 1 0 0 1 1-1z" stroke="currentColor" stroke-width="1.35" stroke-linejoin="round"/><path d="M9 2.2V5.8h3.5" stroke="currentColor" stroke-width="1.35" stroke-linejoin="round"/></svg>`;
  const ICON_FINDER = `<svg width="14" height="14" viewBox="0 0 16 16" fill="none"><path d="M6.5 3.5H3.5a1 1 0 0 0-1 1v8a1 1 0 0 0 1 1h8a1 1 0 0 0 1-1v-3M9.5 2.5h4v4M13.5 2.5L7.5 8.5" stroke="currentColor" stroke-width="1.35" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
  const ICON_COPY = `<svg width="13.5" height="13.5" viewBox="0 0 16 16" fill="none"><rect x="5.2" y="5.2" width="8.3" height="8.3" rx="1.6" stroke="currentColor" stroke-width="1.35"/><path d="M10.8 5.2V3.8a1.5 1.5 0 0 0-1.5-1.5H3.8a1.5 1.5 0 0 0-1.5 1.5v5.5a1.5 1.5 0 0 0 1.5 1.5h1.4" stroke="currentColor" stroke-width="1.35"/></svg>`;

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
    const c = escapeHtml(col?.color || '#8E95A2');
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
    el.style.height = el.scrollHeight + 'px';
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
    let left = anchorEl.closest('#drawerProps') ? rect.right - popRect.width : rect.left;
    if (top + popRect.height > window.innerHeight - 12) {
      top = Math.max(12, rect.top - popRect.height - 6);
    }
    if (left + popRect.width > window.innerWidth - 12) {
      left = Math.max(12, window.innerWidth - popRect.width - 12);
    }
    p.style.top = `${top}px`;
    p.style.left = `${Math.max(12, left)}px`;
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
    state.localDesktop = Boolean(data.local_desktop);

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

    $('viewModeSwitch').hidden = state.activeNav === 'archive';
    document.querySelectorAll('#viewModeSwitch button').forEach((b) => {
      b.classList.toggle('active', b.dataset.view === state.viewMode);
      b.setAttribute('aria-pressed', b.dataset.view === state.viewMode);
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
    tabs.style.display = state.viewMode === 'board' && state.activeNav !== 'archive' ? '' : 'none';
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
      $('boardScroll').hidden = true;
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

    const tagEls = (t.labels || []).slice(0, 3).map(renderTag);
    if (t.subtask_total > 0) {
      tagEls.push(`<span class="subtask-pill">${ICON_CHECK}<span>${t.subtask_done}/${t.subtask_total}</span></span>`);
    }
    if (t.attachment_count > 0) {
      tagEls.push(`<span class="attach-pill" title="Файлы и папки: ${t.attachment_count}">${ICON_CLIP}<span>${t.attachment_count}</span></span>`);
    }

    const tagsBlock = tagEls.length ? `<div class="card-tags">${tagEls.join('')}</div>` : '';
    const ageTitle = `Создана ${createdStr} · В колонке «${col?.name || ''}»: ${age.longLabel}`;

    return `
      <article class="card ${isDone ? 'done-card' : ''}" draggable="true" tabindex="0" role="button" data-task-id="${t.id}" data-pos="${t.position}">
        <div class="card-title">${escapeHtml(t.title)}</div>
        ${tagsBlock}
        <div class="card-footer">
          <div class="card-key-group">
            ${spaceBadge(t.space_color, t.space_name)}
            <span class="card-key">${escapeHtml(t.key)}</span>
            ${prio}
          </div>
          <div class="card-meta-right">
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
          <div class="column ${mobileActive} ${colTasks.length ? '' : 'empty'}" data-col-id="${col.id}">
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
    updateBoardScroll();
  }

  function updateBoardScroll() {
    const board = $('boardContainer');
    const end = board.scrollWidth - board.clientWidth;
    $('boardScroll').hidden = end <= 1;
    $('prevColumn').disabled = board.scrollLeft <= 1;
    $('nextColumn').disabled = board.scrollLeft >= end - 1;
  }

  function scrollBoard(direction) {
    const [first, second] = $('boardContainer').children;
    if (!second) return;
    $('boardContainer').scrollBy({ left: direction * (second.offsetLeft - first.offsetLeft) });
  }

  $('boardContainer').addEventListener('scroll', updateBoardScroll, { passive: true });
  new ResizeObserver(updateBoardScroll).observe($('boardContainer'));
  $('prevColumn').onclick = () => scrollBoard(-1);
  $('nextColumn').onclick = () => scrollBoard(1);

  function activateOnKey(event) {
    if (event.target !== event.currentTarget || !['Enter', ' '].includes(event.key)) return;
    event.preventDefault();
    event.currentTarget.click();
  }

  function bindBoardInteractions() {
    document.querySelectorAll('.card').forEach((card) => {
      card.onclick = () => openTaskDrawer(card.dataset.taskId);
      card.onkeydown = activateOnKey;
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
      row.onclick = (event) => {
        if (!event.target.closest('input')) openTaskDrawer(row.dataset.listTask);
      };
      row.onkeydown = activateOnKey;
    });

    wrap.querySelectorAll('[data-complete]').forEach((checkbox) => {
      checkbox.onchange = async () => {
        checkbox.disabled = true;
        try {
          await api(`/api/tasks/${checkbox.dataset.complete}/move`, {
            method: 'POST',
            body: JSON.stringify({ status: checkbox.dataset.destination }),
          });
          await loadBootstrap();
        } catch (err) {
          checkbox.checked = !checkbox.checked;
          checkbox.disabled = false;
          toast('Ошибка: ' + err.message);
        }
      };
    });
  }

  function renderListRow(t) {
    const col = state.columns.find((c) => c.id === t.status_id);
    const createdStr = formatCreatedDate(t.created_at);
    const age = getColumnAge(t.status_changed_at || t.updated_at || t.created_at, col?.is_done);
    const tags = (t.labels || []).slice(0, 2).map(renderTag).join('');
    const destination = state.columns.find((c) => c.is_done !== col?.is_done);
    const action = col?.is_done ? 'Вернуть в работу' : 'Завершить';

    return `
      <div class="list-row ${col?.is_done ? 'done' : ''}" data-list-task="${t.id}" tabindex="0">
        <input type="checkbox" class="task-check" data-complete="${t.id}" data-destination="${destination?.id || ''}"
          aria-label="${action}: ${escapeHtml(t.title)}" title="${destination ? escapeHtml(destination.name) : 'Нет подходящей колонки'}"
          ${col?.is_done ? 'checked' : ''} ${!destination || t.archived ? 'disabled' : ''} />
        <span class="list-row-title">${escapeHtml(t.title)}</span>
        ${tags}
        ${priorityIcon(t.priority, false)}
        ${t.subtask_total > 0 ? `<span class="subtask-pill">${t.subtask_done}/${t.subtask_total}</span>` : ''}
        ${t.attachment_count > 0 ? `<span class="attach-pill" title="Файлов и папок: ${t.attachment_count}">${ICON_CLIP}${t.attachment_count}</span>` : ''}
        <span class="card-key-group">${spaceBadge(t.space_color, t.space_name)}<span class="card-key">${escapeHtml(t.key)}</span></span>
        <span class="card-age" title="Создана ${createdStr} · В колонке: ${age.longLabel}">
          <span class="desktop-only">${createdStr}</span>
          <span class="age-pill ${age.cls}">${age.shortLabel}</span>
        </span>
      </div>`;
  }

  // Task Detail Drawer
  function renderDescriptionPreview(text) {
    const view = $('drawerDescView');
    const raw = String(text || '');
    if (!raw.trim()) {
      view.classList.add('empty');
      view.textContent = 'Добавить описание (поддерживается Markdown)…';
      return;
    }
    view.classList.remove('empty');
    view.innerHTML = renderMarkdown(raw, { interactiveCheckboxes: true });
    view.querySelectorAll('input[data-md-cb-line]').forEach((cb) => {
      cb.addEventListener('click', (e) => e.stopPropagation());
      cb.onchange = async (e) => {
        e.stopPropagation();
        const d = state.activeTaskDetail;
        if (!d) return;
        const lineIdx = parseInt(cb.dataset.mdCbLine, 10);
        const current = $('drawerDescription').value || d.description || '';
        const next = toggleMarkdownCheckbox(current, lineIdx, cb.checked);
        d.description = next;
        $('drawerDescription').value = next;
        renderDescriptionPreview(next);
        await patchActiveTask({ description: next });
      };
    });
  }

  function setDescEditing(editing, focus = false) {
    state.descEditing = Boolean(editing);
    $('drawerDescBlock').classList.toggle('editing', state.descEditing);
    $('toggleDescEditBtn').textContent = state.descEditing ? 'Готово' : 'Редактировать';
    $('drawerDescHint').textContent = state.descEditing ? 'Markdown · ⌘Enter — готово' : 'Markdown';
    if (state.descEditing) {
      const ta = $('drawerDescription');
      autoResizeTextarea(ta);
      if (focus) {
        ta.focus();
        const len = ta.value.length;
        ta.setSelectionRange(len, len);
      }
    } else {
      savePendingText();
      renderDescriptionPreview($('drawerDescription').value);
    }
  }

  async function openTaskDrawer(taskId) {
    try {
      savePendingText();
      state.descEditing = false;
      state.activeTaskDetail = await api(`/api/tasks/${taskId}`);
      renderDrawer();
      $('backdrop').classList.add('open');
      $('taskDrawer').inert = false;
      $('taskDrawer').setAttribute('aria-hidden', 'false');
      $('taskDrawer').classList.add('open');
      $('taskDrawer').querySelector('.drawer-body').scrollTop = 0;
      $('drawerCloseBtn').focus({ preventScroll: true });
    } catch (err) {
      toast('Ошибка: ' + err.message);
    }
  }

  async function refreshOpenDrawer(taskId) {
    try {
      const detail = await api(`/api/tasks/${taskId}`);
      if (state.activeTaskDetail?.id !== taskId) return;
      state.activeTaskDetail = detail;
      const activeEl = document.activeElement;
      if (activeEl === $('drawerTitle') || activeEl === $('drawerDescription') || state.descEditing) renderDrawerListsOnly();
      else renderDrawer();
    } catch (_) {}
  }

  function closeTaskDrawer() {
    closePopover();
    savePendingText();
    if ($('taskDrawer').contains(document.activeElement)) document.activeElement.blur();
    state.descEditing = false;
    state.activeTaskDetail = null;
    $('taskDrawer').classList.remove('file-drag-over');
    $('drawerAttachmentsGroup').classList.remove('drag-active');
    $('taskDrawer').inert = true;
    $('taskDrawer').setAttribute('aria-hidden', 'true');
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
    $('drawerDescBlock').classList.toggle('editing', state.descEditing);
    $('toggleDescEditBtn').textContent = state.descEditing ? 'Готово' : 'Редактировать';
    $('drawerDescHint').textContent = state.descEditing ? 'Markdown · ⌘Enter — готово' : 'Markdown';
    if (!state.saveTimer) {
      $('drawerTitle').value = d.title;
      autoResizeTextarea($('drawerTitle'));
      $('drawerDescription').value = d.description || '';
      autoResizeTextarea($('drawerDescription'));
      renderDescriptionPreview(d.description || '');
    }

    $('drawerTiming').textContent = `Создана ${createdStr} · В колонке «${col?.name || ''}»: ${age.longLabel}`;

    const syncLocked = Boolean(d.manual_status_lock);
    const linksHtml = (d.links || []).length
      ? `<div class="prop-pill group-row sync-links-row">Связи
          <span class="prop-value sync-links-list">${d.links.map((lk) => {
            const label = lk.label || lk.external_id;
            const safeUrl = sanitizeHref(lk.external_id || '');
            const tip = `${lk.kind}: ${lk.external_id}${lk.segment ? ' (' + lk.segment + ')' : ''}`;
            return safeUrl
              ? `<a class="sync-link-chip" href="${escapeHtml(safeUrl)}" target="_blank" rel="noopener noreferrer" title="${escapeHtml(tip)}">${escapeHtml(label)}</a>`
              : `<span class="sync-link-chip" title="${escapeHtml(tip)}">${escapeHtml(label)}</span>`;
          }).join('')}</span>
        </div>`
      : '';

    $('drawerProps').innerHTML = `
      <button type="button" class="prop-pill group-row" id="dStatusPill">Статус
        <span class="prop-value">${statusIcon(col, 16)}${escapeHtml(col?.name || '')}</span>
      </button>
      <button type="button" class="prop-pill group-row" id="dPrioPill">Приоритет
        <span class="prop-value">${priorityIcon(d.priority)}${prioObj.label}</span>
      </button>
      <button type="button" class="prop-pill group-row" id="dSpacePill">Пространство
        <span class="prop-value">${iconT3AreaCube(sp?.color, 16)}${escapeHtml(sp?.name || '')}</span>
      </button>
      <button type="button" class="prop-pill group-row" id="dTagsPill">Теги
        <span class="prop-value">${hasLabels ? d.labels.map(renderTag).join('') : 'Добавить'}</span>
      </button>
      <button type="button" class="prop-pill group-row" id="dSyncLockPill" title="${syncLocked ? 'Статус закреплён вручную — фоновый синк не двигает карточку. Нажмите, чтобы включить автосинк.' : 'Фоновый Track Sync может автоматически обновлять статус. Нажмите, чтобы закрепить статус вручную.'}">Автосинк
        <span class="prop-value"><span class="sync-dot ${syncLocked ? 'locked' : 'auto'}"></span>${syncLocked ? 'Закреплён вручную' : 'Включён'}</span>
      </button>
      ${linksHtml}
    `;

    $('dStatusPill').onclick = (e) => openStatusPicker(e.currentTarget, d.status_id, (id) => patchActiveTask({ status: id }));
    $('dPrioPill').onclick = (e) => openPriorityPicker(e.currentTarget, d.priority || 0, (p) => patchActiveTask({ priority: p }));
    $('dSpacePill').onclick = (e) => openSpacePicker(e.currentTarget, d.space_id, (id) => patchActiveTask({ space: id }));
    $('dTagsPill').onclick = (e) => openTagsPicker(e.currentTarget, d.labels || [], (lbls) => patchActiveTask({ labels: lbls }));
    $('dSyncLockPill').onclick = async () => {
      const nextLock = !Boolean(state.activeTaskDetail?.manual_status_lock);
      await patchActiveTask({ manual_status_lock: nextLock });
      toast(nextLock ? 'Статус закреплён вручную' : 'Автосинк статуса включён');
    };

    renderDrawerListsOnly();
  }

  function renderDrawerListsOnly() {
    const d = state.activeTaskDetail;
    if (!d) return;

    // Local files & folders attachments
    const atts = d.attachments || [];
    $('pickAttachmentBtn').hidden = !state.localDesktop;
    $('drawerAttachmentCount').textContent = atts.length ? String(atts.length) : '';
    $('drawerAttachments').innerHTML = atts
      .map((att) => {
        const isDir = att.kind === 'dir';
        const iconCls = !att.exists ? 'missing' : (isDir ? 'dir' : 'file');
        let meta = '';
        if (!att.exists) {
          meta = `<span class="att-meta-pill missing">не найден</span>`;
        } else if (isDir && att.item_count != null) {
          meta = `<span class="att-meta-pill">${att.item_count} эл.</span>`;
        } else if (!isDir && att.size_bytes != null) {
          meta = `<span class="att-meta-pill">${formatBytes(att.size_bytes)}</span>`;
        }
        return `
          <div class="group-row attachment-row ${att.exists ? '' : 'missing'}">
            <span class="att-icon ${iconCls}">${isDir ? ICON_FOLDER : ICON_FILE}</span>
            <div class="att-main" data-att-open="${att.id}" data-att-path="${escapeHtml(att.path)}" title="${escapeHtml(att.path)}">
              <div class="att-title-line">
                <span class="att-name">${escapeHtml(att.name)}</span>
                ${meta}
              </div>
              <div class="att-path">${escapeHtml(att.display_path)}</div>
              ${att.note ? `<div class="att-note">${escapeHtml(att.note)}</div>` : ''}
            </div>
            <div class="att-actions">
              ${state.localDesktop ? `<button type="button" class="btn-icon" data-att-reveal="${att.id}" title="Показать в Finder">${ICON_FINDER}</button>` : ''}
              <button type="button" class="btn-icon" data-att-copy="${escapeHtml(att.path)}" title="Копировать путь">${ICON_COPY}</button>
              <button type="button" class="btn-icon att-del" data-att-del="${att.id}" title="Открепить от задачи">✕</button>
            </div>
          </div>`;
      })
      .join('');

    $('drawerAttachments').querySelectorAll('[data-att-open]').forEach((el) => {
      el.onclick = async () => {
        if (state.localDesktop) {
          try {
            await api(`/api/attachments/${el.dataset.attOpen}/open`, { method: 'POST', body: JSON.stringify({ reveal: false }) });
          } catch (err) {
            toast(err.message);
          }
        } else {
          try {
            await navigator.clipboard.writeText(el.dataset.attPath || '');
            toast('Путь скопирован');
          } catch (_) {
            toast(el.dataset.attPath || '');
          }
        }
      };
    });
    $('drawerAttachments').querySelectorAll('[data-att-reveal]').forEach((btn) => {
      btn.onclick = async (e) => {
        e.stopPropagation();
        try {
          await api(`/api/attachments/${btn.dataset.attReveal}/open`, { method: 'POST', body: JSON.stringify({ reveal: true }) });
        } catch (err) {
          toast(err.message);
        }
      };
    });
    $('drawerAttachments').querySelectorAll('[data-att-copy]').forEach((btn) => {
      btn.onclick = async (e) => {
        e.stopPropagation();
        try {
          await navigator.clipboard.writeText(btn.dataset.attCopy || '');
          toast('Путь скопирован');
        } catch (_) {
          toast('Не удалось скопировать путь');
        }
      };
    });
    $('drawerAttachments').querySelectorAll('[data-att-del]').forEach((btn) => {
      btn.onclick = async (e) => {
        e.stopPropagation();
        try {
          await api(`/api/attachments/${btn.dataset.attDel}`, { method: 'DELETE' });
          await refreshAndReload();
          toast('Откреплено');
        } catch (err) {
          toast(err.message);
        }
      };
    });

    const sts = d.subtasks || [];
    $('drawerSubtaskProgress').textContent = sts.length ? `${sts.filter((s) => s.done).length}/${sts.length}` : '';

    $('drawerSubtasks').innerHTML = sts
      .map(
        (st) => `
      <div class="group-row subtask-row ${st.done ? 'done' : ''}">
        <input type="checkbox" class="task-check" aria-label="${escapeHtml(st.title)}" ${st.done ? 'checked' : ''} data-toggle-st="${st.id}" />
        <span>${escapeHtml(st.title)}</span>
        <button type="button" class="btn-icon del-st" data-del-st="${st.id}" title="Удалить подзадачу">✕</button>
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
          return `<div class="group-row comment-item activity"><span>${escapeHtml(c.body)}</span><span>${formatRelativeTime(c.created_at)}</span></div>`;
        }
        return `
          <div class="group-row comment-item">
            <div class="comment-meta"><span>${escapeHtml(c.author)}</span><span>${formatRelativeTime(c.created_at)}</span></div>
            <div class="comment-body md-content">${renderMarkdown(c.body)}</div>
          </div>`;
      })
      .join('');
  }

  async function openNativePathPicker() {
    const res = await api('/api/system/pick-paths', { method: 'POST', body: '{}' });
    return Array.isArray(res?.paths) ? res.paths : [];
  }

  async function attachPathsToActiveTask(paths) {
    const taskId = state.activeTaskDetail?.id;
    if (!taskId || !Array.isArray(paths) || !paths.length) return;
    let added = 0;
    let lastError = null;
    for (const path of paths) {
      const clean = String(path || '').trim();
      if (!clean) continue;
      try {
        await api(`/api/tasks/${taskId}/attachments`, {
          method: 'POST',
          body: JSON.stringify({ path: clean }),
        });
        added++;
      } catch (err) {
        lastError = err;
      }
    }
    if (added > 0) {
      await refreshAndReload();
      toast(added === 1 ? 'Прикреплено к задаче' : `Прикреплено: ${added}`);
    } else if (lastError) {
      toast('Ошибка: ' + lastError.message);
    }
  }

  async function refreshAndReload() {
    if (!state.activeTaskDetail) return;
    await refreshOpenDrawer(state.activeTaskDetail.id);
    await loadBootstrap();
  }

  async function patchActiveTask(patch) {
    const taskId = state.activeTaskDetail?.id;
    if (!taskId) return;
    $('drawerSaveState').textContent = 'Сохранение…';
    try {
      const detail = await api(`/api/tasks/${taskId}`, {
        method: 'PATCH',
        body: JSON.stringify(patch),
      });
      if (state.activeTaskDetail?.id === taskId) {
        state.activeTaskDetail = detail;
        renderDrawer();
      }
      await loadBootstrap();
    } catch (err) {
      if (state.activeTaskDetail?.id === taskId) $('drawerSaveState').textContent = 'Ошибка';
      toast(err.message);
    }
  }

  function savePendingText() {
    if (!state.saveTimer) return;
    clearTimeout(state.saveTimer);
    state.saveTimer = null;
    patchActiveTask({
      title: $('drawerTitle').value,
      description: $('drawerDescription').value,
    });
  }

  function scheduleTextSave() {
    clearTimeout(state.saveTimer);
    state.saveTimer = setTimeout(savePendingText, 450);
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
      attachments: [],
    };
    $('createTitle').value = '';
    $('createDesc').value = '';
    autoResizeTextarea($('createDesc'));
    renderCreateAttachments();
    renderCreatePills();
    $('createModal').classList.add('open');
    setTimeout(() => $('createTitle').focus(), 20);
  }

  function pathBasename(p) {
    const trimmed = String(p || '').replace(/\/+$/, '');
    if (!trimmed) return '/';
    const idx = trimmed.lastIndexOf('/');
    return idx >= 0 ? trimmed.slice(idx + 1) : trimmed;
  }

  function renderCreateAttachments() {
    const list = state.createDraft.attachments || [];
    $('createAttachments').innerHTML = list
      .map(
        (p, idx) => `
      <span class="create-att-chip" title="${escapeHtml(p)}">
        ${ICON_CLIP}
        <span>${escapeHtml(pathBasename(p))}</span>
        <button type="button" data-rm-create-att="${idx}" aria-label="Убрать">✕</button>
      </span>`
      )
      .join('');
    $('createAttachments').querySelectorAll('[data-rm-create-att]').forEach((btn) => {
      btn.onclick = () => {
        const idx = parseInt(btn.dataset.rmCreateAtt, 10);
        state.createDraft.attachments.splice(idx, 1);
        renderCreateAttachments();
        renderCreatePills();
      };
    });
  }

  function addDraftAttachments(paths) {
    const dr = state.createDraft;
    if (!Array.isArray(dr.attachments)) dr.attachments = [];
    let added = 0;
    for (const p of paths || []) {
      const clean = String(p || '').trim();
      if (clean && !dr.attachments.includes(clean)) {
        dr.attachments.push(clean);
        added++;
      }
    }
    renderCreateAttachments();
    renderCreatePills();
    return added;
  }

  function renderCreatePills() {
    const dr = state.createDraft;
    const sp = state.spaces.find((s) => s.id === dr.spaceId) || state.spaces[0];
    const col = state.columns.find((c) => c.id === dr.statusId) || state.columns[0];
    const prioObj = PRIORITIES.find((p) => p.value === dr.priority) || PRIORITIES[0];
    const attCount = (dr.attachments || []).length;

    const spPill = $('createSpacePill');
    spPill.innerHTML = `${iconT3AreaCube(sp?.color || '#38B26E', 16)}<span style="font-weight:600;color:var(--text-primary)">${escapeHtml(sp?.name || 'Пространство')}</span>`;
    spPill.onclick = (e) => openSpacePicker(e.currentTarget, dr.spaceId, (id) => { dr.spaceId = id; renderCreatePills(); });

    $('createProps').innerHTML = `
      <button type="button" class="prop-pill filled" id="cStatusPill">${statusIcon(col, 15)}<span>${escapeHtml(col?.name || '')}</span></button>
      <button type="button" class="prop-pill ${dr.priority ? 'filled' : ''}" id="cPrioPill">${priorityIcon(dr.priority, true)}<span>${dr.priority ? prioObj.label : 'Приоритет'}</span></button>
      <button type="button" class="prop-pill ${dr.labels.length ? 'filled' : ''}" id="cTagsPill">${ICON_TAG}<span>${dr.labels.length ? escapeHtml(dr.labels.join(', ')) : 'Теги'}</span></button>
      ${state.localDesktop ? `<button type="button" class="prop-pill ${attCount ? 'filled' : ''}" id="cAttachPill">${ICON_CLIP}<span>${attCount ? `Файлы (${attCount})` : 'Файл / папка'}</span></button>` : ''}
    `;

    $('cStatusPill').onclick = (e) => openStatusPicker(e.currentTarget, dr.statusId, (id) => { dr.statusId = id; renderCreatePills(); });
    $('cPrioPill').onclick = (e) => openPriorityPicker(e.currentTarget, dr.priority, (p) => { dr.priority = p; renderCreatePills(); });
    $('cTagsPill').onclick = (e) => openTagsPicker(e.currentTarget, dr.labels, (lbls) => { dr.labels = lbls; renderCreatePills(); });
    const cAttach = $('cAttachPill');
    if (cAttach) {
      cAttach.onclick = async () => {
        cAttach.disabled = true;
        try {
          const paths = await openNativePathPicker();
          addDraftAttachments(paths);
        } catch (err) {
          toast('Ошибка: ' + err.message);
        } finally {
          cAttach.disabled = false;
        }
      };
    }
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
    $('settingsSpaces').innerHTML = state.spaces.map((space) => `
      <button type="button" class="group-row" data-space="${space.id}">
        ${iconT3AreaCube(space.color, 17)}<span>${escapeHtml(space.name)}</span><span class="mono">${escapeHtml(space.key)}</span>
      </button>`).join('');
    $('settingsSpaces').querySelectorAll('[data-space]').forEach((button) => {
      button.onclick = () => {
        $('settingsModal').classList.remove('open');
        selectNav(`space:${button.dataset.space}`);
      };
    });
    $('settingsModal').classList.add('open');
  }

  function renderColumnsManager() {
    $('columnsManagerList').innerHTML = state.columns
      .map(
        (col) => `
      <div class="group-row column-setting">
        ${statusIcon(col, 16)}
        <input class="ghost-input" aria-label="Название колонки" value="${escapeHtml(col.name)}" data-col-rename="${col.id}" />
        <label>Готово
          <input type="checkbox" role="switch" class="switch" aria-label="Завершать задачи в колонке «${escapeHtml(col.name)}»" ${col.is_done ? 'checked' : ''} data-col-done="${col.id}" />
        </label>
        <button type="button" class="btn-icon" title="Удалить колонку" data-col-del="${col.id}">✕</button>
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
  $('settingsAddSpaceBtn').onclick = () => {
    $('settingsModal').classList.remove('open');
    $('addSpaceBtn').click();
  };
  $('addSpaceBtn').onclick = () => {
    closeMobileSidebar();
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
        clearTimeout(state.saveTimer);
        state.saveTimer = null;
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

  $('drawerTitle').oninput = (e) => { autoResizeTextarea(e.target); scheduleTextSave(); };
  window.addEventListener('resize', () => {
    if (!state.activeTaskDetail) return;
    autoResizeTextarea($('drawerTitle'));
    autoResizeTextarea($('drawerDescription'));
  });
  $('drawerTitle').onkeydown = (e) => {
    if (e.key === 'Enter' && !e.isComposing) { e.preventDefault(); setDescEditing(true, true); }
  };
  $('drawerDescView').onclick = (e) => {
    if (e.target.closest('a, input, button, label')) return;
    const sel = window.getSelection();
    if (sel && sel.toString().length > 0) return;
    setDescEditing(true, true);
  };
  $('drawerDescView').onkeydown = (e) => {
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      setDescEditing(true, true);
    }
  };
  $('toggleDescEditBtn').onmousedown = (e) => e.preventDefault();
  $('toggleDescEditBtn').onclick = () => setDescEditing(!state.descEditing, !state.descEditing);
  $('drawerDescription').oninput = (e) => { autoResizeTextarea(e.target); scheduleTextSave(); };
  $('drawerDescription').onkeydown = (e) => {
    if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') {
      e.preventDefault();
      setDescEditing(false);
    }
  };
  $('drawerDescription').onblur = () => {
    if (state.descEditing) setDescEditing(false);
  };
  $('createDesc').oninput = (e) => autoResizeTextarea(e.target);

  $('pickAttachmentBtn').onclick = async () => {
    if (!state.activeTaskDetail) return;
    const btn = $('pickAttachmentBtn');
    btn.disabled = true;
    try {
      const paths = await openNativePathPicker();
      await attachPathsToActiveTask(paths);
    } catch (err) {
      toast('Ошибка: ' + err.message);
    } finally {
      btn.disabled = false;
    }
  };

  $('addAttachmentForm').onsubmit = async (e) => {
    e.preventDefault();
    const raw = $('newAttachmentPath').value.trim();
    if (!raw || !state.activeTaskDetail) return;
    try {
      await api(`/api/tasks/${state.activeTaskDetail.id}/attachments`, {
        method: 'POST',
        body: JSON.stringify({ path: raw }),
      });
      $('newAttachmentPath').value = '';
      await refreshAndReload();
      toast('Прикреплено к задаче');
    } catch (err) {
      toast('Ошибка: ' + err.message);
    }
  };

  window.__trkSetFileDrag = (active) => {
    const on = Boolean(active);
    const drawerOpen = Boolean(state.activeTaskDetail && $('taskDrawer').classList.contains('open'));
    $('taskDrawer').classList.toggle('file-drag-over', on && drawerOpen);
    $('drawerAttachmentsGroup').classList.toggle('drag-active', on && drawerOpen);
  };

  window.__trkOnFileDrop = async (paths) => {
    $('taskDrawer').classList.remove('file-drag-over');
    $('drawerAttachmentsGroup').classList.remove('drag-active');
    if (!Array.isArray(paths) || !paths.length) return;
    if ($('createModal').classList.contains('open')) {
      const added = addDraftAttachments(paths);
      if (added > 0) toast(added === 1 ? 'Добавлено к новой задаче' : `Добавлено: ${added}`);
      return;
    }
    if (state.activeTaskDetail && $('taskDrawer').classList.contains('open')) {
      await attachPathsToActiveTask(paths);
      return;
    }
    openCreateModal();
    const added = addDraftAttachments(paths);
    if (added > 0) toast(added === 1 ? 'Файл добавлен к новой задаче' : `Файлов добавлено: ${added}`);
  };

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
    const attachments = (dr.attachments || []).map((path) => ({ path }));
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
          attachments: attachments.length ? attachments : undefined,
        }),
      });
      await loadBootstrap();
      if ($('createMoreToggle').checked) {
        $('createTitle').value = '';
        $('createDesc').value = '';
        dr.attachments = [];
        renderCreateAttachments();
        renderCreatePills();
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
      const openModals = document.querySelectorAll('.modal-overlay.open');
      if (openModals.length) { openModals.forEach((m) => m.classList.remove('open')); return; }
      if (state.descEditing && state.activeTaskDetail) { setDescEditing(false); return; }
      closeTaskDrawer();
      closeMobileSidebar();
      return;
    }
    const tag = (e.target?.tagName || '').toLowerCase();
    if (tag === 'input' || tag === 'textarea' || tag === 'select') return;
    if (document.querySelector('.modal-overlay.open')) return;

    if (['c', 'n'].includes(e.key.toLowerCase()) && !e.metaKey && !e.ctrlKey && !e.altKey) { e.preventDefault(); openCreateModal(); }
    else if (e.key === '/') { e.preventDefault(); $('boardSearchInput').focus(); }
    else if (e.key.toLowerCase() === 'b' && !e.metaKey && !e.ctrlKey) { state.viewMode = 'board'; localStorage.setItem('trk_view', 'board'); renderAll(); }
    else if (e.key.toLowerCase() === 'l' && !e.metaKey && !e.ctrlKey) { state.viewMode = 'list'; localStorage.setItem('trk_view', 'list'); renderAll(); }
  });

  if ('serviceWorker' in navigator) navigator.serviceWorker.register('/sw.js').catch(() => {});

  loadBootstrap().then(connectSse).catch(() => {});
})();
"##;
