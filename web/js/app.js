// QHealth page script. Every page works without it; this adds:
// 1. instant search suggestions in the header,
// 2. the theme toggle without a page reload,
// 3. click-to-load YouTube videos (no request to YouTube before a click).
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
    const q = fold(input.value).trim();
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

document.querySelectorAll("form.search").forEach(setupSearch);
document.querySelectorAll("[data-theme-toggle]").forEach(setupTheme);
document.querySelectorAll("button[data-yt]").forEach(setupVideo);
