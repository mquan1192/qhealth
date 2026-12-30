// QHealth page script. Every page works without it; this adds:
// 1. suggestions while typing in every search box,
// 2. the theme by sunrise and sunset, its switch without a page reload, and no repainting by Dark Reader,
// 3. click-to-load YouTube videos (no request to YouTube before a click),
// 4. the BMI result while typing (same bands as the server, read from the page),
// 5. on the home page, a quick look at one age group (remembered on this device only).
// 6. on the prescriptions, hiding them when the session ends,
// 7. with sign-in set up: the hearts, filled for the person who is signed in.
// Every text comes from the page, in the page's language.
// No inline handlers (CSP script-src 'self'); text is set with textContent.

const base = document.documentElement.dataset.base || "";

// ---------------------------------------------------------------- search
// The server ranks (one set of rules); this only asks and draws.
function setupSearch(form) {
  const input = form.querySelector("input[data-instant]");
  const box = form.querySelector(".instant");
  if (!input || !box) return;
  let active = -1;
  let timer = 0;
  let ask = null;

  const close = () => { box.hidden = true; active = -1; input.setAttribute("aria-expanded", "false"); };

  const lookup = async () => {
    ask?.abort();
    const q = input.value.trim();
    if (q.length < 2) { close(); return; }
    ask = new AbortController();
    try {
      const r = await fetch(`${base}/api/goi-y?q=${encodeURIComponent(q)}`, { credentials: "same-origin", signal: ask.signal });
      if (r.ok) render(await r.json());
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
    input.setAttribute("aria-activedescendant", items[active].id);
  };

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
  document.addEventListener("click", (ev) => { if (!form.contains(ev.target)) close(); });
}

// ---------------------------------------------------------------- theme
// Three places: auto, light, dark. On auto the page is light by day and dark by
// night: the server sends the right theme and today's sunrise and sunset
// (data-sun: minutes of the day in Vietnam, sun.rs), and this changes it on
// time while the page stays open. Light and dark stay until changed.
function setupTheme(form) {
  const root = document.documentElement;
  const [rise, set] = root.dataset.sun.split(",").map((m) => Number(m) * 60);
  const DAY = 86400;
  const clock = () => (Date.now() / 1000 + 7 * 3600) % DAY;
  const bySun = () => { const t = clock(); return t >= rise && t < set ? "light" : "dark"; };
  const untilChange = () => { const t = clock(); return Math.ceil([rise, set, rise + DAY].find((at) => at > t) - t); };
  const saved = () => document.cookie.match(/(?:^|; )qh_giao_dien=(light|dark)(?:;|$)/)?.[1] ?? "auto";
  let timer = 0;
  const show = (choice) => {
    const theme = choice === "auto" ? bySun() : choice;
    root.dataset.theme = theme;
    // Same values as `color_scheme` in crates/qhealth/src/pages.rs.
    document.querySelector('meta[name="color-scheme"]').content = `only ${theme}`;
    form.dataset.choice = choice;
    form.querySelectorAll("button").forEach((b) => b.setAttribute("aria-pressed", String(b.value === choice)));
    clearTimeout(timer);
    if (choice === "auto") timer = setTimeout(refresh, untilChange() * 1000);
  };
  const refresh = () => show(saved());
  form.addEventListener("submit", (ev) => {
    const choice = ev.submitter?.value;
    if (!choice) return;
    ev.preventDefault();
    const [value, age] = choice === "auto" ? ["", 0] : [choice, 31536000];
    document.cookie = `qh_giao_dien=${value}; Path=/; Max-Age=${age}; SameSite=Lax`;
    show(choice);
  });
  // A timer sleeps with the device; another tab may have used the switch.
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

function setupPortions(box) {
  const made = Number(box.dataset.portions);
  const bar = box.querySelector(".portions");
  if (!bar || !(made > 0)) return;
  const count = bar.querySelector("[data-count]");
  const scaled = box.querySelector("[data-scaled]");
  const format = new Intl.NumberFormat({ vi: "vi-VN", en: "en-US", ja: "ja-JP" }[box.dataset.lang], { maximumFractionDigits: 2 });
  let portions = made;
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
  };
  bar.addEventListener("click", (e) => {
    const b = e.target.closest("button");
    if (!b) return;
    portions += Number(b.dataset.step);
    show();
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
      out.marker.setAttribute("transform", "translate(-10 0)");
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
// The server ends the session after some idle minutes; the page must not keep
// showing the prescriptions on an unattended screen. A timer may sleep with
// the device, so the clock is also read when the page comes back.
function setupVault(box) {
  const idle = Number(box.dataset.idle) * 1000, max = Number(box.dataset.max) * 1000;
  const form = box.querySelector("[data-vault-lock]");
  if (!(idle > 0) || !(max > 0) || !form) return;
  const opened = Date.now();
  let last = opened;
  let done = false;
  const check = () => {
    const now = Date.now();
    if (done || (now - last < idle && now - opened < max)) return false;
    done = true;
    clearInterval(timer);
    box.querySelectorAll(".member").forEach((el) => el.remove());
    form.requestSubmit();
    return true;
  };
  // Look before counting the touch: the first touch after a sleep is late.
  const touch = () => { if (!check()) last = Date.now(); };
  const timer = setInterval(check, 5000);
  ["pointerdown", "keydown", "scroll"].forEach((ev) => window.addEventListener(ev, touch, { passive: true }));
  ["pageshow", "focus"].forEach((ev) => window.addEventListener(ev, check));
  document.addEventListener("visibilitychange", check);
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
  window.qid.then(async (me) => {
    const key = waiting();
    const busy = new Set();
    hearts.forEach((h) => h.addEventListener("click", async () => {
      const dish = h.dataset.heart;
      if (!me.signed_in) { signIn(dish); return; }
      if (busy.has(dish)) return;
      busy.add(dish);
      await set(dish, h.getAttribute("aria-pressed") !== "true");
      busy.delete(dish);
    }));
    if (!me.signed_in) return;
    if (hearts.length) await load();
    if (hearts.some((h) => h.dataset.heart === key)) await set(key, true);
    // Back from a page where a heart was pressed.
    window.addEventListener("pageshow", (e) => { if (e.persisted && hearts.length) load(); });
  });
}

document.querySelectorAll("[data-vault]").forEach(setupVault);
document.querySelectorAll("form[data-search]").forEach(setupSearch);
document.querySelectorAll("[data-theme-switch]").forEach(setupTheme);
ignoreDarkReader();
document.querySelectorAll("button[data-yt]").forEach(setupVideo);
document.querySelectorAll("[data-portions]").forEach(setupPortions);
document.querySelectorAll("a[data-clip]").forEach(setupClip);
document.querySelectorAll("a[data-preview]").forEach(setupPreview);
document.querySelectorAll("[data-bmi]").forEach(setupBmi);
document.querySelectorAll("[data-peeks]").forEach(setupPeeks);
setupSexFilters([...document.querySelectorAll("[data-sex-filter]")]);
setupHearts([...document.querySelectorAll("button[data-heart]")]);
