// QHealth page script. Every page works without it; this adds:
// 1. instant search suggestions in the header,
// 2. the theme toggle without a page reload,
// 3. click-to-load YouTube videos (no request to YouTube before a click),
// 4. the BMI result while typing (same bands as the server, read from the page),
// 5. on the home page, a quick look at one age group (remembered on this device only).
// No inline handlers (CSP script-src 'self'); text is set with textContent.

const fold = (s) =>
  s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/đ/g, "d").replace(/Đ/g, "d").toLowerCase();

// ---------------------------------------------------------------- search
function setupSearch(form) {
  const input = form.querySelector("input[data-instant]");
  const box = form.querySelector(".instant");
  if (!input || !box) return;
  let index = null;
  let loading = null;
  let active = -1;

  const load = () => {
    if (index || loading) return loading;
    loading = fetch("/api/search.json", { credentials: "same-origin" })
      .then((r) => (r.ok ? r.json() : []))
      .then((list) => { index = list.map((e) => ({ ...e, t: fold(e.title) })); })
      .catch(() => { index = []; });
    return loading;
  };

  const close = () => { box.hidden = true; active = -1; input.setAttribute("aria-expanded", "false"); };

  const render = () => {
    // Same synonym as the server: the pages say "tiểu đường".
    const q = fold(input.value).trim().replace(/dai thao duong/g, "tieu duong");
    const words = q.split(/[^\p{L}\p{N}]+/u).filter(Boolean);
    box.replaceChildren();
    if (!words.length || !index) { close(); return; }
    const hits = index
      .filter((e) => words.every((w) => e.k.includes(w)))
      .map((e) => ({ e, r: e.t.startsWith(q) ? 0 : words.every((w) => e.t.includes(w)) ? 1 : 2 }))
      .sort((a, b) => a.r - b.r || a.e.title.length - b.e.title.length)
      .slice(0, 8);
    if (!hits.length) {
      const p = document.createElement("p");
      p.className = "none";
      p.textContent = "Không có gợi ý. Nhấn Enter để tìm đầy đủ.";
      box.append(p);
    }
    hits.forEach(({ e }, i) => {
      const a = document.createElement("a");
      a.href = e.url;
      a.setAttribute("role", "option");
      a.id = `sug-${i}`;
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
  input.addEventListener("focus", load, { once: true });
  input.addEventListener("input", () => { (index ? Promise.resolve() : load()).then(render); });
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
function setupTheme(link) {
  link.addEventListener("click", (ev) => {
    ev.preventDefault();
    const root = document.documentElement;
    const current = root.dataset.theme === "auto"
      ? (matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light")
      : root.dataset.theme;
    const next = current === "dark" ? "light" : "dark";
    root.dataset.theme = next;
    document.cookie = `qh_theme=${next}; Path=/; Max-Age=31536000; SameSite=Lax`;
  });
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

// ---------------------------------------------------------------- BMI
// Mirrors crates/qhealth/src/bmi.rs; the bands come from the page, so the
// thresholds live in one place. Numbers never leave the browser here.
function setupBmi(box) {
  const form = box.querySelector("form");
  let bands;
  try { bands = JSON.parse(box.dataset.bands); } catch { return; }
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
  const vn = (v) => (Number.isInteger(v) ? String(v) : v.toFixed(1).replace(".", ","));
  const show = (el, on) => { el.hidden = !on; };

  const update = () => {
    const h = parse(form.cao.value), w = parse(form.nang.value);
    const empty = !form.cao.value.trim() || !form.nang.value.trim();
    let err = "";
    let b = null;
    if (!empty) {
      if (h === null || w === null) err = "Hãy nhập chiều cao (cm) và cân nặng (kg) bằng số.";
      else if (h < 100 || h > 230) err = "Chiều cao cần trong khoảng 100–230 cm.";
      else if (w < 25 || w > 300) err = "Cân nặng cần trong khoảng 25–300 kg.";
      else b = Math.round((w / ((h / 100) ** 2)) * 10) / 10;
    }
    out.error.textContent = err;
    show(out.error, Boolean(err));
    if (b === null) {
      out.value.textContent = "–";
      show(out.band, false);
      out.marker.setAttribute("transform", "translate(-10 0)");
      out.advice.textContent = "Nhập chiều cao và cân nặng để xem kết quả.";
      show(out.waist, false);
      return;
    }
    const band = [...bands].reverse().find((x) => b >= x.from) || bands[0];
    out.value.textContent = vn(b);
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

document.querySelectorAll("form.search").forEach(setupSearch);
document.querySelectorAll("[data-theme-toggle]").forEach(setupTheme);
document.querySelectorAll("button[data-yt]").forEach(setupVideo);
document.querySelectorAll("[data-bmi]").forEach(setupBmi);
document.querySelectorAll("[data-peeks]").forEach(setupPeeks);
setupSexFilters([...document.querySelectorAll("[data-sex-filter]")]);
