// QHealth page script. Every page works without it; this adds:
// 1. suggestions while typing in every search box,
// 2. the theme by sunrise and sunset, its switch without a page reload, and no repainting by Dark Reader,
// 3. click-to-load YouTube videos (no request to YouTube before a click),
// 4. the BMI result while typing (same bands as the server, read from the page),
// 5. on the home page, a quick look at one age group (remembered on this device only).
// 6. on the prescriptions, hiding them when the session ends,
// 7. with sign-in set up: the hearts, filled for the person who is signed in,
// 8. on a dish: ticks and portions kept for the day, cooking step by step,
// 9. large text, a filter of the food list, a busy look for slow buttons.
// Every text comes from the page, in the page's language.
// No inline handlers (CSP script-src 'self'); text is set with textContent.

const base = document.documentElement.dataset.base || "";
const calm = matchMedia("(prefers-reduced-motion: reduce)");

// "Đậu hũ" as "dau hu", as the server folds a question.
const fold = (s) => s.normalize("NFD").replace(/\p{M}/gu, "").replace(/đ/gi, "d").toLowerCase();

// ---------------------------------------------------------------- search
// The server ranks (one set of rules); this only asks and draws.
function setupSearch(form) {
  const input = form.querySelector("input[data-instant]");
  const box = form.querySelector(".instant");
  if (!input || !box) return;
  let active = -1;
  let timer = 0;
  let ask = null;

  const close = () => { box.hidden = true; active = -1; input.setAttribute("aria-expanded", "false"); input.removeAttribute("aria-activedescendant"); };

  const lookup = async () => {
    ask?.abort();
    const q = input.value.trim();
    if (q.length < 2) { close(); return; }
    ask = new AbortController();
    try {
      const r = await fetch(`${base}/api/goi-y?q=${encodeURIComponent(q)}`, { credentials: "same-origin", signal: ask.signal });
      if (!r.ok) return;
      const hits = await r.json();
      // The answer may come after the reader has left the box.
      if (form.contains(document.activeElement)) render(hits);
    } catch { /* replaced by a newer question, or offline: Enter still works */ }
  };

  const render = (hits) => {
    active = -1;
    input.removeAttribute("aria-activedescendant");
    box.replaceChildren();
    if (!hits.length) {
      const p = document.createElement("p");
      p.className = "none";
      p.textContent = box.dataset.none;
      box.append(p);
    }
    hits.forEach((e, i) => {
      const a = document.createElement("a");
      a.href = e.url;
      a.setAttribute("role", "option");
      a.id = `${input.id}-sug-${i}`;
      const kind = document.createElement("span");
      kind.className = "kind";
      kind.textContent = e.kind;
      const title = document.createElement("span");
      title.textContent = e.title;
      a.append(kind, title);
      box.append(a);
    });
    active = -1;
    box.hidden = false;
    input.setAttribute("aria-expanded", "true");
  };

  const move = (step) => {
    const items = [...box.querySelectorAll("a")];
    if (!items.length) return;
    active = (active + step + items.length) % items.length;
    items.forEach((el, i) => el.setAttribute("aria-selected", String(i === active)));
    items[active].scrollIntoView({ block: "nearest" });
    input.setAttribute("aria-activedescendant", items[active].id);
  };

  box.id = `${input.id}-sug`;
  input.setAttribute("aria-controls", box.id);
  input.setAttribute("role", "combobox");
  input.setAttribute("aria-autocomplete", "list");
  input.setAttribute("aria-expanded", "false");
  input.addEventListener("input", () => { clearTimeout(timer); timer = setTimeout(lookup, 120); });
  form.addEventListener("submit", () => { clearTimeout(timer); ask?.abort(); });
  input.addEventListener("keydown", (ev) => {
    if (ev.isComposing) return;
    if (ev.key === "ArrowDown") { ev.preventDefault(); move(1); }
    else if (ev.key === "ArrowUp") { ev.preventDefault(); move(-1); }
    else if (ev.key === "Escape") { close(); }
    else if (ev.key === "Enter" && active >= 0) {
      ev.preventDefault();
      const a = box.querySelectorAll("a")[active];
      if (a) window.location.href = a.href;
    }
  });
  // Safari does not focus a link that is pressed, so a press inside the form
  // must not count as leaving it.
  let pressed = false;
  form.addEventListener("pointerdown", () => { pressed = true; setTimeout(() => { pressed = false; }, 300); });
  form.addEventListener("focusout", (ev) => { if (!pressed && !form.contains(ev.relatedTarget)) close(); });
  document.addEventListener("click", (ev) => { if (!form.contains(ev.target)) close(); });
}

// ---------------------------------------------------------------- theme
// Three places: auto, light, dark. On auto the page is light by day and dark by
// night: the server sends the right theme and today's sunrise and sunset
// (data-sun: minutes of the day in Vietnam, sun.rs), and this changes it on
// time while the page stays open. Light and dark stay until changed.
// Theme and large text are one choice for all QHome sites, in the cookie
// `qhome_ui` (qhome-ui.js; the server writes the same in app.rs).
function setupLook(themes, sizes) {
  const root = document.documentElement;
  const [rise, set] = root.dataset.sun.split(",").map((m) => Number(m) * 60);
  const DAY = 86400;
  const clock = () => (Date.now() / 1000 + 7 * 3600) % DAY;
  const bySun = () => { const t = clock(); return t >= rise && t < set ? "light" : "dark"; };
  const untilChange = () => { const t = clock(); return Math.ceil([rise, set, rise + DAY].find((at) => at > t) - t); };
  // Without the shared cookie: what the server read from the old ones.
  let look = { theme: themes.dataset.choice, big: "chuTo" in root.dataset };
  let timer = 0;
  const show = () => {
    const theme = look.theme === "auto" ? bySun() : look.theme;
    root.dataset.theme = theme;
    // Same values as `color_scheme` in crates/qhealth/src/pages.rs.
    document.querySelector('meta[name="color-scheme"]').content = `only ${theme}`;
    // And as `theme_color` there.
    document.querySelector('meta[name="theme-color"]').content = theme === "dark" ? "#0f1513" : "#f6f4ee";
    themes.dataset.choice = look.theme;
    themes.querySelectorAll("button").forEach((b) => b.setAttribute("aria-pressed", String(b.value === look.theme)));
    if (look.big) root.dataset.chuTo = "1"; else delete root.dataset.chuTo;
    const size = sizes.querySelector("button");
    size.setAttribute("aria-pressed", String(look.big));
    size.value = look.big ? "thuong" : "to";
    clearTimeout(timer);
    if (look.theme === "auto") timer = setTimeout(show, untilChange() * 1000);
  };
  // Another tab, or another QHome site, may have used the switch. When cookies
  // are blocked the choice of this page stays.
  const refresh = () => { look = window.qhomeUi.read() ?? look; show(); };
  const choose = (change) => {
    look = { ...(window.qhomeUi.read() ?? look), ...change };
    window.qhomeUi.write(look);
    show();
  };
  themes.addEventListener("submit", (ev) => {
    const theme = ev.submitter?.value;
    if (!theme) return;
    ev.preventDefault();
    choose({ theme });
  });
  sizes.addEventListener("submit", (ev) => {
    ev.preventDefault();
    choose({ big: sizes.querySelector("button").value === "to" });
  });
  // A timer sleeps with the device.
  document.addEventListener("visibilitychange", () => { if (!document.hidden) refresh(); });
  window.addEventListener("pageshow", refresh);
  refresh();
}

// Dark Reader's dynamic mode obeys <meta name="darkreader-lock">. Its filter and
// static modes ignore it and add a style element: switch that off. (Removing
// it would make the extension add it again.)
function ignoreDarkReader() {
  const off = () => document.querySelectorAll("style.darkreader:not([media='not all'])")
    .forEach((style) => { style.media = "not all"; });
  off();
  new MutationObserver(off).observe(document.head, { childList: true });
}

// ---------------------------------------------------------------- videos
function setupVideo(btn) {
  btn.addEventListener("click", () => {
    const id = btn.dataset.yt;
    if (!/^[A-Za-z0-9_-]{11}$/.test(id)) return;
    const li = btn.closest(".video");
    const frame = document.createElement("div");
    frame.className = "frame";
    const iframe = document.createElement("iframe");
    iframe.src = `https://www.youtube-nocookie.com/embed/${id}?autoplay=1&rel=0`;
    iframe.title = btn.getAttribute("aria-label") || "Video";
    iframe.allow = "autoplay; encrypted-media; picture-in-picture; fullscreen";
    iframe.referrerPolicy = "strict-origin-when-cross-origin";
    iframe.loading = "lazy";
    frame.append(iframe);
    li.classList.add("playing");
    btn.replaceWith(frame);
    iframe.focus();
  });
}

// ---------------------------------------------------------------- recipes
// Amounts for another number of portions; the texts are those of
// `amount_text` in crates/qhealth/src/recipes.rs.
const SPOONS = [[0.25, "¼"], [0.33, " 1/3"], [0.5, "½"], [0.67, " 2/3"], [0.75, "¾"]];
// "2½", "1 2/3"; as `spoons` in recipes.rs.
function spoons(q, format) {
  if (q > 20) return format.format(Math.round(q));
  const whole = Math.floor(q + 0.01);
  const part = SPOONS.find(([v]) => Math.abs(q - whole - v) < 0.01);
  if (!part) return format.format(q);
  return (whole ? format.format(whole) + part[1] : part[1]).trim();
}

// What was done with a dish today (ticks, portions, step), on this device only.
// Another day starts clean.
const TODAY = "qh_nau";
function kept(dish) {
  const read = () => {
    const day = new Date().toLocaleDateString("sv");
    try {
      const all = JSON.parse(localStorage.getItem(TODAY));
      if (all?.day === day) return all;
    } catch { /* private mode, or not ours */ }
    return { day };
  };
  return [{ ...read()[dish] }, (change) => {
    const all = read();
    all[dish] = { ...all[dish], ...change };
    try { localStorage.setItem(TODAY, JSON.stringify(all)); } catch { /* private mode */ }
  }];
}

// "Cần có: 300 g thịt bò, 2 tép tỏi" for other portions. Only a number before
// one of these units is an amount: "½ thịt đã ướp" is a share, "nồi 15 cm" a
// size, "lần 2" a turn, and they stay.
const NUMBER = "(?:\\d+ \\d\\/\\d|\\d+\\/\\d+|\\d+(?:[.,]\\d+)?[½¼¾]?|[½¼¾])";
const UNIT = "kg|g|ml|lít|muỗng|mcf|mc|cup|cúp|lon|tép|trái|quả|củ|con|cây|lá|trứng|lòng|viên|miếng|nhánh|rễ|đầu|tai|vắt|gói|bó|lọn|lát|hoa|khúc|đùi|bánh|khoanh";
// No lookbehind: Safari before 16.4 cannot read it and would drop this whole file.
const AMOUNT = new RegExp(`(^|[^\\p{L}\\d.,/])(${NUMBER})(?:(\\s?–\\s?)(${NUMBER}))?(?=\\s(${UNIT})(?!\\p{L}))`, "gu");
const SIGNS = { "½": 0.5, "¼": 0.25, "¾": 0.75 };
function valueOf(text) {
  let sum = 0;
  for (const t of text.replace(/[½¼¾]/g, (c) => ` ${c}`).trim().split(/\s+/)) {
    const [a, b] = t.split("/");
    sum += SIGNS[t] ?? (b ? Number(a) / Number(b) : Number(a.replace(",", ".")));
  }
  return sum;
}
function scaleUses(text, k, format) {
  if (k === 1) return text;
  const one = (n, unit) => {
    const v = valueOf(n) * k;
    if (/^(g|ml)$/.test(unit)) return format.format(v < 10 ? Math.round(v * 10) / 10 : Math.round(v));
    return spoons(Math.round(v * 100) / 100, format);
  };
  return text.replace(AMOUNT, (_, before, a, dash, b, unit) => before + one(a, unit) + (b ? dash + one(b, unit) : ""));
}

function setupPortions(box) {
  const made = Number(box.dataset.portions);
  const bar = box.querySelector(".portions");
  if (!bar || !(made > 0)) return;
  const count = bar.querySelector("[data-count]");
  const scaled = box.querySelector("[data-scaled]");
  const format = new Intl.NumberFormat({ vi: "vi-VN", en: "en-US", ja: "ja-JP" }[box.dataset.lang], { maximumFractionDigits: 2 });
  const [mine, keep] = kept(box.dataset.dish);
  const uses = [...document.querySelectorAll("[data-uses]")].map((el) => [el, el.textContent]);
  let portions = mine.p >= 1 && mine.p <= 20 ? mine.p : made;
  const ticks = [...box.querySelectorAll(".part input")];
  ticks.forEach((t, i) => { t.checked = Boolean(mine.t?.includes(i)); });
  box.addEventListener("change", () => keep({ t: ticks.flatMap((t, i) => (t.checked ? [i] : [])) }));
  const show = () => {
    const k = portions / made;
    count.textContent = count.dataset.text.replace("{0}", format.format(portions));
    scaled.hidden = portions === made;
    for (const b of bar.querySelectorAll("button")) {
      const next = portions + Number(b.dataset.step);
      b.disabled = next < 1 || next > 20;
    }
    for (const el of box.querySelectorAll(".part-amount")) {
      const { g, qty, unit, about } = el.dataset;
      const q = Number(qty) * k;
      const measure = qty === undefined ? unit : unit.replace("{0}", spoons(q, format));
      const n = Number(g) * k;
      const grams = g === undefined ? "" : `${about === undefined ? "" : "≈"}${format.format(n < 10 ? Math.round(n * 10) / 10 : Math.round(n))} g`;
      el.textContent = [grams, measure].filter(Boolean).join(" · ");
    }
    for (const [el, text] of uses) el.textContent = scaleUses(text, k, format);
  };
  bar.addEventListener("click", (e) => {
    const b = e.target.closest("button");
    if (!b) return;
    portions += Number(b.dataset.step);
    keep({ p: portions });
    show();
    if (!calm.matches) for (const el of box.querySelectorAll(".part-amount")) el.animate({ opacity: [0.35, 1] }, 150);
  });
  show();
  bar.hidden = false;
}

// A step's part of the video plays inside the step, one at a time. Without
// JavaScript, or with a modifier key, the link opens YouTube.
function setupClip(link) {
  link.addEventListener("click", (e) => {
    if (e.ctrlKey || e.metaKey || e.shiftKey || e.altKey) return;
    const { clip, start, end, title } = link.dataset;
    if (!/^[A-Za-z0-9_-]{11}$/.test(clip)) return;
    e.preventDefault();
    document.querySelectorAll(".step .frame").forEach((f) => f.remove());
    const frame = document.createElement("div");
    frame.className = "frame";
    const iframe = document.createElement("iframe");
    iframe.src = `https://www.youtube-nocookie.com/embed/${clip}?autoplay=1&rel=0&start=${Number(start)}&end=${Number(end)}`;
    iframe.title = title;
    iframe.allow = "autoplay; encrypted-media; picture-in-picture; fullscreen";
    iframe.referrerPolicy = "strict-origin-when-cross-origin";
    frame.append(iframe);
    link.closest(".step").querySelector(".step-media").prepend(frame);
    frame.scrollIntoView({ block: "nearest" });
    iframe.focus({ preventScroll: true });
  });
}

// The picture of a recipe in a dialog; without this the link opens it.
function setupPreview(link) {
  const box = document.getElementById(link.dataset.preview);
  if (!box?.showModal) return;
  link.setAttribute("aria-haspopup", "dialog");
  link.addEventListener("click", (e) => {
    if (e.ctrlKey || e.metaKey || e.shiftKey || e.altKey) return;
    e.preventDefault();
    box.showModal();
  });
  // A click beside the box closes it.
  box.addEventListener("click", (e) => { if (e.target === box) box.close(); });
}

// One step at a time in large text; the screen stays on where the browser
// allows it. The steps are copies of those on the page.
function setupCooking(button) {
  const box = document.getElementById(button.dataset.cook);
  const steps = [...document.querySelectorAll(".step")];
  if (!box?.showModal || !steps.length) return;
  const body = box.querySelector("[data-cook-body]");
  const at = box.querySelector("[data-cook-at]");
  const [back, next] = box.querySelectorAll("[data-cook-go]");
  const [mine, keep] = kept(document.querySelector("[data-dish]").dataset.dish);
  let now = steps[mine.s] ? mine.s : 0;
  let lock = null;
  const stayOn = async () => {
    if (!box.open || document.hidden) return;
    try { lock = await navigator.wakeLock?.request("screen"); } catch { /* refused, e.g. low battery */ }
    if (!box.open) lock?.release();
  };
  const show = () => {
    const photo = steps[now].querySelector(".step-media img")?.cloneNode();
    if (photo) photo.loading = "eager";
    body.replaceChildren(...[photo, steps[now].querySelector(".step-text").cloneNode(true)].filter(Boolean));
    body.scrollTop = 0;
    at.textContent = box.dataset.of.replace("{0}", now + 1).replace("{1}", steps.length);
    back.disabled = now === 0;
    next.textContent = now === steps.length - 1 ? next.dataset.last : next.dataset.next;
    keep({ s: now });
  };
  const go = (by) => {
    if (now + by >= steps.length) { now = 0; keep({ s: 0 }); box.close(); return; }
    now = Math.max(0, now + by);
    show();
    body.focus({ preventScroll: true });
  };
  button.addEventListener("click", () => { show(); box.showModal(); body.focus({ preventScroll: true }); stayOn(); });
  back.addEventListener("click", () => go(-1));
  next.addEventListener("click", () => go(1));
  box.addEventListener("keydown", (e) => {
    if (e.key === "ArrowRight") go(1);
    else if (e.key === "ArrowLeft") go(-1);
  });
  box.addEventListener("close", () => { lock?.release(); lock = null; });
  document.addEventListener("visibilitychange", stayOn);
  button.hidden = false;
}

// The picture takes a moment to draw: say so, and refuse a second press.
// Anything that goes wrong falls back to the plain link.
function setupSave(link) {
  const label = [...link.childNodes].find((n) => n.nodeType === Node.TEXT_NODE && n.data.trim());
  let plain = false;
  link.addEventListener("click", async (e) => {
    if (plain || e.ctrlKey || e.metaKey || e.shiftKey || e.altKey) return;
    e.preventDefault();
    if (link.ariaBusy === "true") return;
    const text = label.data;
    link.setAttribute("aria-busy", "true");
    label.data = link.dataset.busyText;
    try {
      const r = await fetch(link.href);
      if (!r.ok) throw new Error(String(r.status));
      const a = document.createElement("a");
      a.href = URL.createObjectURL(await r.blob());
      a.download = link.download;
      a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 60000);
    } catch {
      plain = true;
      link.click();
      plain = false;
    }
    link.setAttribute("aria-busy", "false");
    label.data = text;
  });
}

// Drawings move only while their step is in view.
function setupSteps(block) {
  const seen = new IntersectionObserver((list) => {
    list.forEach((e) => e.target.classList.toggle("in-view", e.isIntersecting));
  }, { threshold: 0.35 });
  block.classList.add("watch");
  block.querySelectorAll(".step").forEach((s) => seen.observe(s));
  // Photos that go sideways on a phone can be moved with the arrow keys.
  const reach = new ResizeObserver((list) => {
    for (const { target: m } of list) {
      if (m.scrollWidth > m.clientWidth + 1) {
        m.tabIndex = 0;
        m.setAttribute("role", "group");
        m.setAttribute("aria-label", m.dataset.label);
      } else {
        for (const a of ["tabindex", "role", "aria-label"]) m.removeAttribute(a);
      }
    }
  });
  block.querySelectorAll(".step-media").forEach((m) => reach.observe(m));
}

// ---------------------------------------------------------------- foods
function setupFoodFind(box) {
  const input = box.querySelector("input");
  const count = box.querySelector("[role=status]");
  const groups = [...document.querySelectorAll(".cols > section")].map((s) => [
    s, [...s.querySelectorAll("tbody tr")].map((r) => [r, r.querySelector("th").textContent.normalize("NFC").toLowerCase()]),
  ]);
  const jump = document.querySelector(".food-jump");
  const show = () => {
    const words = input.value.normalize("NFC").toLowerCase().trim().split(/\s+/).filter(Boolean);
    // Typed with marks, "cá" is not "cả": then the word must be the same.
    const has = (name, w) => (fold(w) === w ? fold(name).includes(w) : ` ${name.replace(/[(),]/g, " ")}`.includes(` ${w}`));
    let n = 0;
    for (const [section, rows] of groups) {
      let here = 0;
      for (const [row, name] of rows) {
        row.hidden = !words.every((w) => has(name, w));
        if (!row.hidden) here += 1;
      }
      section.hidden = !here;
      n += here;
    }
    jump.hidden = words.length > 0;
    count.textContent = !words.length ? "" : n ? count.dataset.text.replace("{0}", n) : count.dataset.none;
  };
  input.addEventListener("input", show);
  // The browser fills the field again after "back".
  window.addEventListener("pageshow", show);
  box.hidden = false;
}

// ---------------------------------------------------------------- page to page
// The fade between pages is in app.css. No fade to or from the emergency page
// (nothing may delay it) and the prescriptions (no picture of them is kept).
const STILL = /\/huong-dan\/khan-cap$|\/don-thuoc|\/thuoc(\/|$)/;
if (location.pathname.endsWith("/huong-dan/khan-cap")) document.documentElement.dataset.still = "1";
window.addEventListener("pageswap", (e) => {
  if (!e.viewTransition) return;
  const to = e.activation?.entry?.url ? new URL(e.activation.entry.url).pathname : "";
  if (STILL.test(to) || STILL.test(location.pathname)) { e.viewTransition.skipTransition(); return; }
  if (!to.includes("/nau-an/")) return;
  const photo = document.querySelector(`a.recipe-card[href="${CSS.escape(to)}"] img`);
  const { top, bottom } = photo?.getBoundingClientRect() ?? {};
  if (!photo || bottom < 0 || top > innerHeight) return;
  photo.style.viewTransitionName = "mon";
  e.viewTransition.finished.finally(() => { photo.style.viewTransitionName = ""; });
});

// ---------------------------------------------------------------- BMI
// Mirrors crates/qhealth/src/bmi.rs; the bands come from the page, so the
// thresholds live in one place. Numbers never leave the browser here.
function setupBmi(box) {
  const form = box.querySelector("form");
  let bands;
  try { bands = JSON.parse(box.dataset.bands); } catch { return; }
  const msg = box.dataset;
  const lo = Number(box.dataset.scaleLo), hi = Number(box.dataset.scaleHi);
  const $ = (sel) => box.querySelector(sel);
  const out = {
    error: $("[data-bmi-error]"), value: $("[data-bmi-value]"), band: $("[data-bmi-band]"),
    marker: $("[data-bmi-marker]"), advice: $("[data-bmi-advice]"),
    waist: $("[data-bmi-waist]"), waistLimit: $("[data-bmi-waist-limit]"),
  };
  const parse = (s) => {
    const t = s.trim().replace(",", ".");
    if (!t || t.length > 8 || !/^[0-9.]+$/.test(t)) return null;
    const v = Number(t);
    return Number.isFinite(v) ? v : null;
  };
  const num = (v) => (Number.isInteger(v) ? String(v) : v.toFixed(1).replace(".", box.dataset.point));
  const show = (el, on) => { el.hidden = !on; };

  const update = () => {
    const h = parse(form.cao.value), w = parse(form.nang.value);
    const empty = !form.cao.value.trim() || !form.nang.value.trim();
    let err = "";
    let b = null;
    if (!empty) {
      if (h === null || w === null) err = msg.msgNumber;
      else if (h < 100 || h > 230) err = msg.msgHeight;
      else if (w < 25 || w > 300) err = msg.msgWeight;
      else b = Math.round((w / ((h / 100) ** 2)) * 10) / 10;
    }
    out.error.textContent = err;
    show(out.error, Boolean(err));
    if (b === null) {
      out.value.textContent = "–";
      show(out.band, false);
      out.marker.setAttribute("visibility", "hidden");
      out.advice.textContent = msg.msgEmpty;
      show(out.waist, false);
      return;
    }
    const band = [...bands].reverse().find((x) => b >= x.from) || bands[0];
    out.value.textContent = num(b);
    out.band.textContent = band.label;
    out.band.dataset.key = band.key;
    show(out.band, true);
    const pos = Math.round(((Math.min(hi, Math.max(lo, b)) - lo) / (hi - lo)) * 1000) / 10;
    out.marker.setAttribute("transform", `translate(${pos} 0)`);
    out.marker.removeAttribute("visibility");
    out.advice.textContent = band.advice;
    const sex = form.querySelector("input[name=gioi]:checked")?.value;
    const limit = sex === "nam" || sex === "nu" ? Number(box.dataset["waist" + (sex === "nam" ? "Nam" : "Nu")]) : null;
    const waist = parse(form.vong.value);
    const over = limit !== null && waist !== null && waist >= 40 && waist <= 200 && waist >= limit;
    if (limit !== null) out.waistLimit.textContent = String(limit);
    show(out.waist, over);
  };

  form.addEventListener("input", update);
  form.addEventListener("submit", (e) => { e.preventDefault(); update(); });
}

// ---------------------------------------------------------------- age peek
function setupPeeks(list) {
  const hint = document.querySelector("[data-peek-hint]");
  const panels = [...document.querySelectorAll("[data-peek-panel]")];
  const chips = [...list.querySelectorAll("a[data-peek]")];
  if (!hint || !panels.length) return;
  const pick = (slug, remember) => {
    const panel = panels.find((p) => p.dataset.peekPanel === slug);
    if (!panel) return false;
    panels.forEach((p) => { p.hidden = p !== panel; });
    hint.hidden = true;
    chips.forEach((c) => { if (c.dataset.peek === slug) c.setAttribute("aria-current", "true"); else c.removeAttribute("aria-current"); });
    if (remember) { try { localStorage.setItem("qh_stage", slug); } catch { /* private mode */ } }
    return true;
  };
  chips.forEach((c) => {
    c.setAttribute("aria-controls", `peek-${c.dataset.peek}`);
    c.addEventListener("click", (e) => { if (pick(c.dataset.peek, true)) e.preventDefault(); });
  });
  let saved = null;
  try { saved = localStorage.getItem("qh_stage"); } catch { /* ignore */ }
  if (saved) pick(saved, false);
}

// Men / women filter. One choice for the whole site, kept on this device.
function setupSexFilters(filters) {
  if (!filters.length) return;
  const apply = (sex, remember) => {
    document.querySelectorAll("[data-sex]").forEach((el) => { el.hidden = Boolean(sex) && el.dataset.sex !== sex; });
    filters.forEach((f) => f.querySelectorAll("button[data-sex-pick]").forEach((b) => {
      b.setAttribute("aria-pressed", String(b.dataset.sexPick === sex));
    }));
    if (remember) { try { localStorage.setItem("qh_sex", sex); } catch { /* private mode */ } }
  };
  filters.forEach((f) => {
    f.hidden = false;
    f.querySelectorAll("button[data-sex-pick]").forEach((b) => {
      b.addEventListener("click", () => apply(b.dataset.sexPick, true));
    });
  });
  let saved = "";
  try { saved = localStorage.getItem("qh_sex") || ""; } catch { /* ignore */ }
  if (saved === "nam" || saved === "nu") apply(saved, false);
}

// ---------------------------------------------------------------- vault
// The page must not keep showing the prescriptions on an unattended screen. A
// timer may sleep with the device, so the clock is also read when the page comes
// back. A page brought back by "back" is asked for again: the person may have
// signed out since.
function setupVault(box) {
  const idle = Number(box.dataset.idle) * 1000;
  const cover = box.querySelector("[data-vault-cover]");
  if (!(idle > 0) || !cover) return;
  let last = Date.now();
  let done = false;
  const hide = () => {
    done = true;
    clearInterval(timer);
    box.querySelectorAll(".member").forEach((el) => el.remove());
    cover.hidden = false;
  };
  const check = () => { if (!done && Date.now() - last >= idle) hide(); };
  // Look before counting the touch: the first touch after a sleep is late.
  const touch = () => { check(); last = Date.now(); };
  const timer = setInterval(check, 5000);
  ["pointerdown", "keydown", "scroll"].forEach((ev) => window.addEventListener(ev, touch, { passive: true }));
  window.addEventListener("focus", check);
  window.addEventListener("pageshow", (e) => { if (e.persisted) { hide(); location.reload(); } });
  document.addEventListener("visibilitychange", check);
}

// ---------------------------------------------------------------- account
// /auth/qid.js says who is there: window.qid once, and "qid:change" on every
// change. Signing in through its hidden frame does not load the page again.
function onAccount(act) {
  let last;
  const tell = (me) => { if (me !== last) { last = me; act(me); } };
  document.addEventListener("qid:change", (e) => tell(e.detail));
  window.qid?.then(tell);
}

// A page the server wrote for a guest (a closed door, "Món của tôi") is out of
// date once the visitor turns out to be signed in: load it again, at most once
// in a while, and never while something is being typed.
function setupGuestPage() {
  onAccount((me) => {
    if (!me.signed_in || document.activeElement?.matches("input")) return;
    try {
      if (Date.now() - Number(sessionStorage.getItem("qh_vao")) < 30000) return;
      sessionStorage.setItem("qh_vao", String(Date.now()));
    } catch { return; /* no storage: nothing would stop a loop */ }
    location.reload();
  });
}

// The button in the header: the first letter of the name; the panel has the
// name and the email. CSS shows it with data-qid="in".
function setupAccount(box) {
  onAccount((me) => {
    if (!me.signed_in) return;
    const email = me.email ?? "";
    const name = me.name?.trim() || email;
    const open = box.querySelector("button");
    open.textContent = ([...name][0] ?? "").toLocaleUpperCase("vi");
    open.setAttribute("aria-label", `${box.dataset.label}: ${name}`);
    box.querySelector("[data-me-name]").textContent = name;
    box.querySelector("[data-me-email]").textContent = email === name ? "" : email;
  });
}

// ---------------------------------------------------------------- hearts
// The page is the same for everybody; /auth/qid.js says who is there
// (window.qid) and sets data-qid on <html>, which shows the hearts.
const HEARTS = "/api/mon-yeu-thich";
const PENDING = "qh_tim";

function setupHearts(hearts) {
  const toast = document.querySelector("[data-toast]");
  if (!window.qid || !toast) return;
  let timer = 0;
  const say = (text) => {
    clearTimeout(timer);
    toast.textContent = text;
    timer = setTimeout(() => { toast.textContent = ""; }, 3500);
  };
  const mark = (key, on) => hearts.filter((h) => h.dataset.heart === key)
    .forEach((h) => h.setAttribute("aria-pressed", String(on)));
  // The sign-in page leads back here; the dish waits in this tab, not in the
  // address, so that no link from elsewhere can save one.
  const signIn = (key) => {
    try { sessionStorage.setItem(PENDING, JSON.stringify({ key, at: Date.now() })); } catch { /* private mode */ }
    location.href = `/auth/login?next=${encodeURIComponent(location.pathname + location.search)}`;
  };
  const set = async (key, on) => {
    mark(key, on);
    let status = 0;
    try { status = (await fetch(`${HEARTS}/${key}`, { method: on ? "PUT" : "DELETE" })).status; } catch { /* offline */ }
    if (status === 204) { say(on ? toast.dataset.on : toast.dataset.off); return; }
    mark(key, !on);
    if (status === 401) signIn(key); else say(toast.dataset.fail);
  };
  const load = async () => {
    try {
      const r = await fetch(HEARTS, { cache: "no-store" });
      if (!r.ok) return;
      const kept = new Set((await r.json()).mon);
      hearts.forEach((h) => h.setAttribute("aria-pressed", String(kept.has(h.dataset.heart))));
    } catch { /* offline: the hearts stay empty */ }
  };
  const waiting = () => {
    try {
      const p = JSON.parse(sessionStorage.getItem(PENDING));
      sessionStorage.removeItem(PENDING);
      return p && Date.now() - p.at < 600000 ? p.key : null;
    } catch { return null; }
  };
  let me = { signed_in: false };
  const busy = new Set();
  hearts.forEach((h) => h.addEventListener("click", async () => {
    const dish = h.dataset.heart;
    if (!me.signed_in) { signIn(dish); return; }
    if (busy.has(dish)) return;
    busy.add(dish);
    await set(dish, h.getAttribute("aria-pressed") !== "true");
    busy.delete(dish);
  }));
  // Back from a page where a heart was pressed.
  window.addEventListener("pageshow", (e) => { if (e.persisted && me.signed_in && hearts.length) load(); });
  onAccount(async (now) => {
    me = now;
    const key = waiting();
    if (!me.signed_in) { hearts.forEach((h) => h.setAttribute("aria-pressed", "false")); return; }
    if (hearts.length) await load();
    if (hearts.some((h) => h.dataset.heart === key)) await set(key, true);
  });
}

document.querySelectorAll("[data-vault]").forEach(setupVault);
document.querySelectorAll("form[data-search]").forEach(setupSearch);
setupLook(document.querySelector("[data-theme-switch]"), document.querySelector("[data-text-size]"));
document.querySelectorAll("[data-me]").forEach(setupAccount);
if (document.querySelector("[data-guest-page]")) setupGuestPage();
document.querySelectorAll("[data-food-find]").forEach(setupFoodFind);
ignoreDarkReader();
document.querySelectorAll("button[data-yt]").forEach(setupVideo);
document.querySelectorAll("[data-portions]").forEach(setupPortions);
document.querySelectorAll("a[data-clip]").forEach(setupClip);
document.querySelectorAll("a[data-preview]").forEach(setupPreview);
document.querySelectorAll("a[data-save]").forEach(setupSave);
document.querySelectorAll("button[data-cook]").forEach(setupCooking);
document.querySelectorAll(".steps-block").forEach(setupSteps);
document.querySelectorAll("[data-bmi]").forEach(setupBmi);
document.querySelectorAll("[data-peeks]").forEach(setupPeeks);
setupSexFilters([...document.querySelectorAll("[data-sex-filter]")]);
setupHearts([...document.querySelectorAll("button[data-heart]")]);
