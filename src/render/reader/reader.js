(() => {
  "use strict";
  const $ = (s, parent = document) => parent.querySelector(s);
  const all = (s, parent = document) => Array.from(parent.querySelectorAll(s));
  const root = document.documentElement;
  const chapters = all("article");
  const shelf = $("#shelf");
  const options = $("#options");
  const lab = $("#lab");
  const field = $("#register input");
  const note = $("#register .note");
  const list = $("#register .listings");
  const searchResults = $("#search-results");
  const compareBtn = $("#rust");
  const codeOnlyBtn = $("#code-only");
  const nightBtn = $("#night");
  const jump = $("#jump");
  if (!chapters.length || !shelf.showModal) return;

  const key = "hp-rust-reader-v2";
  let prefs = {};
  try { prefs = JSON.parse(localStorage.getItem(key)) || {}; } catch {}
  if (!prefs || typeof prefs !== "object") prefs = {};
  function save(patch) {
    Object.assign(prefs, patch);
    try { localStorage.setItem(key, JSON.stringify(prefs)); } catch {}
  }

  let current, activeLink, view = "toc";

  function appearance(skin, face, size) {
    root.dataset.skin = ["dusk", "night"].includes(skin) ? skin : "day";
    root.dataset.type = ["hei", "kai"].includes(face) ? face : "song";
    $("#typeface").value = root.dataset.type;
    $("#font").value = Number(size) || 20;
    $("output", options).value = $("#font").value;
    root.style.setProperty("--size", $("#font").value + "px");
    for (const b of all("#options [data-skin]")) {
      b.setAttribute("aria-pressed", String(b.dataset.skin === root.dataset.skin));
    }
    nightBtn.setAttribute("aria-pressed", String(root.dataset.skin === "night"));
  }
  function holdPosition(change) {
    const ceiling = $(".top").offsetHeight + 24;
    const scenes = all(".scene").filter(el => el.offsetParent !== null);
    let row = current;
    for (const s of scenes) {
      if (s.getBoundingClientRect().top > ceiling) break;
      row = s;
    }
    const before = row.getBoundingClientRect().top;
    change();
    window.scrollBy(0, row.getBoundingClientRect().top - before);
    progress();
  }
  function changeStyle(patch) {
    holdPosition(() => appearance(
      patch.skin || root.dataset.skin,
      patch.face || root.dataset.type,
      patch.size || $("#font").value
    ));
    save({ skin: root.dataset.skin, face: root.dataset.type, size: Number($("#font").value) });
  }
  function setComparison(on) {
    root.classList.toggle("compare", on);
    compareBtn.setAttribute("aria-pressed", String(on));
    save({ compare: on });
  }
  function setCodeOnly(on) {
    root.classList.toggle("only-code", on);
    codeOnlyBtn.setAttribute("aria-pressed", String(on));
    save({ onlyCode: on });
  }

  $("#appearance").onclick = () => options.showModal();
  for (const b of all("#options [data-skin]")) b.onclick = () => changeStyle({ skin: b.dataset.skin });
  $("#typeface").onchange = () => changeStyle({ face: $("#typeface").value });
  $("#font").oninput = () => changeStyle({ size: Number($("#font").value) });
  nightBtn.onclick = () => changeStyle({ skin: root.dataset.skin === "night" ? "day" : "night" });
  compareBtn.onclick = () => holdPosition(() => setComparison(!root.classList.contains("compare")));
  codeOnlyBtn.onclick = () => {
    const turnOn = !root.classList.contains("only-code");
    holdPosition(() => setCodeOnly(turnOn));
  };
  jump.onchange = () => {
    const target = document.getElementById("c" + jump.value);
    if (target) read(target, true);
  };

  // ---------- 试演面板 ----------
  const values = all(".flow div", lab);
  const vHead = $(".v-head", lab), vStop = $(".v-stop", lab), vWhy = $(".v-why", lab), vFollow = $(".v-follow", lab);
  const vCode = $(".v-code code", lab);
  const destination = $(".jump", lab);
  const origin = $(".origin", lab);
  const presetButtons = all(".preset", lab);

  function timeline(i, value, caption) {
    $("strong", values[i]).textContent = value || "";
    $("span", values[i]).textContent = caption || "";
  }
  function revise(data, source) {
    const revision = $(".revision", lab);
    revision.replaceChildren();
    const del = document.createElement("del");
    del.textContent = source;
    revision.append(del);
    if (data.expr) {
      const ins = document.createElement("ins");
      ins.textContent = data.expr;
      revision.append(ins);
    }
    timeline(0, data.before, data.name);
    timeline(1, data.after, data.result === "reject" ? data.name + "（未生效）" : data.name);
    const issue = !!data.result && data.result !== "ok";
    lab.dataset.issue = issue ? "true" : "false";
    vStop.textContent = data.stop || "";
    vCode.textContent = data.code || "";
    vCode.parentElement.hidden = !data.code;
    vWhy.textContent = data.why || "";
    vFollow.textContent = "之后又顺利执行了 " + (data.count || "0") + " 条指令";
    destination.hidden = !data.where;
    if (data.where) {
      destination.href = "#" + data.where;
      destination.dataset.line = data.line || "";
      destination.textContent = data.result === "conflict" ? "跳到冲突那一幕" : "跳到合卷末章";
    }
    switch (data.result) {
      case "reject":
        vHead.textContent = "Rejected · 当场拒绝";
        timeline(2, "当场拒绝", "此步未写入状态");
        break;
      case "conflict":
        vHead.textContent = "Conflict · 后续冲突";
        timeline(2, "后续冲突", data.stop);
        break;
      case "unfinished":
        vHead.textContent = "Unfinished · 合卷未过";
        timeline(2, "合卷未过", "卡在 finish() 终审");
        break;
      default:
        vHead.textContent = "Consistent · 全部通过";
        timeline(2, "全部通过", "后文重放与 finish() 均通过");
        break;
    }
  }
  function rehearse(step, pick) {
    if (!step) return;
    const line = step.closest(".instruction");
    const source = $("code", line).textContent;
    const opts = [step, ...all(".alternative", line)];
    origin.href = "#" + step.closest(".scene").id;
    origin.textContent = step.dataset.place;
    const matchedPreset = presetButtons.find(p => p.dataset.target === step.id);
    for (const p of presetButtons) p.setAttribute("aria-pressed", String(p === matchedPreset));
    $("h2", lab).textContent = matchedPreset ? matchedPreset.textContent : "试演";
    const variantsBox = $(".variants", lab);
    variantsBox.replaceChildren();
    const select = i => {
      for (const [j, b] of all("button", variantsBox).entries()) {
        b.setAttribute("aria-pressed", String(i === j));
      }
      revise(opts[i].dataset, source);
    };
    for (const [i, option] of opts.entries()) {
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = option.dataset.caption || "删去这步";
      b.onclick = () => select(i);
      variantsBox.append(b);
    }
    select(Math.min(pick ?? 0, opts.length - 1));
    if (!lab.open) lab.showModal();
    lab.scrollTop = 0;
  }
  for (const p of presetButtons) {
    const target = document.getElementById(p.dataset.target);
    if (target) p.onclick = () => rehearse(target, 0);
    else p.hidden = true;
  }
  $("#rehearse").onclick = () => {
    const inScene = current ? $(".try", current) : null;
    const presetFirst = presetButtons.find(p => !p.hidden);
    const target = inScene || (presetFirst && document.getElementById(presetFirst.dataset.target)) || $(".try");
    if (target) rehearse(target, 0);
  };
  for (const d of [options, shelf, lab]) {
    d.addEventListener("click", e => {
      if (e.target !== d) return;
      const box = d.getBoundingClientRect();
      if (e.clientX < box.left || e.clientX > box.right || e.clientY < box.top || e.clientY > box.bottom) d.close();
    });
  }

  // ---------- 阅读位置与翻页 ----------
  function progress() {
    if (!current) return;
    const last = root.scrollHeight - window.innerHeight;
    const within = last > 0 ? Math.max(0, Math.min(1, scrollY / last)) : 1;
    const pct = (Number(current.dataset.number) - 1 + within) / chapters.length;
    $("#progress").style.width = (100 * Math.max(0, Math.min(1, pct))) + "%";
  }
  function resolve(id) {
    const element = document.getElementById(id);
    return element && element.matches("article, .scene") ? element : null;
  }
  function read(target, navigate = false) {
    if (!target) return;
    if (shelf.open) shelf.close();
    if (lab.open) lab.close();
    document.querySelectorAll(".instruction.hit").forEach(el => el.classList.remove("hit"));
    current?.classList.remove("current");
    activeLink?.removeAttribute("aria-current");
    current = target.closest("article");
    current.classList.add("current");
    activeLink = $('#toc .chapter-link[data-ch="' + current.dataset.number + '"]');
    activeLink?.setAttribute("aria-current", "page");
    document.title = $("h1", current).textContent + " · 总第" + current.dataset.number + "回 — 哈利·波特";
    jump.value = current.dataset.number;
    if (navigate && location.hash !== "#" + target.id) {
      history.pushState(null, "", "#" + target.id);
    }
    target.scrollIntoView({ block: "start" });
    progress();
    save({ last: target.id });
  }
  let scrollTimer;
  window.addEventListener("scroll", () => {
    progress();
    clearTimeout(scrollTimer);
    scrollTimer = setTimeout(() => {
      if (!current) return;
      const ceiling = $(".top").offsetHeight + 24;
      let row = current;
      for (const s of all(".scene", current)) {
        if (s.getBoundingClientRect().top > ceiling) break;
        row = s;
      }
      save({ last: row.id });
    }, 240);
  }, { passive: true });
  window.addEventListener("hashchange", () => {
    const target = resolve(location.hash.slice(1));
    if (target) read(target, false);
  });

  // ---------- 故事簿与全文搜索 ----------
  let pages;
  function entries() {
    if (pages) return pages;
    pages = [];
    for (const c of chapters) {
      const folio = $(".folio", c).textContent;
      const title = $("h1", c).textContent;
      pages.push({ id: c.id, label: title, texts: [folio, title, $(".subtitle", c).textContent], code: [] });
      for (const s of all(".scene", c)) {
        const place = $("h2 a", s).lastChild.textContent;
        pages.push({
          id: s.id,
          label: title + " · " + place,
          texts: [place, ...all("p", s).map(el => el.textContent)],
          code: all(".instruction code", s).map(el => el.textContent)
        });
      }
    }
    return pages;
  }
  function excerpt(line, query) {
    const small = document.createElement("small");
    const at = line.indexOf(query), end = at + query.length;
    const mark = document.createElement("mark");
    mark.textContent = query;
    small.append(
      (at > 14 ? "…" : "") + line.slice(Math.max(0, at - 14), at),
      mark,
      line.slice(end, end + 26) + (line.length > end + 26 ? "…" : "")
    );
    return small;
  }
  function find(query) {
    searchResults.replaceChildren();
    if (!query) {
      note.textContent = "";
      return;
    }
    let total = 0;
    for (const page of entries()) {
      const body = page.texts.find(s => s.includes(query));
      const code = page.code.find(s => s.includes(query));
      if (!body && !code) continue;
      total++;
      if (total > 200) continue;
      const link = document.createElement("a");
      link.className = "entry";
      link.href = "#" + page.id;
      if (!body) link.dataset.trace = "1";
      link.append(document.createTextNode(page.label + (body ? "" : " · Rust")), excerpt(body || code, query));
      searchResults.append(link);
    }
    note.textContent = total === 0 ? "未找到" : total > 200 ? "共 " + total + " 处（显示前 200 处）" : "共 " + total + " 处";
  }

  const labels = {
    toc: ["按章名、部.章或总回次查找", "章"],
    horcrux: ["筛选魂器、主人或销毁者", "项"],
    items: ["筛选器物或持有人", "件"],
    people: ["筛选人物或身份", "人"],
    spells: ["筛选咒语或施咒者", "个咒语"],
    threads: ["筛选伏笔或结局", "条"],
    cup: ["筛选学院、学年或球队", "条"],
    search: ["搜索正文与 Rust 指令", ""]
  };
  function filter() {
    const query = field.value.trim();
    if (view === "search") return find(query);
    const section = document.getElementById(view);
    if (!section) return;
    list.scrollTop = 0;
    let count = 0;
    const numeric = view === "toc" && /^\d+(\.\d+)?$/.test(query);
    for (const item of all(".entry", section)) {
      const match = numeric
        ? item.dataset.ch === query || item.dataset.bc === query
        : item.textContent.includes(query);
      item.hidden = !match;
      if (!item.hidden) count++;
      if (item.tagName === "DETAILS") item.open = !!query && !item.hidden;
    }
    if (view === "toc") {
      for (const vol of all(".volume", section)) {
        vol.hidden = !$(".entry:not([hidden])", vol);
      }
    }
    note.textContent = count === 0 ? "未找到" : count + " " + labels[view][1];
  }
  function tab(name) {
    if (!labels[name]) name = "toc";
    view = name;
    for (const b of all("[data-tab]")) b.setAttribute("aria-pressed", String(b.dataset.tab === view));
    for (const section of all(".listings > section")) section.hidden = section.id !== view;
    if (!field.value) {
      for (const group of all("details.entry[open]", list)) group.open = false;
    }
    field.placeholder = labels[view][0];
    field.value = "";
    filter();
    if (view === "toc" && current) {
      for (const vol of all(".volume", list)) vol.open = vol.dataset.book === current.dataset.book;
      if (activeLink) activeLink.scrollIntoView({ block: "center" });
    }
    if (view === "search") field.focus();
  }
  function show(viewName) {
    if (!shelf.open) shelf.showModal();
    tab(viewName);
  }

  shelf.append($("#register"));
  field.oninput = filter;
  field.onkeydown = e => {
    if (e.isComposing) return;
    if (e.key !== "Enter") return;
    const first = $(".entry:not([hidden])", document.getElementById(view));
    if (first) (first.matches("a") ? first : $("a", first))?.click();
  };
  for (const b of all("[data-tab]")) b.onclick = () => tab(b.dataset.tab);

  document.addEventListener("click", e => {
    if (e.ctrlKey || e.metaKey || e.altKey || e.shiftKey || e.defaultPrevented) return;
    const closeBtn = e.target.closest("[data-close], .reg-close");
    if (closeBtn) {
      e.preventDefault();
      if (closeBtn.dataset.close) document.getElementById(closeBtn.dataset.close)?.close();
      else shelf.close();
      return;
    }
    const viewBtn = e.target.closest("[data-view]");
    if (viewBtn) {
      e.preventDefault();
      show(viewBtn.dataset.view);
      return;
    }
    const tryBtn = e.target.closest(".try");
    if (tryBtn) {
      e.preventDefault();
      rehearse(tryBtn, 0);
      return;
    }
    const action = e.target.closest("a[href^='#']");
    if (!action) return;
    const target = resolve(action.hash.slice(1));
    if (!target) return;
    e.preventDefault();
    if (lab.contains(action)) {
      const lineId = action.classList.contains("jump") ? action.dataset.line : "";
      read(target, true);
      setComparison(true);
      if (lineId) {
        const line = document.getElementById(lineId)?.closest(".instruction");
        if (line) {
          line.classList.add("hit");
          line.scrollIntoView({ block: "center" });
        }
      }
      return;
    }
    if (action.dataset.trace === "1") setComparison(true);
    read(target, true);
  });

  document.addEventListener("keydown", e => {
    if (shelf.open || options.open || lab.open || e.isComposing || e.metaKey || e.ctrlKey || e.altKey || e.shiftKey) return;
    if (["INPUT", "TEXTAREA", "SELECT"].includes(document.activeElement?.tagName)) return;
    if (e.key === "/") {
      e.preventDefault();
      show("search");
      return;
    }
    if (root.classList.contains("only-code")) return;
    const direction = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
    if (!direction) return;
    const next = chapters[Number(current.dataset.number) - 1 + direction];
    if (next) {
      e.preventDefault();
      read(next, true);
    }
  });

  // ---------- 启动与 URL 参数 ----------
  if ("scrollRestoration" in history) history.scrollRestoration = "manual";
  appearance(prefs.skin, prefs.face, prefs.size);
  root.classList.add("js");
  const query = new URLSearchParams(location.search);
  const traceId = query.get("trace");
  let traceTarget = null;
  if (traceId) {
    const el = document.getElementById(traceId);
    traceTarget = resolve(traceId) || el?.closest(".scene, article") || null;
    if (traceTarget) {
      setComparison(true);
      const det = $(".scene-state", traceTarget);
      if (det) det.open = true;
    }
  } else {
    setComparison(prefs.compare === true);
  }
  setCodeOnly(prefs.onlyCode === true);
  const labParam = query.get("lab");
  const labBtn = labParam ? document.getElementById(labParam) : null;
  const trialStep = labBtn && labBtn.matches(".try") ? labBtn : null;
  if (trialStep) setComparison(true);
  const hashTarget = resolve(location.hash.slice(1));
  const start = trialStep?.closest(".scene") || hashTarget || traceTarget || resolve(prefs.last) || chapters[0];
  read(start, false);
  if (trialStep) rehearse(trialStep, 0);
})();
