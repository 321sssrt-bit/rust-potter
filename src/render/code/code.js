(() => {
  'use strict';

  const D = JSON.parse(document.getElementById('hp-code-data').textContent);
  const FILES = D.files;
  const FILE_MAP = new Map(FILES.map(f => [f.path, f]));
  const CHAPTERS = D.chapters;
  const OPS = D.ops;
  const OP_MAP = new Map(OPS.map(o => [o.name, o]));
  const OP_SET = new Set(OP_MAP.keys());
  const MECHS = D.mechanisms;
  const CATALOG = D.catalog;
  const ROMAN = ['I', 'II', 'III', 'IV', 'V', 'VI', 'VII'];

  const $ = id => document.getElementById(id);
  const esc = s => String(s)
    .replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
  const baseName = p => p.slice(p.lastIndexOf('/') + 1);

  const KEYWORDS = new Set((
    'as async await break const continue crate dyn else enum extern false fn for if impl in let loop ' +
    'match mod move mut pub ref return self Self static struct super trait true type unsafe use where while macro_rules'
  ).split(' '));
  const LIT_WORDS = new Set(['Some', 'None', 'Ok', 'Err', 'true', 'false']);
  const ENUM_WORDS = new Set([
    ...CATALOG.people, ...CATALOG.spells, ...CATALOG.artifacts, ...CATALOG.houses, ...CATALOG.horcruxes,
  ]);

  const isIdentStart = ch => /[A-Za-z_]/.test(ch) || ch.charCodeAt(0) >= 0x80;
  const isIdentPart = ch => /[A-Za-z0-9_]/.test(ch) || ch.charCodeAt(0) >= 0x80;

  function createLexer() {
    let blockDepth = 0;
    let mode = 'code';
    let rawHashes = 0;

    return function hlLine(line) {
      let out = '';
      let i = 0;
      const n = line.length;
      const push = (cls, text) => { out += cls ? `<span class="${cls}">${esc(text)}</span>` : esc(text); };

      while (i < n) {
        if (blockDepth > 0) {
          const next = line.indexOf('/*', i);
          const close = line.indexOf('*/', i);
          let stop = n;
          if (next !== -1) stop = Math.min(stop, next);
          if (close !== -1) stop = Math.min(stop, close);
          if (stop > i) push('t-com', line.slice(i, stop));
          i = stop;
          if (i < n) {
            if (line.startsWith('/*', i)) { blockDepth++; push('t-com', '/*'); i += 2; }
            else if (line.startsWith('*/', i)) { blockDepth--; push('t-com', '*/'); i += 2; }
          }
          continue;
        }
        if (mode === 'str') {
          let j = i;
          let closed = false;
          while (j < n) {
            if (line[j] === '\\') { j += 2; continue; }
            if (line[j] === '"') { j++; closed = true; break; }
            j++;
          }
          push('t-str', line.slice(i, Math.min(j, n)));
          i = Math.min(j, n);
          if (closed) mode = 'code';
          continue;
        }
        if (mode === 'raw') {
          const closer = '"' + '#'.repeat(rawHashes);
          const at = line.indexOf(closer, i);
          if (at === -1) { push('t-str', line.slice(i)); i = n; }
          else { push('t-str', line.slice(i, at + closer.length)); i = at + closer.length; mode = 'code'; }
          continue;
        }

        const ch = line[i];
        if (line.startsWith('//', i)) {
          const doc = line.startsWith('///', i) || line.startsWith('//!', i);
          push(doc ? 't-doc' : 't-com', line.slice(i));
          break;
        }
        if (line.startsWith('/*', i)) {
          blockDepth = 1;
          push('t-com', '/*');
          i += 2;
          continue;
        }
        if (ch === 'r') {
          let j = i + 1;
          while (j < n && line[j] === '#') j++;
          if (j < n && line[j] === '"' && (i === 0 || !isIdentPart(line[i - 1]))) {
            const hashes = j - i - 1;
            const closer = '"' + '#'.repeat(hashes);
            const at = line.indexOf(closer, j + 1);
            if (at === -1) {
              push('t-str', line.slice(i));
              mode = 'raw';
              rawHashes = hashes;
              i = n;
            } else {
              push('t-str', line.slice(i, at + closer.length));
              i = at + closer.length;
            }
            continue;
          }
        }
        if (ch === '"') {
          let j = i + 1;
          let closed = false;
          while (j < n) {
            if (line[j] === '\\') { j += 2; continue; }
            if (line[j] === '"') { j++; closed = true; break; }
            j++;
          }
          push('t-str', line.slice(i, Math.min(j, n)));
          i = Math.min(j, n);
          if (!closed) mode = 'str';
          continue;
        }
        if (ch === "'") {
          const c1 = line[i + 1];
          if (c1 === '\\') {
            const endQ = line.indexOf("'", i + 2);
            if (endQ !== -1 && endQ - i < 14) {
              push('t-str', line.slice(i, endQ + 1));
              i = endQ + 1;
              continue;
            }
          } else if (c1 && line[i + 2] === "'") {
            push('t-str', line.slice(i, i + 3));
            i += 3;
            continue;
          } else if (c1 && isIdentStart(c1)) {
            let j = i + 1;
            while (j < n && isIdentPart(line[j])) j++;
            push('t-life', line.slice(i, j));
            i = j;
            continue;
          }
        }
        if (isIdentStart(ch)) {
          let j = i + 1;
          while (j < n && isIdentPart(line[j])) j++;
          const word = line.slice(i, j);
          if (line[j] === '!') {
            push('t-mac', word + '!');
            i = j + 1;
          } else {
            let cls = '';
            if (KEYWORDS.has(word)) cls = 't-kw';
            else if (LIT_WORDS.has(word)) cls = 't-lit';
            else if (OP_SET.has(word) && line[j] === '(') cls = 't-ev';
            else if (word === '终局对决' && OP_SET.has(word)) cls = 't-ev';
            else if (ENUM_WORDS.has(word)) cls = 't-enum';
            else if (/^[A-Z]/.test(word)) cls = 't-ty';
            push(cls, word);
            i = j;
          }
          continue;
        }
        if (/[0-9]/.test(ch)) {
          let j = i + 1;
          while (j < n && /[0-9a-fA-F_.]/.test(line[j])) j++;
          push('t-num', line.slice(i, j));
          i = j;
          continue;
        }
        push('', ch);
        i++;
      }
      return out;
    };
  }

  function hlInline(code) {
    return createLexer()(code);
  }

  function getLines(file) {
    if (!file._lines) file._lines = file.text.split('\n');
    return file._lines;
  }

  function getHilited(file) {
    if (!file._hl) {
      const lex = createLexer();
      file._hl = getLines(file).map(l => lex(l));
    }
    return file._hl;
  }

  // 预索引：行 -> 该行上的所有事件；键 "file:line"。
  const EV_BY_LINE = new Map();
  const BOOK_FIRST = new Map();
  const ALL_CALLS = new Map([...OP_MAP.keys()].map(k => [k, []]));
  CHAPTERS.forEach((ch, chIdx) => {
    if (!BOOK_FIRST.has(ch.book)) BOOK_FIRST.set(ch.book, ch.number);
    ch.events.forEach((ev, evIdx) => {
      const key = `${ch.file}:${ev.line}`;
      if (!EV_BY_LINE.has(key)) EV_BY_LINE.set(key, []);
      EV_BY_LINE.get(key).push({ chIdx, evIdx, ev });
      if (ALL_CALLS.has(ev.op)) {
        ALL_CALLS.get(ev.op).push({ ch: ch.number, b: ch.book, bc: ch.bc, file: ch.file, line: ev.line, code: ev.code });
      }
    });
  });

  function findEventAt(chNum, line, code) {
    const ch = CHAPTERS[chNum - 1];
    if (!ch) return null;
    let fallback = null;
    for (let i = 0; i < ch.events.length; i++) {
      const e = ch.events[i];
      if (e.line === line) {
        if (e.code === code) return { chIdx: chNum - 1, evIdx: i };
        if (!fallback) fallback = { chIdx: chNum - 1, evIdx: i };
      }
    }
    return fallback;
  }

  // 全局状态
  let currentTab = 'state';
  let chIdx = 0;
  let currentFile = D.snips.State.file;
  let currentLine = D.snips.State.line;
  let fileDirty = true;
  let foldEnabled = true;
  const unfolded = new Set();
  let ruleKind = 'op';
  let ruleKey = OPS[0].name;
  let ruleDirty = true;
  let openDetailField = null;

  function setHash(hash) {
    if (location.hash === hash) return;
    try { history.replaceState(null, '', hash); }
    catch (_) { location.hash = hash; }
  }

  function currentHash() {
    if (currentTab === 'state') return `#state/${CHAPTERS[chIdx].number}`;
    if (currentTab === 'file') return `#file/${currentFile}:${currentLine || 1}`;
    return `#rule/${ruleKey}`;
  }

  // ── 视图切换 ──
  function switchTab(tab, syncHash = true) {
    currentTab = tab;
    for (const t of ['state', 'file', 'rule']) {
      $(`view-${t}`).hidden = t !== tab;
    }
    document.querySelectorAll('.tab').forEach(b => b.classList.toggle('active', b.dataset.tab === tab));
    if (tab === 'file' && fileDirty) renderFile();
    if (tab === 'rule' && ruleDirty) renderRule();
    if (syncHash) setHash(currentHash());
  }

  // ── 局面 State ──
  function fieldSpec(field, cur) {
    switch (field) {
      case 'people': {
        const active = CATALOG.people.filter(n => cur.people[n] !== '未现').length;
        return { val: cur.people, clickable: true, summary: `${active}/${CATALOG.people.length} 出场 · 哈利 ${cur.people['哈利']} · 伏地魔 ${cur.people['伏地魔']}` };
      }
      case 'faces': {
        const ent = Object.entries(cur.faces);
        return { val: cur.faces, clickable: true, summary: ent.length ? ent.map(([k, v]) => `${k}→${v}`).join('  ') : '{}' };
      }
      case 'spells': {
        const total = Object.values(cur.spells).reduce((a, b) => a + b.length, 0);
        return { val: cur.spells, clickable: true, summary: `${total} 项咒语已掌握（点击展开各人咒语表）` };
      }
      case 'owners':
        return { val: cur.owners, clickable: true, summary: `${Object.keys(cur.owners).length}/${CATALOG.artifacts.length} 件已入册` };
      case 'threads':
        return { val: cur.pending, clickable: true, summary: `pending: ${cur.pending.length} 条未结伏笔` };
      case 'year':
        return { val: cur.year, clickable: false, summary: `${cur.year}` };
      case 'house_cup': {
        const s = cur.house_cup.scores;
        const text = `格 ${s['格兰芬多']} · 斯 ${s['斯莱特林']} · 拉 ${s['拉文克劳']} · 赫 ${s['赫奇帕奇']} · 杯 ${cur.house_cup.champions.length}`;
        return { val: cur.house_cup, clickable: false, summary: text };
      }
      case 'quidditch': {
        const q = cur.quidditch;
        const text = q.active
          ? `${q.active[0]} ${q.active[2]}:${q.active[3]} ${q.active[1]}（进行中）`
          : q.last
            ? `${q.last.home} ${q.last.hs}:${q.last.as} ${q.last.away} · 完赛 ${q.played}`
            : `完赛 ${q.played}`;
        return { val: cur.quidditch, clickable: false, summary: text };
      }
      case 'time_loop':
        return { val: cur.time_loop, clickable: false, summary: JSON.stringify(cur.time_loop) };
      case 'elder_master':
        return { val: cur.elder_master, clickable: false, summary: cur.elder_master ? `Some("${cur.elder_master}")` : 'None' };
      case 'destroyed_horcruxes':
        return { val: cur.horcruxes, clickable: false, summary: `[${cur.horcruxes.join(', ')}]  (${cur.horcruxes.length}/7)` };
      case 'harry_survived_avada':
        return { val: cur.harry_survived_avada, clickable: false, summary: String(cur.harry_survived_avada) };
      case 'final_duel_won':
        return { val: cur.final_duel_won, clickable: false, summary: String(cur.final_duel_won) };
      default:
        return null;
    }
  }

  const STATE_STRUCT_HL = (() => {
    const lex = createLexer();
    return D.snips.State.code.split('\n').map(l => lex(l));
  })();

  function renderState() {
    const cur = CHAPTERS[chIdx];
    const prev = chIdx > 0 ? CHAPTERS[chIdx - 1] : D.initial;
    $('ch-slider').value = String(cur.number);
    $('ch-prev').disabled = chIdx === 0;
    $('ch-next').disabled = chIdx === CHAPTERS.length - 1;
    $('ch-coord').textContent = `${cur.book}.${cur.bc} · 第 ${cur.number} 回`;
    $('ch-title').textContent = cur.title;
    $('ch-title').title = cur.title;
    $('ch-book-title').textContent = cur.book_title;
    $('ch-book-title').title = cur.book_title;
    document.querySelectorAll('#book-jumps button').forEach(b => {
      b.classList.toggle('active', Number(b.dataset.book) === cur.book);
    });

    $('state-snip-loc').textContent = `${D.snips.State.file}:${D.snips.State.line}`;
    const base = D.snips.State.line;
    const rows = D.snips.State.code.split('\n').map((raw, i) => {
      const ln = base + i;
      const m = /^\s*([a-z_]+)\s*:/.exec(raw);
      const spec = m ? fieldSpec(m[1], cur) : null;
      if (!spec) {
        return `<div class="sline"><span class="ln">${ln}</span><code>${STATE_STRUCT_HL[i]}</code><div></div></div>`;
      }
      const prevSpec = fieldSpec(m[1], prev);
      const changed = prevSpec && JSON.stringify(spec.val) !== JSON.stringify(prevSpec.val);
      const valContent = `${changed ? '<span class="chg-badge">Δ</span>' : ''}<span class="val-text">${esc(spec.summary)}</span>`;
      const valHtml = spec.clickable
        ? `<button type="button" class="sfield-val clickable" data-detail-field="${m[1]}" title="点击查看明细">${valContent}</button>`
        : `<div class="sfield-val" title="${esc(spec.summary)}">${valContent}</div>`;
      return `<div class="sline${changed ? ' changed' : ''}" data-field="${m[1]}"><span class="ln">${ln}</span><code>${STATE_STRUCT_HL[i]}</code>${valHtml}</div>`;
    });
    $('state-struct').innerHTML = `<div class="code-list">${rows.join('')}</div>`;

    if (openDetailField) renderDetail(cur, prev);
    else $('state-detail').hidden = true;

    $('ch-events-loc').textContent = `${cur.file}:${cur.line}`;
    $('ev-count').textContent = `${cur.events.length} 条指令 · 全书 2,550 条`;
    const groups = [];
    cur.events.forEach((ev, ei) => {
      let g = groups[groups.length - 1];
      if (!g || g.scene !== ev.scene) {
        g = { scene: ev.scene, items: [] };
        groups.push(g);
      }
      g.items.push({ ev, ei });
    });
    const html = groups.map(g => {
      const rows = g.items.map(({ ev, ei }) => {
        const actLine = OP_MAP.get(ev.op) ? OP_MAP.get(ev.op).act_line : D.snips.act.line;
        return `<div class="ev-row" data-line="${ev.line}">
          <span class="ev-step">${ev.scene}.${ev.step}</span>
          <a class="ev-loc" href="#file/${cur.file}:${ev.line}" title="在 ${cur.file} 打开">L${ev.line}</a>
          <button type="button" class="op-chip" data-goto-file="src/journey.rs" data-goto-line="${actLine}" title="跳到 State::act 中 ${esc(ev.op)} 分支（journey.rs:${actLine}）">${esc(ev.op)}</button>
          <code class="ev-code">${hlInline(ev.code)}</code>
          <button type="button" class="try-btn" data-ch="${chIdx}" data-ei="${ei}">▶ 试演</button>
        </div>`;
      }).join('');
      return `<div class="scene-block"><div class="scene-h mono">幕 ${g.scene} · ${esc(cur.scenes[g.scene - 1] || g.place || '')}</div>${rows}</div>`;
    }).join('');
    $('ch-events').innerHTML = html || '<div class="scene-h">无指令</div>';
  }

  function setChapter(oneBased, syncHash = true) {
    const clamped = Math.max(1, Math.min(CHAPTERS.length, Number(oneBased) || 1));
    chIdx = clamped - 1;
    renderState();
    if (syncHash && currentTab === 'state') setHash(currentHash());
  }

  function renderDetail(cur, prev) {
    const box = $('state-detail');
    box.hidden = false;
    const titles = {
      people: `people · ${CATALOG.people.length} 人状态矩阵`,
      faces: `faces · 当前易容映射`,
      spells: `spells · 各人已学咒语`,
      owners: `owners · ${CATALOG.artifacts.length} 件器物归属`,
      threads: `threads / pending · 未结伏笔`,
    };
    let inner = '';
    if (openDetailField === 'people') {
      inner = `<div class="people-grid">` + CATALOG.people.map(name => {
        const st = cur.people[name];
        const chg = prev.people[name] !== st || (prev.faces[name] || null) !== (cur.faces[name] || null);
        const sp = (cur.spells[name] || []).length;
        const face = cur.faces[name] ? ` · 易容为 ${esc(cur.faces[name])}` : '';
        return `<div class="person-card${chg ? ' changed' : ''}">
          <div class="p-top"><span>${esc(name)}</span><span class="mono" style="color:var(--accent)">${esc(st)}</span></div>
          <div class="p-sub">咒语 ${sp}${face}</div>
        </div>`;
      }).join('') + `</div>`;
    } else if (openDetailField === 'faces') {
      const rows = Object.entries(cur.faces);
      inner = rows.length
        ? `<table class="tbl"><thead><tr><th>人物</th><th>当前面貌</th><th>上章面貌</th></tr></thead><tbody>` +
          rows.map(([who, face]) => `<tr class="${prev.faces[who] !== face ? 'changed' : ''}"><td>${esc(who)}</td><td>${esc(face)}</td><td>${esc(prev.faces[who] || '本相')}</td></tr>`).join('') + `</tbody></table>`
        : `<div class="muted">当前无人处于易容状态</div>`;
    } else if (openDetailField === 'spells') {
      inner = `<table class="tbl"><thead><tr><th>人物</th><th>已学咒语</th><th>数量</th></tr></thead><tbody>` +
        CATALOG.people.filter(n => (cur.spells[n] || []).length || (prev.spells[n] || []).length).map(name => {
          const prevList = prev.spells[name] || [];
          const chips = (cur.spells[name] || []).map(sp => `<span class="chip${prevList.includes(sp) ? '' : ' new'}">${esc(sp)}</span>`).join('');
          return `<tr><td>${esc(name)}</td><td>${chips}</td><td class="mono">${(cur.spells[name] || []).length}</td></tr>`;
        }).join('') + `</tbody></table>`;
    } else if (openDetailField === 'owners') {
      inner = `<table class="tbl"><thead><tr><th>器物</th><th>当前持有人</th><th>上章持有人</th></tr></thead><tbody>` +
        CATALOG.artifacts.map(item => {
          const now = cur.owners[item] || '未入册';
          const before = prev.owners[item] || '未入册';
          return `<tr class="${now !== before ? 'changed' : ''}"><td>${esc(item)}</td><td>${esc(now)}</td><td class="muted">${esc(before)}</td></tr>`;
        }).join('') + `</tbody></table>`;
    } else if (openDetailField === 'threads') {
      const prevPending = prev.pending || [];
      const opened = cur.pending.filter(n => !prevPending.includes(n));
      const closed = prevPending.filter(n => !cur.pending.includes(n));
      inner = `<div class="t-meta"><span>未结 ${cur.pending.length} 条</span><span>本章新埋 ${opened.length} 条</span><span>本章了结 ${closed.length} 条</span></div>` +
        `<div>${cur.pending.map(n => `<span class="chip${opened.includes(n) ? ' new' : ''}">${esc(n)}</span>`).join('')}</div>` +
        (closed.length ? `<div style="margin-top:12px"><div class="muted" style="margin-bottom:6px">本章了结</div>${closed.map(n => `<span class="chip">${esc(n)}</span>`).join('')}</div>` : '');
    }
    box.innerHTML = `<div class="detail-h"><span>${esc(titles[openDetailField] || openDetailField)}</span><button type="button" class="icon-btn" id="close-detail" title="收起">×</button></div><div class="detail-body">${inner}</div>`;
    const closeBtn = $('close-detail');
    if (closeBtn) closeBtn.onclick = () => { openDetailField = null; box.hidden = true; };
  }

  // ── 源码 src/ 工作台 ──
  function renderTree() {
    const q = $('file-filter').value.trim().toLowerCase();
    const groups = [
      { title: `核心引擎 (${FILES.filter(f => f.group === 'engine').length})`, group: 'engine' },
      { title: `七部书稿 (${FILES.filter(f => f.group === 'book').length})`, group: 'book' },
    ];
    $('file-tree').innerHTML = groups.map(g => {
      const items = FILES.filter(f => f.group === g.group && (!q || f.path.toLowerCase().includes(q) || f.range.toLowerCase().includes(q)));
      const rows = items.map(f =>
        `<button type="button" class="file-item${f.path === currentFile ? ' active' : ''}" data-path="${f.path}" title="${f.path}">
          <span class="f-path">${esc(f.path.replace(/^src\//, ''))}</span>
          <span class="f-range">${esc(f.range || `${getLines(f).length}L`)}</span>
        </button>`
      ).join('');
      return `<div class="tree-group"><div class="tree-group-h mono">${g.title}</div>${rows || '<div class="tree-group-h">无匹配文件</div>'}</div>`;
    }).join('');
  }

  function markQuery(line, q) {
    const lower = line.toLowerCase();
    const ql = q.toLowerCase();
    let out = '';
    let pos = 0;
    while (pos < line.length) {
      const at = lower.indexOf(ql, pos);
      if (at === -1) { out += esc(line.slice(pos)); break; }
      out += esc(line.slice(pos, at)) + `<mark>${esc(line.slice(at, at + q.length))}</mark>`;
      pos = at + q.length;
      if (out.length > 20000) break;
    }
    return out;
  }

  function runSourceSearch() {
    const q = $('src-search').value;
    const res = $('search-results');
    if (!q.trim()) {
      res.hidden = true;
      $('file-tree').hidden = false;
      return;
    }
    $('file-tree').hidden = true;
    res.hidden = false;
    const ql = q.toLowerCase();
    let matches = [];
    let total = 0;
    outer: for (const f of FILES) {
      const lines = getLines(f);
      for (let i = 0; i < lines.length; i++) {
        if (lines[i].toLowerCase().includes(ql)) {
          total++;
          if (matches.length < 400) matches.push({ f, line: i + 1, text: lines[i].trim() });
          if (total >= 5000) break outer;
        }
      }
    }
    const head = `<div class="tree-group-h mono">匹配 ${total} 行${total > matches.length ? `（显示前 ${matches.length} 行）` : ''}</div>`;
    res.innerHTML = head + (matches.map(m =>
      `<button type="button" class="sr-item" data-path="${m.f.path}" data-line="${m.line}">
        <div class="sr-loc">${esc(m.f.path)}:${m.line}</div>
        <div class="sr-line">${markQuery(m.text, q)}</div>
      </button>`
    ).join('') || '<div class="tree-group-h">无匹配</div>');
    res._first = matches[0] || null;
  }

  function renderFile() {
    const f = FILE_MAP.get(currentFile) || FILES[0];
    currentFile = f.path;
    const lines = getLines(f);
    const hl = getHilited(f);
    const isBook = f.group === 'book';
    $('fold-wrap').hidden = !isBook;
    $('fold-toggle').checked = foldEnabled;

    const foldAt = new Map();
    if (isBook) for (const fd of f.folds) foldAt.set(fd[0], fd);

    // 若目标行落在折叠区中，自动展开该区间以便定位。
    if (currentLine) {
      for (const fd of f.folds) {
        if (currentLine > fd[0] && currentLine < fd[1]) {
          unfolded.add(`${fd[0]}-${fd[1]}`);
        }
      }
    }

    const out = [];
    let ln = 1;
    while (ln <= lines.length) {
      const fd = foldAt.get(ln);
      if (fd && foldEnabled && !unfolded.has(`${fd[0]}-${fd[1]}`)) {
        const key = `${fd[0]}-${fd[1]}`;
        out.push(`<div class="cline fold-row" data-line="${fd[0]}" data-fold="${key}" title="点击展开第 ${fd[0]}–${fd[1]} 行正文">
          <span class="ln">${fd[0]}</span><span class="run-slot"></span><code class="fold-comment">/* ${fd[2]} 段正文 · ${fd[3]} 字 */<span class="fold-tag">L${fd[0]}–L${fd[1]} · 展开</span></code>
        </div>`);
        ln = fd[1] + 1;
        continue;
      }
      const evs = EV_BY_LINE.get(`${f.path}:${ln}`) || [];
      const runBtns = evs.map(x =>
        `<button type="button" class="run-btn" data-ch="${x.chIdx}" data-ei="${x.evIdx}" title="试演删除：${esc(x.ev.code)}">▶</button>`
      ).join('');
      const hit = currentLine === ln ? ' line-target' : '';
      out.push(`<div class="cline${hit}" data-line="${ln}"><span class="ln">${ln}</span><span class="run-slot">${runBtns}</span><code>${hl[ln - 1]}</code></div>`);
      ln++;
    }

    $('file-code-inner').innerHTML = out.join('');
    const parts = f.path.split('/');
    $('crumb').innerHTML = parts.map((p, i) =>
      i === parts.length - 1 ? `<strong>${esc(p)}</strong>` : `<span class="dir">${esc(p)} / </span>`
    ).join('') + `<span class="loc-badge">${currentLine ? `:${currentLine}` : ''} · ${lines.length} 行</span>`;

    document.querySelectorAll('.file-item').forEach(el => {
      el.classList.toggle('active', el.dataset.path === f.path);
    });
    fileDirty = false;

    if (currentLine) {
      requestAnimationFrame(() => {
        const scroller = $('file-code');
        const row = $('file-code-inner').querySelector(`[data-line="${currentLine}"]`);
        if (row) scroller.scrollTop = Math.max(0, row.offsetTop - scroller.clientHeight * 0.35);
      });
    } else {
      $('file-code').scrollTop = 0;
    }
  }

  function openFileLoc(path, line = null, syncHash = true) {
    if (!FILE_MAP.has(path)) return;
    currentFile = path;
    currentLine = line;
    fileDirty = true;
    switchTab('file', syncHash);
  }

  // ── 规则 Event ──
  function renderRuleNav() {
    const opItems = OPS.map(o =>
      `<button type="button" class="rule-item${ruleKind === 'op' && ruleKey === o.name ? ' active' : ''}" data-kind="op" data-key="${esc(o.name)}">
        <span>${esc(o.name)}</span><span class="r-count">${o.count}</span>
      </button>`
    ).join('');
    const mechItems = MECHS.map(m =>
      `<button type="button" class="rule-item${ruleKind === 'mech' && ruleKey === m.id ? ' active' : ''}" data-kind="mech" data-key="${esc(m.id)}">
        <span>${esc(m.title)}</span>
      </button>`
    ).join('');
    $('rule-nav').innerHTML =
      `<div class="tree-group-h mono">Event · ${OPS.length} 变体</div>${opItems}` +
      `<div class="tree-group-h mono">核心机制 · ${MECHS.length}</div>${mechItems}`;
  }

  function snipBox(snip) {
    const lex = createLexer();
    const codeLines = snip.code.split('\n');
    const rows = codeLines.map((l, i) =>
      `<div class="cline"><span class="ln">${snip.line + i}</span><code>${lex(l)}</code></div>`
    ).join('');
    const endLine = snip.line + codeLines.length - 1;
    return `<div class="snip-box">
      <div class="snip-h mono"><a href="#file/${snip.file}:${snip.line}">${esc(snip.file)}:${snip.line}${endLine !== snip.line ? `–${endLine}` : ''}</a></div>
      <div class="code-scroll"><div class="code-list">${rows}</div></div>
    </div>`;
  }

  function callRow(c, codeText) {
    const found = findEventAt(c.ch, c.line, codeText || c.code);
    const trialBtn = found
      ? `<button type="button" class="try-btn" data-ch="${found.chIdx}" data-ei="${found.evIdx}">▶</button>`
      : '';
    return `<div class="call-row">
      <span class="call-ch">${c.b}.${c.bc} · #${c.ch}</span>
      <a class="call-file" href="#file/${c.file}:${c.line}" title="${c.file}:${c.line}">${esc(baseName(c.file))}:${c.line}</a>
      <code class="call-code">${hlInline(codeText || c.code)}</code>
      ${trialBtn}
    </div>`;
  }

  function renderRuleDetail() {
    if (ruleKind === 'op') {
      const op = OP_MAP.get(ruleKey) || OPS[0];
      ruleKey = op.name;
      const enumLine = getLines(FILE_MAP.get('src/rules.rs'))[op.variant_line - 1].trim();
      const enumSnip = { file: 'src/rules.rs', line: op.variant_line, code: enumLine };
      const allCalls = ALL_CALLS.get(op.name) || [];
      const calls = allCalls.map(c => callRow(c)).join('');
      $('rule-detail').innerHTML = `
        <div class="rd-head">
          <div class="rd-title">Event::${esc(op.name)}<span class="muted">命中 ${allCalls.length} 次 · act L${op.act_line}</span></div>
          <div class="file-tools">
            <button type="button" class="ghost-btn" data-goto-file="src/rules.rs" data-goto-line="${op.variant_line}">enum Event 定义</button>
            <button type="button" class="accent-btn" data-goto-file="${op.arm.file}" data-goto-line="${op.arm.line}">在源码 src/ 中打开原文件定位</button>
          </div>
        </div>
        ${snipBox(enumSnip)}
        ${snipBox(op.arm)}
        <div class="calls-sec-h mono">全书调用行 · ${allCalls.length}</div>
        <div>${calls || '<div class="detail-body muted">全书未调用</div>'}</div>`;
      return;
    }
    const m = MECHS.find(x => x.id === ruleKey) || MECHS[0];
    ruleKey = m.id;
    const first = m.snips[0];
    let calls = [];
    for (const opName of m.ops) {
      calls.push(...(ALL_CALLS.get(opName) || []));
    }
    calls.sort((a, b) => a.ch - b.ch || a.line - b.line);
    $('rule-detail').innerHTML = `
      <div class="rd-head">
        <div class="rd-title">${esc(m.title)}<span class="muted">${esc(first.file)}:${first.line}</span></div>
        <button type="button" class="accent-btn" data-goto-file="${first.file}" data-goto-line="${first.line}">在源码 src/ 中打开原文件定位</button>
      </div>
      ${m.snips.map(snipBox).join('')}
      ${calls.length ? `<div class="calls-sec-h mono">相关调用行 · ${calls.length}</div><div>${calls.map(c => callRow(c)).join('')}</div>` : ''}`;
  }

  function renderRule() {
    renderRuleNav();
    renderRuleDetail();
    ruleDirty = false;
    const detail = $('rule-detail');
    detail.scrollTop = 0;
  }

  function selectRule(kind, key, syncHash = true) {
    ruleKind = kind;
    ruleKey = key;
    ruleDirty = true;
    switchTab('rule', syncHash);
  }

  // ── 试演弹窗 ──
  const dialog = $('trial-dialog');

  function openTrial(chIdxArg, evIdxArg) {
    const ch = CHAPTERS[chIdxArg];
    const ev = ch && ch.events[evIdxArg];
    if (!ev) return;
    const t = ev.trial;
    const labels = {
      conflict: 'Conflict · 后续冲突',
      rejected: 'Rejected · 本条指令被拒绝',
      unfinished: 'Unfinished · 合卷终审未通过',
      consistent: 'Consistent · 后续与合卷一致',
    };
    $('trial-title').textContent = `试演 · 删除 ${ch.file}:${ev.line} 第${ev.scene}.${ev.step}条`;
    let stopLabel = t.stop;
    if (t.result === 'conflict' && /^\d+\.\d+\.\d+\.\d+$/.test(t.stop)) {
      const p = t.stop.split('.');
      stopLabel = `第${p[0]}部第${p[1]}章 第${p[2]}幕第${p[3]}条（${t.stop}）`;
    } else if (t.stop === 'finish()') {
      stopLabel = '合卷终审 State::finish()';
    }
    const whereActionLabel = t.result === 'unfinished'
      ? `打开 State::finish（${baseName(t.where_file)}:${t.where_line}）`
      : t.result === 'conflict'
        ? `跳到冲突源码 ${baseName(t.where_file)}:${t.where_line}`
        : `打开对应源码 ${baseName(t.where_file)}:${t.where_line}`;
    $('trial-body').innerHTML = `
      <div class="muted mono">第${ch.book}部第${ch.bc}章 · 总第${ch.number}回 · 第${ev.scene}幕 · ${esc(ch.scenes[ev.scene - 1] || '')}</div>
      <div class="t-code-box">${hlInline(ev.code)}</div>
      <div class="t-verdict ${esc(t.result)}">
        <div class="t-badge">${labels[t.result] || esc(t.result)}</div>
        <div class="t-meta">
          <span>删除后顺利通过后续指令：<strong>${t.followed}</strong> 条</span>
          <span>停止位置：${esc(stopLabel)}</span>
        </div>
        ${t.code ? `<div class="t-code-box">${hlInline(t.code)}</div>` : ''}
        <div>${esc(t.why)}</div>
      </div>
      <div class="t-actions">
        <button type="button" class="accent-btn" id="trial-goto-where" data-file="${esc(t.where_file)}" data-line="${t.where_line}">${esc(whereActionLabel)}</button>
        <button type="button" class="ghost-btn" id="trial-goto-self" data-file="${esc(ch.file)}" data-line="${ev.line}">打开本条指令源码</button>
      </div>`;
    $('trial-goto-where').onclick = () => {
      const file = $('trial-goto-where').dataset.file;
      const line = Number($('trial-goto-where').dataset.line);
      dialog.close();
      openFileLoc(file, line);
    };
    $('trial-goto-self').onclick = () => {
      const file = $('trial-goto-self').dataset.file;
      const line = Number($('trial-goto-self').dataset.line);
      dialog.close();
      openFileLoc(file, line);
    };
    if (dialog.open) dialog.close();
    dialog.showModal();
  }

  // ── Hash 路由 ──
  function routeFromHash() {
    const raw = location.hash.replace(/^#/, '');
    if (raw.startsWith('state/')) {
      const n = parseInt(raw.slice(6), 10);
      if (Number.isFinite(n)) {
        setChapter(n, false);
        switchTab('state', false);
        return;
      }
    } else if (raw.startsWith('file/')) {
      const rest = raw.slice(5);
      const slash = rest.lastIndexOf('/');
      const colon = rest.lastIndexOf(':');
      let path = rest;
      let line = null;
      if (colon > slash) {
        const maybeNum = Number(rest.slice(colon + 1));
        if (Number.isFinite(maybeNum) && maybeNum > 0) {
          path = rest.slice(0, colon);
          line = Math.round(maybeNum);
        }
      }
      try { path = decodeURIComponent(path); } catch (_) {}
      if (FILE_MAP.has(path)) {
        openFileLoc(path, line, false);
        return;
      }
    } else if (raw.startsWith('rule/')) {
      let key = raw.slice(5);
      try { key = decodeURIComponent(key); } catch (_) {}
      if (OP_MAP.has(key)) {
        selectRule('op', key, false);
        return;
      }
      const m = MECHS.find(x => x.id === key || x.title === key);
      if (m) {
        selectRule('mech', m.id, false);
        return;
      }
    }
    switchTab('state', false);
  }

  // ── 事件绑定 ──
  document.querySelectorAll('.tab').forEach(btn => {
    btn.addEventListener('click', () => switchTab(btn.dataset.tab, true));
  });
  $('brand').addEventListener('click', ev => {
    ev.preventDefault();
    switchTab('state', true);
  });
  $('theme-toggle').addEventListener('click', () => {
    const next = document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark';
    document.documentElement.dataset.theme = next;
    $('theme-toggle').textContent = next === 'dark' ? '浅色' : '深色';
    try { localStorage.setItem('hp-code-theme', next); } catch (_) {}
  });
  try {
    const saved = localStorage.getItem('hp-code-theme');
    if (saved === 'light') {
      document.documentElement.dataset.theme = 'light';
      $('theme-toggle').textContent = '深色';
    }
  } catch (_) {}

  $('ch-slider').addEventListener('input', e => setChapter(Number(e.target.value), true));
  $('ch-prev').addEventListener('click', () => setChapter(chIdx, true));
  $('ch-next').addEventListener('click', () => setChapter(chIdx + 2, true));
  $('book-jumps').addEventListener('click', e => {
    const b = e.target.closest('button[data-book]');
    if (b) setChapter(BOOK_FIRST.get(Number(b.dataset.book)) || 1, true);
  });
  $('open-ch-src').addEventListener('click', () => {
    const ch = CHAPTERS[chIdx];
    openFileLoc(ch.file, ch.line);
  });
  $('state-struct').addEventListener('click', e => {
    const btn = e.target.closest('[data-detail-field]');
    if (!btn) return;
    const field = btn.dataset.detailField;
    openDetailField = openDetailField === field ? null : field;
    renderState();
  });

  $('file-filter').addEventListener('input', renderTree);
  $('src-search').addEventListener('input', runSourceSearch);
  $('src-search').addEventListener('keydown', e => {
    if (e.key === 'Enter' && $('search-results')._first) {
      const first = $('search-results')._first;
      openFileLoc(first.f.path, first.line);
    }
  });
  $('fold-toggle').addEventListener('change', e => {
    foldEnabled = e.target.checked;
    unfolded.clear();
    fileDirty = true;
    renderFile();
  });
  $('line-jump').addEventListener('keydown', e => {
    if (e.key === 'Enter') {
      const ln = Number(e.target.value);
      if (ln > 0) {
        currentLine = Math.min(getLines(FILE_MAP.get(currentFile)).length, Math.round(ln));
        fileDirty = true;
        renderFile();
        setHash(currentHash());
        e.target.value = '';
        e.target.blur();
      }
    }
  });

  $('rule-nav').addEventListener('click', e => {
    const item = e.target.closest('.rule-item');
    if (!item) return;
    selectRule(item.dataset.kind, item.dataset.key, true);
  });

  document.body.addEventListener('click', e => {
    const anchor = e.target.closest('a[href^="#file/"]');
    if (anchor) {
      e.preventDefault();
      routeToHash(anchor.getAttribute('href'));
      return;
    }
    const tryBtn = e.target.closest('.try-btn, .run-btn');
    if (tryBtn) {
      openTrial(Number(tryBtn.dataset.ch), Number(tryBtn.dataset.ei));
      return;
    }
    const gotoBtn = e.target.closest('[data-goto-file]');
    if (gotoBtn) {
      openFileLoc(gotoBtn.dataset.gotoFile, Number(gotoBtn.dataset.gotoLine) || 1);
      return;
    }
    const sr = e.target.closest('.sr-item');
    if (sr) {
      openFileLoc(sr.dataset.path, Number(sr.dataset.line));
      return;
    }
    const fileItem = e.target.closest('.file-item');
    if (fileItem) {
      openFileLoc(fileItem.dataset.path, 1);
      return;
    }
    const foldRow = e.target.closest('.fold-row');
    if (foldRow) {
      const key = foldRow.dataset.fold;
      if (unfolded.has(key)) unfolded.delete(key);
      else unfolded.add(key);
      fileDirty = true;
      renderFile();
    }
  });

  function routeToHash(href) {
    const h = href.startsWith('#') ? href : `#${href}`;
    try { history.pushState(null, '', h); } catch (_) { location.hash = h; }
    routeFromHash();
  }

  $('trial-close').addEventListener('click', () => dialog.close());
  dialog.addEventListener('click', e => {
    if (e.target !== dialog) return;
    const r = dialog.getBoundingClientRect();
    if (e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom) dialog.close();
  });

  window.addEventListener('hashchange', routeFromHash);
  window.addEventListener('keydown', e => {
    const tag = e.target && e.target.tagName;
    const typing = tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || (e.target && e.target.isContentEditable);
    if (e.key === '/' && !typing && !e.ctrlKey && !e.metaKey && !e.altKey && !dialog.open) {
      e.preventDefault();
      $('global-search').focus();
      $('global-search').select();
      return;
    }
    if (e.key !== 'ArrowLeft' && e.key !== 'ArrowRight') return;
    if (currentTab !== 'state' || dialog.open || typing) return;
    if (e.target && e.target.closest && e.target.closest('#state-bar')) return;
    e.preventDefault();
    setChapter(chIdx + 1 + (e.key === 'ArrowRight' ? 1 : -1), true);
  });

  // ── 顶部全局搜索 ──
  let gsItems = [];
  let gsSel = 0;
  function markText(text, q) {
    const ql = q.toLowerCase();
    const idx = text.toLowerCase().indexOf(ql);
    if (idx < 0 || !ql) return esc(text);
    return esc(text.slice(0, idx)) + '<mark>' + esc(text.slice(idx, idx + q.length)) + '</mark>' + esc(text.slice(idx + q.length));
  }
  function closeGs() {
    $('gs-results').hidden = true;
  }
  function renderGsSelection() {
    document.querySelectorAll('#gs-results .gs-item').forEach((el, i) => {
      el.classList.toggle('active', i === gsSel);
      if (i === gsSel) el.scrollIntoView({ block: 'nearest' });
    });
  }
  function runGlobalSearch() {
    const q = $('global-search').value.trim();
    const box = $('gs-results');
    $('gs-count').textContent = '';
    gsItems = [];
    gsSel = 0;
    if (!q) { box.hidden = true; return; }
    const ql = q.toLowerCase();

    const chMatches = [];
    CHAPTERS.forEach(ch => {
      if (ch.title.toLowerCase().includes(ql) || ch.book_title.toLowerCase().includes(ql) || `${ch.book}.${ch.bc}` === ql || String(ch.number) === ql) {
        chMatches.push({
          kind: '章节',
          loc: `局面 · ${ch.book}.${ch.bc} · 第 ${ch.number} 回`,
          text: `${ch.book_title} — ${ch.title}`,
          go() { closeGs(); routeToHash('#state/' + ch.number); },
        });
      }
    });

    let lineTotal = 0;
    const lineItems = [];
    outer: for (const f of FILES) {
      const lines = getLines(f);
      for (let i = 0; i < lines.length; i++) {
        const raw = lines[i];
        if (raw.toLowerCase().includes(ql)) {
          lineTotal++;
          if (lineItems.length < 60) {
            const trimmed = raw.trim();
            const ln = i + 1;
            lineItems.push({
              kind: '代码',
              loc: `${f.path}:${ln}`,
              text: trimmed.length > 160 ? trimmed.slice(0, 160) + '…' : trimmed,
              go() { closeGs(); openFileLoc(f.path, ln); },
            });
          }
          if (lineTotal >= 20000) break outer;
        }
      }
    }
    gsItems = chMatches.slice(0, 40).concat(lineItems);
    $('gs-count').textContent = `${chMatches.length + lineTotal} 条`;
    const head = `<div class="gs-head">${esc(lineTotal > lineItems.length ? `代码命中 ${lineTotal} 行，展示前 ${lineItems.length} 条` : `代码命中 ${lineTotal} 行`)}</div>`;
    const bodyHtml = gsItems.length ? gsItems.map((it, idx) =>
      `<button type="button" class="gs-item${idx === gsSel ? ' active' : ''}" data-gs="${idx}">
        <span class="gs-kind">${it.kind}</span>
        <div class="gs-body">
          <div class="gs-loc">${esc(it.loc)}</div>
          <div class="gs-line">${markText(it.text, q)}</div>
        </div>
      </button>`
    ).join('') : '<div class="gs-head">没有找到匹配「' + esc(q) + '」的结果</div>';
    box.innerHTML = head + bodyHtml;
    box.hidden = false;
  }

  $('global-search').addEventListener('input', runGlobalSearch);
  $('global-search').addEventListener('focus', () => { if ($('global-search').value.trim()) runGlobalSearch(); });
  $('global-search').addEventListener('keydown', e => {
    if (e.key === 'ArrowDown' && gsItems.length) {
      e.preventDefault();
      gsSel = (gsSel + 1) % gsItems.length;
      renderGsSelection();
    } else if (e.key === 'ArrowUp' && gsItems.length) {
      e.preventDefault();
      gsSel = (gsSel - 1 + gsItems.length) % gsItems.length;
      renderGsSelection();
    } else if (e.key === 'Enter') {
      e.preventDefault();
      const it = gsItems[gsSel] || gsItems[0];
      if (it) { it.go(); e.target.blur(); }
    } else if (e.key === 'Escape') {
      closeGs();
      e.target.blur();
    }
  });
  $('gs-clear').addEventListener('click', () => {
    $('global-search').value = '';
    runGlobalSearch();
    $('global-search').focus();
  });
  $('gs-results').addEventListener('mousedown', e => { e.preventDefault(); });
  $('gs-results').addEventListener('click', e => {
    const btn = e.target.closest('[data-gs]');
    if (!btn) return;
    const it = gsItems[Number(btn.dataset.gs)];
    if (it) it.go();
  });
  document.addEventListener('click', e => {
    if (!e.target.closest('.top-search-wrap')) closeGs();
  });

  // 初始化
  renderTree();
  renderState();
  if (location.hash) routeFromHash();
  else switchTab('state', true);
})();
