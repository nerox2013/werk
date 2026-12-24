import { api, listenEvent, windowControls } from "./bridge.js";

const $ = (s) => document.querySelector(s);

const MODULE_META = {
  drivr: { title: "DRIVR", ctx: "Drivr · Pilotes & Périphériques" },
  apps: { title: "APPS", ctx: "Apps · Gestionnaire winget" },
  cleaner: { title: "CLEAN", ctx: "Clean · Stockage & Nettoyage" },
  startup: { title: "BOOT", ctx: "Boot · Démarrage & Services" },
  network: { title: "RÉSEAU", ctx: "Réseau · DNS, Ports & Latence" },
  audit: { title: "JOURNAL", ctx: "Journal · Audit & Diagnostic" },
};

const state = {
  module: "drivr",
  filter: "ALL",
  search: "",
  sort: { key: null, dir: "asc" },
  selectedId: null,
  flashId: null,
  loading: false,
  lastScan: "—",
  sysInfo: { is_admin: false, os_mode: "linux-simulation", version: "0.3.0" },
  drivr: null,
  apps: null,
  cleaner: null,
  cleanSelected: new Set(["temp-user", "browser-cache", "gpu-shaders", "wu-cache", "recycle-bin"]),
  startup: null,
  network: null,
  audit: [],
  geminiCache: new Map(),
  settings: {
    apiKey: localStorage.getItem("werk.apiKey") || "",
    model: localStorage.getItem("werk.model") || "gemini-2.5-flash",
    backupDir: localStorage.getItem("werk.backupDir") || "C:\\WerkBackups\\drivers",
    devDirs: localStorage.getItem("werk.devDirs") || "C:\\Projects",
  },
};

function getDevDirsArray() {
  return state.settings.devDirs
    .split(";")
    .map((s) => s.trim())
    .filter(Boolean);
}

// --- Toast stack ---
function toast(message) {
  const stack = $("#toastStack");
  const el = document.createElement("div");
  el.className = "toast";
  el.textContent = message;
  stack.appendChild(el);
  setTimeout(() => el.remove(), 3200);
}

// --- 2px Scan Progress Bar ---
function animateScanBar(workPromise) {
  const fill = $("#scanFill");
  fill.style.transition = "width 140ms var(--ease)";
  fill.style.width = "35%";
  const t = setTimeout(() => { fill.style.width = "75%"; }, 70);
  return Promise.resolve(workPromise).finally(() => {
    clearTimeout(t);
    fill.style.width = "100%";
    setTimeout(() => {
      fill.style.transition = "none";
      fill.style.width = "0%";
    }, 150);
  });
}

function statusDotClass(status) {
  switch (status) {
    case "OK": return "dot-ok";
    case "UPDATE": return "dot-update";
    case "OLD": return "dot-old";
    case "ERROR": return "dot-error";
    default: return "dot-muted";
  }
}

function statusLabel(status, problemCode) {
  if (status === "ERROR" && problemCode) return `Erreur (Code ${problemCode})`;
  if (status === "UPDATE") return "MAJ dispo";
  if (status === "OLD") return "Ancien";
  if (status === "OK") return "OK";
  return status;
}

function renderSkeletonRows(cols = 5) {
  const body = $("#tableBody");
  body.innerHTML = Array.from({ length: 6 }, () => `
    <tr>${Array.from({ length: cols }, (_, i) => `<td><div class="skel-bar" style="width:${i === 0 ? 78 : 56}%"></div></td>`).join("")}</tr>
  `).join("");
}

function renderPrivilegeUI() {
  const admin = Boolean(state.sysInfo?.is_admin);
  const pill = $("#btnPrivilege");
  pill.textContent = admin ? "ADMIN" : "USER";
  pill.classList.toggle("is-admin", admin);
  $("#subnavPriv").textContent = admin ? "ADMIN" : "USER";
}

// --- Load module data ---
async function loadModule(mod, silent = false) {
  if (!silent) {
    state.loading = true;
    renderSkeletonRows(mod === "cleaner" ? 6 : 5);
  }
  const task = (async () => {
    if (mod === "drivr") state.drivr = await api.drivrScan();
    if (mod === "apps") state.apps = await api.appsList();
    if (mod === "cleaner") state.cleaner = await api.cleanerScan(getDevDirsArray());
    if (mod === "startup") state.startup = await api.startupList();
    if (mod === "network") state.network = await api.networkStatus();
    if (mod === "audit") {
      const raw = await api.auditList();
      state.audit = raw.map((e, i) => ({ ...e, id: e.id || `audit-${i}-${e.timestamp}` }));
    }
    state.lastScan = new Date().toLocaleTimeString("fr-FR", { hour: "2-digit", minute: "2-digit", second: "2-digit" });
  })();
  await (silent ? task : animateScanBar(task));
  state.loading = false;
  renderAll();
}

function switchModule(mod) {
  state.module = mod;
  state.filter = "ALL";
  state.search = "";
  state.sort = { key: null, dir: "asc" };
  state.selectedId = null;
  $("#globalSearch").value = "";
  $("#titlebarCtx").textContent = MODULE_META[mod]?.ctx || mod;
  document.querySelectorAll(".rail-item[data-module]").forEach((b) => {
    b.classList.toggle("active", b.dataset.module === mod);
  });
  loadModule(mod);
}

// --- Render All ---
function renderAll() {
  renderPrivilegeUI();
  $("#lastScanTime").textContent = `Scan ${state.lastScan}`;
  renderSubnav();
  renderTopbarAndContext();
  renderTable();
  renderSelectionBar();
  renderInspector();
}

function renderSubnav() {
  $("#subnavTitle").textContent = MODULE_META[state.module]?.title || state.module.toUpperCase();
  const currentData = state[state.module];
  $("#modeTag").textContent = currentData?.mode === "windows-native" || state.sysInfo.os_mode === "windows-native" ? "WIN" : "SIM";

  const body = $("#subnavBody");
  let groups = [];

  if (state.module === "drivr" && state.drivr) {
    const devs = state.drivr.devices;
    const cats = [...new Set(devs.map((d) => d.category))];
    groups = [
      {
        label: "Statuts",
        items: [
          { id: "ALL", text: "Tous", count: devs.length },
          { id: "ST:ERROR", text: "Erreurs", dot: "dot-error", count: state.drivr.error_count },
          { id: "ST:UPDATE", text: "MAJ dispo", dot: "dot-update", count: state.drivr.update_count },
          { id: "ST:OLD", text: "Anciens (>3a)", dot: "dot-old", count: state.drivr.old_count },
          { id: "ST:OK", text: "À jour", dot: "dot-ok", count: state.drivr.ok_count },
        ],
      },
      {
        label: "Catégories",
        items: cats.map((c) => ({ id: `CAT:${c}`, text: c, count: devs.filter((d) => d.category === c).length })),
      },
    ];
  } else if (state.module === "apps" && state.apps) {
    const apps = state.apps.apps;
    const cats = [...new Set(apps.map((a) => a.category))];
    groups = [
      {
        label: "Paquets winget",
        items: [
          { id: "ALL", text: "Toutes", count: apps.length },
          { id: "ST:UPDATE", text: "MAJ dispo", dot: "dot-update", count: state.apps.updates_count },
          { id: "ST:OK", text: "À jour", dot: "dot-ok", count: apps.length - state.apps.updates_count },
        ],
      },
      {
        label: "Catégories",
        items: cats.map((c) => ({ id: `CAT:${c}`, text: c, count: apps.filter((a) => a.category === c).length })),
      },
    ];
  } else if (state.module === "cleaner" && state.cleaner) {
    const tg = state.cleaner.targets;
    const cats = [...new Set(tg.map((t) => t.category))];
    groups = [
      {
        label: "Zones sûres",
        items: [
          { id: "ALL", text: "Toutes les zones", count: tg.length },
          { id: "SAFE:Sûr", text: "Nettoyage sûr", dot: "dot-ok", count: tg.filter((t) => t.safe_level === "Sûr").length },
          { id: "SAFE:Vérifier", text: "À vérifier", dot: "dot-old", count: tg.filter((t) => t.safe_level !== "Sûr").length },
        ],
      },
      {
        label: "Catégories",
        items: cats.map((c) => ({ id: `CAT:${c}`, text: c, count: tg.filter((t) => t.category === c).length })),
      },
    ];
  } else if (state.module === "startup" && state.startup) {
    const entries = state.startup.entries;
    groups = [
      {
        label: "Démarrage & SCM",
        items: [
          { id: "ALL", text: "Tous", count: entries.length },
          { id: "KIND:Démarrage", text: "Démarrage", count: entries.filter((e) => e.kind === "Démarrage").length },
          { id: "KIND:Service", text: "Services", count: entries.filter((e) => e.kind === "Service").length },
        ],
      },
      {
        label: "État",
        items: [
          { id: "EN:true", text: "Actifs", dot: "dot-ok", count: entries.filter((e) => e.enabled).length },
          { id: "EN:false", text: "Désactivés", dot: "dot-muted", count: entries.filter((e) => !e.enabled).length },
        ],
      },
    ];
  } else if (state.module === "network" && state.network) {
    const ports = state.network.ports;
    groups = [
      {
        label: "Ports locaux",
        items: [
          { id: "ALL", text: "Tous les ports", count: ports.length },
          { id: "PROTO:TCP", text: "TCP", count: ports.filter((p) => p.protocol === "TCP").length },
          { id: "PROTO:UDP", text: "UDP", count: ports.filter((p) => p.protocol === "UDP").length },
          { id: "EXPOSED:0.0.0.0", text: "Exposés 0.0.0.0", dot: "dot-old", count: ports.filter((p) => p.local_address === "0.0.0.0").length },
        ],
      },
    ];
  } else if (state.module === "audit") {
    const mods = [...new Set(state.audit.map((a) => a.module))];
    groups = [
      {
        label: "Historique local",
        items: [
          { id: "ALL", text: "Toutes opérations", count: state.audit.length },
          ...mods.map((m) => ({ id: `MOD:${m}`, text: m.toUpperCase(), count: state.audit.filter((a) => a.module === m).length })),
        ],
      },
    ];
  }

  body.innerHTML = groups
    .map(
      (g) => `
      <div>
        <div class="subnav-group-label">${g.label}</div>
        ${g.items
          .map(
            (it) => `
          <button class="subnav-btn ${state.filter === it.id ? "active" : ""}" data-filter="${it.id}">
            <span class="label-left">
              ${it.dot ? `<span class="dot ${it.dot}"></span>` : ""}
              <span>${it.text}</span>
            </span>
            <span class="subnav-count">${it.count}</span>
          </button>`
          )
          .join("")}
      </div>`
    )
    .join("");

  body.querySelectorAll(".subnav-btn").forEach((b) => {
    b.addEventListener("click", () => {
      state.filter = b.dataset.filter;
      renderAll();
    });
  });
}

function wireInlineConfirm(btn, confirmLabel, onConfirm) {
  if (!btn) return;
  let armed = false;
  let timer = null;
  const origText = btn.textContent;
  btn.addEventListener("click", async () => {
    if (!armed) {
      armed = true;
      btn.textContent = confirmLabel;
      btn.classList.add("confirming");
      toast(`${confirmLabel} (cliquez à nouveau sous 5s)`);
      timer = setTimeout(() => {
        armed = false;
        btn.textContent = origText;
        btn.classList.remove("confirming");
      }, 5000);
      return;
    }
    clearTimeout(timer);
    armed = false;
    btn.classList.remove("confirming");
    await onConfirm();
  });
}

function renderTopbarAndContext() {
  const actions = $("#topbarActions");
  const ctx = $("#contextBar");
  ctx.className = "context-bar";
  ctx.innerHTML = "";

  if (state.module === "drivr") {
    const simBtn = state.drivr?.mode !== "windows-native"
      ? `<button class="btn" id="btnSimUsb">${state.drivr?.usb_simulated ? "Retirer USB" : "Simuler USB"}</button>`
      : "";
    actions.innerHTML = `${simBtn}<button class="btn btn-primary" id="btnPrimary">Rescanner</button>`;
    $("#btnSimUsb")?.addEventListener("click", async () => { await api.drivrSimulateUsb(); });
    $("#btnPrimary").addEventListener("click", () => loadModule("drivr"));
  } else if (state.module === "apps") {
    const updCount = state.apps?.updates_count || 0;
    actions.innerHTML = `
      <button class="btn" id="btnRefreshApps">Actualiser</button>
      <button class="btn btn-primary" id="btnUpgradeAll" ${updCount === 0 ? "disabled" : ""}>Tout mettre à jour (${updCount})</button>`;
    $("#btnRefreshApps").addEventListener("click", () => loadModule("apps"));
    $("#btnUpgradeAll").addEventListener("click", async () => {
      const msg = await animateScanBar(api.appsUpgradeAll());
      toast(msg);
      await loadModule("apps", true);
    });
  } else if (state.module === "cleaner") {
    const targets = state.cleaner?.targets || [];
    const selBytes = targets.filter((t) => state.cleanSelected.has(t.id)).reduce((s, t) => s + t.size_bytes, 0);
    const selGb = (selBytes / 1073741824).toFixed(2);
    actions.innerHTML = `
      <button class="btn" id="btnRescanClean">Réanalyser</button>
      <button class="btn btn-primary" id="btnRunClean" ${selBytes === 0 ? "disabled" : ""}>Nettoyer (${selGb} Go)</button>`;
    ctx.className = "context-bar visible";
    ctx.innerHTML = `
      <div class="mono" style="font-size:12px;">Récupérable total : <strong>${(state.cleaner?.total_gb ?? 0).toFixed(2)} Go</strong> · Sélectionné : <strong style="color:var(--accent)">${selGb} Go</strong></div>
      <div class="mono" style="font-size:11px;color:var(--text-secondary)">${(state.cleaner?.total_files ?? 0).toLocaleString("fr-FR")} fichiers analysés</div>`;
    $("#btnRescanClean").addEventListener("click", () => loadModule("cleaner"));
    wireInlineConfirm($("#btnRunClean"), `Confirmer (${selGb} Go) ?`, async () => {
      const ids = [...state.cleanSelected].filter((id) => targets.some((t) => t.id === id && t.size_bytes > 0));
      if (!ids.length) return;
      const res = await animateScanBar(api.cleanerExecute(ids, getDevDirsArray()));
      toast(res.message);
      await loadModule("cleaner", true);
    });
  } else if (state.module === "startup") {
    actions.innerHTML = `<button class="btn btn-primary" id="btnRefreshBoot">Actualiser</button>`;
    $("#btnRefreshBoot").addEventListener("click", () => loadModule("startup"));
  } else if (state.module === "network") {
    actions.innerHTML = `<button class="btn btn-primary" id="btnLatency">Tester la latence</button>`;
    $("#btnLatency").addEventListener("click", async () => {
      const samples = await animateScanBar(api.networkLatency());
      if (state.network) state.network.latencies = samples;
      toast("Test de latence mis à jour");
      renderTopbarAndContext();
    });
    if (state.network) {
      const p = state.network.active_dns_profile;
      ctx.className = "context-bar visible";
      ctx.innerHTML = `
        <div class="dns-group">
          <span class="mono" style="font-size:11px;color:var(--text-secondary);margin-right:4px;">DNS :</span>
          <button class="dns-chip ${p === "cloudflare" ? "active" : ""}" data-dns="cloudflare">Cloudflare 1.1.1.1</button>
          <button class="dns-chip ${p === "quad9" ? "active" : ""}" data-dns="quad9">Quad9 9.9.9.9</button>
          <button class="dns-chip ${p === "auto" ? "active" : ""}" data-dns="auto">Auto (DHCP)</button>
        </div>
        <div class="latency-strip">
          ${state.network.latencies.map((l) => `<span>${l.target} <span class="latency-val">${l.latency_ms != null ? `${l.latency_ms} ms` : "—"}</span></span>`).join("")}
        </div>`;
      ctx.querySelectorAll(".dns-chip").forEach((c) => {
        c.addEventListener("click", async () => {
          const msg = await api.networkSwitchDns(c.dataset.dns);
          toast(msg);
          await loadModule("network", true);
        });
      });
    }
  } else if (state.module === "audit") {
    actions.innerHTML = `
      <button class="btn" id="btnClearAudit">Effacer journal</button>
      <button class="btn btn-primary" id="btnExportDiag">Copier rapport diagnostic</button>`;
    wireInlineConfirm($("#btnClearAudit"), "Confirmer effacement ?", async () => {
      const msg = await api.auditClear();
      toast(msg);
      await loadModule("audit", true);
    });
    $("#btnExportDiag").addEventListener("click", async () => {
      const md = await api.diagnosticExport();
      navigator.clipboard?.writeText(md).catch(() => {});
      toast("Rapport diagnostic Markdown copié");
    });
  }
}

function getFilteredItems() {
  const q = state.search.trim().toLowerCase();
  const f = state.filter;
  let items = [];

  if (state.module === "drivr") {
    items = (state.drivr?.devices || []).filter((d) => {
      if (f.startsWith("ST:") && d.status !== f.slice(3)) return false;
      if (f.startsWith("CAT:") && d.category !== f.slice(4)) return false;
      if (!q) return true;
      return `${d.name} ${d.vendor} ${d.category} ${d.hardware_id} ${d.version}`.toLowerCase().includes(q);
    });
  } else if (state.module === "apps") {
    items = (state.apps?.apps || []).filter((a) => {
      if (f.startsWith("ST:") && a.status !== f.slice(3)) return false;
      if (f.startsWith("CAT:") && a.category !== f.slice(4)) return false;
      if (!q) return true;
      return `${a.name} ${a.id} ${a.publisher} ${a.category}`.toLowerCase().includes(q);
    });
  } else if (state.module === "cleaner") {
    items = (state.cleaner?.targets || []).filter((t) => {
      if (f.startsWith("SAFE:") && t.safe_level !== f.slice(5)) return false;
      if (f.startsWith("CAT:") && t.category !== f.slice(4)) return false;
      if (!q) return true;
      return `${t.name} ${t.category} ${t.path}`.toLowerCase().includes(q);
    });
  } else if (state.module === "startup") {
    items = (state.startup?.entries || []).filter((e) => {
      if (f.startsWith("KIND:") && e.kind !== f.slice(5)) return false;
      if (f.startsWith("EN:") && String(e.enabled) !== f.slice(3)) return false;
      if (!q) return true;
      return `${e.name} ${e.publisher} ${e.command} ${e.kind}`.toLowerCase().includes(q);
    });
  } else if (state.module === "network") {
    items = (state.network?.ports || []).filter((p) => {
      if (f.startsWith("PROTO:") && p.protocol !== f.slice(6)) return false;
      if (f.startsWith("EXPOSED:") && p.local_address !== f.slice(8)) return false;
      if (!q) return true;
      return `${p.port} ${p.process_name} ${p.local_address} ${p.protocol}`.toLowerCase().includes(q);
    });
  } else if (state.module === "audit") {
    items = state.audit.filter((e) => {
      if (f.startsWith("MOD:") && e.module !== f.slice(4)) return false;
      if (!q) return true;
      return `${e.module} ${e.action} ${e.target} ${e.detail}`.toLowerCase().includes(q);
    });
  }

  if (state.sort.key) {
    const k = state.sort.key;
    const mul = state.sort.dir === "asc" ? 1 : -1;
    items = [...items].sort((a, b) => {
      const va = a[k] ?? "";
      const vb = b[k] ?? "";
      if (typeof va === "number" && typeof vb === "number") return (va - vb) * mul;
      return String(va).localeCompare(String(vb), "fr") * mul;
    });
  }
  return items;
}

function thSort(label, key, width) {
  const active = state.sort.key === key;
  const arrow = active ? `<span class="sort-arrow">${state.sort.dir === "asc" ? "↑" : "↓"}</span>` : "";
  return `<th class="sortable" data-sort="${key}" style="width:${width}">${label}${arrow}</th>`;
}

function renderVersionCell(curr, avail) {
  if (!avail) return `<span class="cell-mono">${curr}</span>`;
  return `<span class="cell-mono">${curr}<span class="ver-arrow">→</span><span class="ver-target">${avail}</span></span>`;
}

function renderTable() {
  if (state.loading) return;
  const items = getFilteredItems();
  if (!items.some((x) => x.id === state.selectedId)) {
    state.selectedId = items[0]?.id ?? null;
  }

  const head = $("#tableHead");
  const body = $("#tableBody");

  if (state.module === "drivr") {
    head.innerHTML = `<tr>${thSort("Périphérique", "name", "31%")}${thSort("Catégorie", "category", "11%")}${thSort("Version", "version", "29%")}${thSort("Âge", "age_years", "9%")}${thSort("Statut", "status", "20%")}</tr>`;
    body.innerHTML = items.length
      ? items.map((d) => `
        <tr data-id="${d.id}" class="${d.id === state.selectedId ? "selected" : ""} ${d.id === state.flashId ? "hotplug-flash" : ""}">
          <td><div class="cell-primary">${d.name}</div><div class="cell-sub">${d.vendor}</div></td>
          <td class="cell-muted">${d.category}</td>
          <td>${renderVersionCell(d.version, d.available_version)}</td>
          <td class="cell-mono cell-muted">${d.date !== "—" ? `${d.age_years.toFixed(1)} a` : "—"}</td>
          <td><span class="status-cell"><span class="dot ${statusDotClass(d.status)}"></span>${statusLabel(d.status, d.problem_code)}</span></td>
        </tr>`).join("")
      : `<tr><td colspan="5" class="empty-state">Aucun périphérique correspondant.</td></tr>`;
  } else if (state.module === "apps") {
    head.innerHTML = `<tr>${thSort("Application", "name", "32%")}${thSort("Catégorie", "category", "17%")}${thSort("Version", "version", "25%")}${thSort("Taille", "size_mb", "11%")}${thSort("Statut", "status", "15%")}</tr>`;
    body.innerHTML = items.length
      ? items.map((a) => `
        <tr data-id="${a.id}" class="${a.id === state.selectedId ? "selected" : ""}">
          <td><div class="cell-primary">${a.name}</div><div class="cell-sub mono">${a.id}</div></td>
          <td class="cell-muted">${a.category}</td>
          <td>${renderVersionCell(a.version, a.available_version)}</td>
          <td class="cell-mono cell-muted">${a.size_mb ? `${a.size_mb} Mo` : "—"}</td>
          <td><span class="status-cell"><span class="dot ${statusDotClass(a.status)}"></span>${statusLabel(a.status)}</span></td>
        </tr>`).join("")
      : `<tr><td colspan="5" class="empty-state">Aucune application trouvée.</td></tr>`;
  } else if (state.module === "cleaner") {
    const maxBytes = Math.max(...(state.cleaner?.targets || []).map((t) => t.size_bytes), 1);
    head.innerHTML = `<tr><th class="checkbox-cell"></th>${thSort("Zone", "name", "36%")}${thSort("Catégorie", "category", "17%")}${thSort("Fichiers", "file_count", "14%")}${thSort("Taille", "size_bytes", "17%")}${thSort("Sûreté", "safe_level", "16%")}</tr>`;
    body.innerHTML = items.length
      ? items.map((t) => {
          const pct = Math.round((t.size_bytes / maxBytes) * 100);
          return `
        <tr data-id="${t.id}" class="${t.id === state.selectedId ? "selected" : ""}">
          <td class="checkbox-cell"><input type="checkbox" class="chk" data-chk="${t.id}" ${state.cleanSelected.has(t.id) ? "checked" : ""} /></td>
          <td><div class="cell-primary">${t.name}</div><div class="cell-sub mono">${t.path}</div></td>
          <td class="cell-muted">${t.category}</td>
          <td class="cell-mono cell-muted">${t.file_count.toLocaleString("fr-FR")}</td>
          <td><div class="cell-mono">${t.size_gb.toFixed(2)} Go</div><div class="prop-track"><div class="prop-fill" style="width:${pct}%"></div></div></td>
          <td><span class="status-cell"><span class="dot ${t.safe_level === "Sûr" ? "dot-ok" : "dot-old"}"></span>${t.safe_level}</span></td>
        </tr>`;
        }).join("")
      : `<tr><td colspan="6" class="empty-state">Aucune zone analysée.</td></tr>`;
  } else if (state.module === "startup") {
    head.innerHTML = `<tr>${thSort("Élément", "name", "36%")}${thSort("Type", "kind", "15%")}${thSort("Impact", "impact", "15%")}${thSort("État", "enabled", "17%")}${thSort("Risque coupure", "safe_to_disable", "17%")}</tr>`;
    body.innerHTML = items.length
      ? items.map((e) => `
        <tr data-id="${e.id}" class="${e.id === state.selectedId ? "selected" : ""}">
          <td><div class="cell-primary">${e.name}</div><div class="cell-sub">${e.publisher}</div></td>
          <td class="cell-muted">${e.kind}</td>
          <td class="cell-mono">${e.impact}</td>
          <td><span class="status-cell"><span class="dot ${e.enabled ? "dot-ok" : "dot-muted"}"></span>${e.enabled ? "Actif" : "Désactivé"}</span></td>
          <td class="cell-muted">${e.safe_to_disable ? "Faible" : "Prudence"}</td>
        </tr>`).join("")
      : `<tr><td colspan="5" class="empty-state">Aucune entrée trouvée.</td></tr>`;
  } else if (state.module === "network") {
    head.innerHTML = `<tr>${thSort("Port", "port", "14%")}${thSort("Proto", "protocol", "12%")}${thSort("Adresse", "local_address", "20%")}${thSort("Processus", "process_name", "36%")}${thSort("PID", "pid", "18%")}</tr>`;
    body.innerHTML = items.length
      ? items.map((p) => `
        <tr data-id="${p.id}" class="${p.id === state.selectedId ? "selected" : ""}">
          <td class="cell-mono cell-primary">${p.port}</td>
          <td class="cell-mono cell-muted">${p.protocol}</td>
          <td class="cell-mono">${p.local_address}</td>
          <td class="cell-primary">${p.process_name}</td>
          <td class="cell-mono cell-muted">${p.pid}</td>
        </tr>`).join("")
      : `<tr><td colspan="5" class="empty-state">Aucun port ouvert correspondant.</td></tr>`;
  } else if (state.module === "audit") {
    head.innerHTML = `<tr>${thSort("Horodatage", "timestamp", "20%")}${thSort("Module", "module", "10%")}${thSort("Action", "action", "14%")}${thSort("Cible", "target", "18%")}${thSort("Détail", "detail", "38%")}</tr>`;
    body.innerHTML = items.length
      ? items.map((e) => `
        <tr data-id="${e.id}" class="${e.id === state.selectedId ? "selected" : ""}">
          <td class="cell-mono cell-muted">${e.timestamp}</td>
          <td class="cell-mono">${e.module.toUpperCase()}</td>
          <td class="cell-mono cell-primary">${e.action}</td>
          <td class="cell-mono">${e.target}</td>
          <td class="cell-muted">${e.detail}</td>
        </tr>`).join("")
      : `<tr><td colspan="5" class="empty-state">Aucune opération enregistrée.</td></tr>`;
  }

  head.querySelectorAll("th.sortable").forEach((th) => {
    th.addEventListener("click", () => {
      const k = th.dataset.sort;
      if (state.sort.key === k) state.sort.dir = state.sort.dir === "asc" ? "desc" : "asc";
      else { state.sort.key = k; state.sort.dir = "asc"; }
      renderTable();
      renderInspector();
    });
  });

  body.querySelectorAll("tr[data-id]").forEach((row) => {
    row.addEventListener("click", (ev) => {
      if (ev.target.matches("input.chk")) return;
      state.selectedId = row.dataset.id;
      state.flashId = null;
      renderTable();
      renderInspector();
    });
  });

  body.querySelectorAll("input.chk").forEach((chk) => {
    chk.addEventListener("change", () => {
      const id = chk.dataset.chk;
      if (chk.checked) state.cleanSelected.add(id);
      else state.cleanSelected.delete(id);
      renderTopbarAndContext();
      renderSelectionBar();
    });
  });
}

function renderSelectionBar() {
  const bar = $("#selectionBar");
  if (state.module !== "cleaner" || state.cleanSelected.size === 0) {
    bar.hidden = true;
    return;
  }
  const targets = state.cleaner?.targets || [];
  const count = targets.filter((t) => state.cleanSelected.has(t.id)).length;
  const gb = (targets.filter((t) => state.cleanSelected.has(t.id)).reduce((s, t) => s + t.size_bytes, 0) / 1073741824).toFixed(2);
  bar.hidden = false;
  bar.innerHTML = `
    <span>${count} zone(s) sélectionnée(s) · <strong style="color:var(--text-primary)">${gb} Go</strong></span>
    <button class="copy-btn" id="btnUncheckAll">Tout décocher</button>`;
  $("#btnUncheckAll").addEventListener("click", () => {
    state.cleanSelected.clear();
    renderAll();
  });
}

function getSelectedItem() {
  const list = getFilteredItems();
  return list.find((x) => x.id === state.selectedId) || list[0] || null;
}

function renderInspector() {
  const item = getSelectedItem();
  const container = $("#inspectorContent");
  if (!item) {
    $("#inspectorTag").textContent = "—";
    container.innerHTML = `<div class="empty-state">Sélectionnez un élément dans la liste.</div>`;
    return;
  }

  $("#inspectorTag").textContent = item.id;
  container.style.animation = "none";
  void container.offsetWidth;
  container.style.animation = "";

  let title = item.name || item.action || `Port ${item.port}`;
  let subtitle = "";
  let kvs = [];
  let techLabel = "Identifiant technique";
  let techValue = item.id;
  let actionsHtml = "";
  let contextForGemini = "";

  if (state.module === "drivr") {
    subtitle = `${item.vendor} · ${item.category}`;
    kvs = [
      ["Statut", statusLabel(item.status, item.problem_code)],
      ["Version", item.version],
      ["Disponible", item.available_version || "À jour"],
      ["Date / Âge", `${item.date} (${item.age_years.toFixed(1)} a)`],
      ["Signature", item.signer],
      ["Fichier INF", item.inf_name],
      ["Emplacement", item.bus_location],
    ];
    techLabel = "Hardware ID";
    techValue = item.hardware_id;
    contextForGemini = `Statut=${item.status} Code=${item.problem_code ?? 0} Version=${item.version} HWID=${item.hardware_id} Notes=${item.notes}`;
    const canUpdate = item.status !== "OK";
    actionsHtml = `
      <button class="btn btn-primary" id="actDrivrUpdate" ${canUpdate ? "" : "disabled"}>
        ${item.status === "ERROR" ? "Installer pilote (backup .inf)" : "Mettre à jour (backup .inf)"}
      </button>
      ${item.backup_path ? `<button class="btn" id="actDrivrRollback">Restaurer version précédente (.inf)</button>` : ""}`;
  } else if (state.module === "apps") {
    subtitle = `${item.publisher} · ${item.category}`;
    kvs = [
      ["Statut", statusLabel(item.status)],
      ["Installée", item.version],
      ["Disponible", item.available_version || "À jour"],
      ["Source", item.source],
      ["Taille", `${item.size_mb} Mo`],
    ];
    techLabel = "Chemin d'installation";
    techValue = item.install_path;
    contextForGemini = `App=${item.id} Version=${item.version} Avail=${item.available_version || "none"}`;
    actionsHtml = `
      <button class="btn btn-primary" id="actAppUpgrade" ${item.status === "UPDATE" ? "" : "disabled"}>Mettre à jour via winget</button>
      <button class="btn btn-danger" id="actAppUninstall">Désinstaller</button>`;
  } else if (state.module === "cleaner") {
    subtitle = `${item.category} · ${item.safe_level}`;
    kvs = [
      ["Espace", `${item.size_gb.toFixed(2)} Go`],
      ["Fichiers", item.file_count.toLocaleString("fr-FR")],
      ["Niveau", item.safe_level],
      ["Détail", item.notes],
    ];
    techLabel = "Chemin analysé";
    techValue = item.path;
    contextForGemini = `Zone=${item.name} Taille=${item.size_gb}Go Niveau=${item.safe_level}`;
    actionsHtml = `<button class="btn btn-primary" id="actCleanOne" ${item.size_bytes === 0 ? "disabled" : ""}>Nettoyer cette zone (${item.size_gb.toFixed(2)} Go)</button>`;
  } else if (state.module === "startup") {
    subtitle = `${item.kind} · ${item.publisher}`;
    kvs = [
      ["État", item.enabled ? "Actif" : "Désactivé"],
      ["Impact boot", item.impact],
      ["Emplacement", item.location],
      ["Coupure sûre", item.safe_to_disable ? "Oui" : "Prudence"],
    ];
    techLabel = "Ligne de commande";
    techValue = item.command;
    contextForGemini = `Kind=${item.kind} Name=${item.name} Cmd=${item.command} Notes=${item.notes}`;
    actionsHtml = `<button class="btn btn-primary" id="actToggleBoot">${item.enabled ? "Désactiver au démarrage" : "Réactiver"}</button>`;
  } else if (state.module === "network") {
    title = `${item.protocol} :${item.port} — ${item.process_name}`;
    subtitle = `${item.local_address} · ${item.state}`;
    kvs = [
      ["Port local", String(item.port)],
      ["Protocole", item.protocol],
      ["Interface", item.local_address],
      ["Processus", item.process_name],
      ["PID", String(item.pid)],
      ["DNS actif", (state.network?.dns_servers || []).join(", ")],
    ];
    techLabel = "Endpoint";
    techValue = `${item.protocol.toLowerCase()}://${item.local_address}:${item.port} (PID ${item.pid})`;
    contextForGemini = `Port=${item.port} Addr=${item.local_address} Proc=${item.process_name} Notes=${item.notes}`;
    actionsHtml = `
      <button class="btn" id="actNetLatency">Relancer test de latence</button>
      <button class="btn btn-danger" id="actKillPid" ${item.pid <= 4 ? "disabled" : ""}>Terminer processus (PID ${item.pid})</button>`;
  } else if (state.module === "audit") {
    title = `${item.module.toUpperCase()} · ${item.action}`;
    subtitle = item.timestamp;
    kvs = [
      ["Module", item.module],
      ["Action", item.action],
      ["Cible", item.target],
      ["Statut", item.status],
    ];
    techLabel = "Détail complet";
    techValue = item.detail;
    contextForGemini = `Audit ${item.module} ${item.action} ${item.target} ${item.detail}`;
    actionsHtml = `<button class="btn btn-primary" id="actAuditExport">Copier rapport complet (.md)</button>`;
  }

  const cacheKey = `${state.module}:${item.id}`;
  const diag = state.geminiCache.get(cacheKey);

  container.innerHTML = `
    <div>
      <div class="insp-title">${title}</div>
      <div class="insp-subtitle">${subtitle}</div>
    </div>

    <div class="kv-grid">
      ${kvs.map(([k, v]) => `<div class="kv-row"><div class="kv-k">${k}</div><div class="kv-v" title="Cliquer pour copier">${v}</div></div>`).join("")}
    </div>

    <div class="tech-block">
      <div class="tech-block-head">
        <span class="tech-block-label">${techLabel}</span>
        <button class="copy-btn" id="btnCopyTech">Copier</button>
      </div>
      <div class="tech-code">${techValue}</div>
    </div>

    <div class="gemini-box">
      <div class="gemini-head">
        <span class="gemini-title">Diagnostic Gemini</span>
        <button class="copy-btn" id="btnGemini">Analyser avec Gemini</button>
      </div>
      ${
        diag
          ? `<div class="gemini-text"><strong>Rôle :</strong> ${diag.role}</div>
             <div class="gemini-text"><strong>Action :</strong> ${diag.recommendation}</div>
             <div class="gemini-source">Risque : ${diag.risk_level} · ${diag.source}</div>`
          : `<div class="gemini-text">Cliquez sur « Analyser avec Gemini » pour obtenir le rôle exact de cet élément et une recommandation sans risque.</div>`
      }
    </div>

    <div class="insp-actions">${actionsHtml}</div>
  `;

  // Per-row copy on click
  container.querySelectorAll(".kv-v").forEach((el) => {
    el.addEventListener("click", () => {
      const txt = el.textContent;
      navigator.clipboard?.writeText(txt).catch(() => {});
      toast(`Copié : ${txt}`);
    });
  });

  $("#btnCopyTech").addEventListener("click", () => {
    navigator.clipboard?.writeText(techValue).catch(() => {});
    const b = $("#btnCopyTech");
    b.textContent = "Copié ✓";
    setTimeout(() => { if (b) b.textContent = "Copier"; }, 1400);
  });

  $("#btnGemini").addEventListener("click", async () => {
    const b = $("#btnGemini");
    b.textContent = "Analyse…";
    b.disabled = true;
    try {
      const res = await api.geminiAnalyze({
        module: state.module,
        item_name: title,
        technical_context: contextForGemini,
        api_key: state.settings.apiKey,
        model: state.settings.model,
      });
      state.geminiCache.set(cacheKey, res);
      renderInspector();
    } catch (err) {
      toast(`Erreur Gemini : ${err}`);
      b.textContent = "Analyser avec Gemini";
      b.disabled = false;
    }
  });

  $("#actDrivrUpdate")?.addEventListener("click", async () => {
    const res = await animateScanBar(
      api.drivrUpdate(item.id, item.inf_name, item.hardware_id, item.available_version || item.version, state.settings.backupDir)
    );
    toast(res.message);
    await loadModule("drivr", true);
    if (res.reboot_recommended) {
      $("#rebootMessage").textContent = `${res.message} Sauvegarde : ${res.backup_path}. Un redémarrage est recommandé.`;
      const ov = $("#rebootOverlay");
      ov.hidden = false;
      ov.removeAttribute("hidden");
    }
  });

  $("#actDrivrRollback")?.addEventListener("click", async () => {
    const msg = await animateScanBar(api.drivrRollback(item.id, item.inf_name, state.settings.backupDir));
    toast(msg);
    await loadModule("drivr", true);
  });

  $("#actAppUpgrade")?.addEventListener("click", async () => {
    const msg = await animateScanBar(api.appsUpgrade(item.id));
    toast(msg);
    await loadModule("apps", true);
  });

  wireInlineConfirm($("#actAppUninstall"), "Confirmer désinstallation ?", async () => {
    const msg = await animateScanBar(api.appsUninstall(item.id));
    toast(msg);
    await loadModule("apps", true);
  });

  wireInlineConfirm($("#actCleanOne"), `Confirmer (${item.size_gb.toFixed(2)} Go) ?`, async () => {
    const res = await animateScanBar(api.cleanerExecute([item.id], getDevDirsArray()));
    toast(res.message);
    await loadModule("cleaner", true);
  });

  $("#actToggleBoot")?.addEventListener("click", async () => {
    const msg = await api.startupToggle(item.id, !item.enabled);
    toast(msg);
    await loadModule("startup", true);
  });

  $("#actNetLatency")?.addEventListener("click", async () => {
    const samples = await animateScanBar(api.networkLatency());
    if (state.network) state.network.latencies = samples;
    toast("Latence réseau actualisée");
    renderTopbarAndContext();
  });

  wireInlineConfirm($("#actKillPid"), `Confirmer arrêt PID ${item.pid} ?`, async () => {
    try {
      const msg = await api.networkKillPid(item.pid);
      toast(msg);
      await loadModule("network", true);
    } catch (e) {
      toast(String(e));
    }
  });

  $("#actAuditExport")?.addEventListener("click", async () => {
    const md = await api.diagnosticExport();
    navigator.clipboard?.writeText(md).catch(() => {});
    toast("Rapport diagnostic Markdown copié");
  });
}

// --- Resizable Panes ---
function setupResizer(handleId, cssVar, minW, maxW, defaultW, invert = false) {
  const handle = $(handleId);
  if (!handle) return;
  let dragging = false;
  let startX = 0;
  let startW = defaultW;

  handle.addEventListener("mousedown", (e) => {
    dragging = true;
    startX = e.clientX;
    const raw = getComputedStyle(document.documentElement).getPropertyValue(cssVar).trim();
    startW = parseInt(raw, 10) || defaultW;
    handle.classList.add("dragging");
    document.body.style.cursor = "col-resize";
    e.preventDefault();
  });

  window.addEventListener("mousemove", (e) => {
    if (!dragging) return;
    const delta = invert ? startX - e.clientX : e.clientX - startX;
    const next = Math.min(maxW, Math.max(minW, startW + delta));
    document.documentElement.style.setProperty(cssVar, `${next}px`);
  });

  window.addEventListener("mouseup", () => {
    if (!dragging) return;
    dragging = false;
    handle.classList.remove("dragging");
    document.body.style.cursor = "";
  });

  handle.addEventListener("dblclick", () => {
    document.documentElement.style.setProperty(cssVar, `${defaultW}px`);
  });
}

setupResizer("#resizerSubnav", "--subnav-w", 150, 260, 190, false);
setupResizer("#resizerInspector", "--inspector-w", 280, 460, 340, true);

// --- Command Palette (Ctrl+K) ---
const COMMANDS = [
  { id: "go-drivr", label: "Ouvrir Drivr (Pilotes & Périphériques)", cat: "1", run: () => switchModule("drivr") },
  { id: "go-apps", label: "Ouvrir Apps (Gestionnaire winget)", cat: "2", run: () => switchModule("apps") },
  { id: "go-cleaner", label: "Ouvrir Clean (Stockage & Nettoyage)", cat: "3", run: () => switchModule("cleaner") },
  { id: "go-startup", label: "Ouvrir Boot (Démarrage & Services)", cat: "4", run: () => switchModule("startup") },
  { id: "go-network", label: "Ouvrir Réseau (DNS, Ports & Latence)", cat: "5", run: () => switchModule("network") },
  { id: "go-audit", label: "Ouvrir Journal d'opérations", cat: "6", run: () => switchModule("audit") },
  { id: "act-usb", label: "Simuler branchement / retrait USB (Drivr)", cat: "Action", run: async () => { switchModule("drivr"); await api.drivrSimulateUsb(); } },
  { id: "act-export", label: "Exporter rapport diagnostic système (.md)", cat: "Diagnostic", run: async () => { const md = await api.diagnosticExport(); navigator.clipboard?.writeText(md).catch(() => {}); toast("Rapport diagnostic Markdown copié"); } },
  { id: "act-dns-cf", label: "Basculer DNS sur Cloudflare (1.1.1.1)", cat: "Réseau", run: async () => { await api.networkSwitchDns("cloudflare"); toast("DNS basculé sur Cloudflare 1.1.1.1"); if (state.module === "network") loadModule("network", true); } },
  { id: "act-dns-q9", label: "Basculer DNS sur Quad9 (9.9.9.9)", cat: "Réseau", run: async () => { await api.networkSwitchDns("quad9"); toast("DNS basculé sur Quad9 9.9.9.9"); if (state.module === "network") loadModule("network", true); } },
  { id: "open-settings", label: "Ouvrir Paramètres (Gemini, Backup .inf, Projets)", cat: "Système", run: () => openSettings() },
];

let cmdIdx = 0;
function renderCmdPalette() {
  const q = $("#cmdInput").value.trim().toLowerCase();
  const list = COMMANDS.filter((c) => !q || `${c.label} ${c.cat}`.toLowerCase().includes(q));
  if (cmdIdx >= list.length) cmdIdx = 0;
  $("#cmdList").innerHTML = list
    .map(
      (c, i) => `
      <button class="cmd-item ${i === cmdIdx ? "active" : ""}" data-cmd="${c.id}">
        <span>${c.label}</span>
        <span class="cmd-cat">${c.cat}</span>
      </button>`
    )
    .join("");
  $("#cmdList").querySelectorAll(".cmd-item").forEach((b) => {
    b.addEventListener("click", () => {
      const cmd = COMMANDS.find((x) => x.id === b.dataset.cmd);
      closeCmdPalette();
      cmd?.run();
    });
  });
}

function openCmdPalette() {
  $("#cmdOverlay").hidden = false;
  $("#cmdInput").value = "";
  cmdIdx = 0;
  renderCmdPalette();
  $("#cmdInput").focus();
}

function closeCmdPalette() { $("#cmdOverlay").hidden = true; }

// --- Settings Drawer ---
function openSettings() {
  $("#apiKeyInput").value = state.settings.apiKey;
  $("#modelSelect").value = state.settings.model;
  $("#backupDirInput").value = state.settings.backupDir;
  $("#devDirsInput").value = state.settings.devDirs;
  $("#drawerOverlay").hidden = false;
  $("#settingsDrawer").classList.add("open");
  $("#settingsDrawer").setAttribute("aria-hidden", "false");
}

function closeSettings() {
  $("#drawerOverlay").hidden = true;
  $("#settingsDrawer").classList.remove("open");
  $("#settingsDrawer").setAttribute("aria-hidden", "true");
}

// --- Titlebar & Privileges ---
$("#winMin").addEventListener("click", () => windowControls.minimize());
$("#winMax").addEventListener("click", () => windowControls.toggleMaximize());
$("#winClose").addEventListener("click", () => windowControls.close());
$("#btnPrivilege").addEventListener("click", async () => {
  if (state.sysInfo.is_admin) {
    toast("Werk s'exécute déjà avec les privilèges Administrateur");
    return;
  }
  const msg = await api.relaunchAsAdmin();
  state.sysInfo = await api.systemInfo();
  renderPrivilegeUI();
  toast(msg);
});

// --- Wire Global Events ---
document.querySelectorAll(".rail-item[data-module]").forEach((btn) => {
  btn.addEventListener("click", () => switchModule(btn.dataset.module));
});

$("#globalSearch").addEventListener("input", (e) => {
  state.search = e.target.value;
  renderTable();
  renderInspector();
});

$("#openCmdPalette").addEventListener("click", openCmdPalette);
$("#cmdInput").addEventListener("input", () => { cmdIdx = 0; renderCmdPalette(); });
$("#cmdInput").addEventListener("keydown", (e) => {
  const items = $("#cmdList").querySelectorAll(".cmd-item");
  if (e.key === "ArrowDown") { e.preventDefault(); cmdIdx = (cmdIdx + 1) % Math.max(items.length, 1); renderCmdPalette(); }
  else if (e.key === "ArrowUp") { e.preventDefault(); cmdIdx = (cmdIdx - 1 + Math.max(items.length, 1)) % Math.max(items.length, 1); renderCmdPalette(); }
  else if (e.key === "Enter") { e.preventDefault(); items[cmdIdx]?.click(); }
});
$("#cmdOverlay").addEventListener("click", (e) => { if (e.target === $("#cmdOverlay")) closeCmdPalette(); });

$("#btnSettings").addEventListener("click", openSettings);
$("#closeSettings").addEventListener("click", closeSettings);
$("#drawerOverlay").addEventListener("click", closeSettings);
$("#toggleApiKey").addEventListener("click", () => {
  const inp = $("#apiKeyInput");
  inp.type = inp.type === "password" ? "text" : "password";
});
$("#saveSettings").addEventListener("click", () => {
  state.settings.apiKey = $("#apiKeyInput").value.trim();
  state.settings.model = $("#modelSelect").value;
  state.settings.backupDir = $("#backupDirInput").value.trim() || "C:\\WerkBackups\\drivers";
  state.settings.devDirs = $("#devDirsInput").value.trim();
  localStorage.setItem("werk.apiKey", state.settings.apiKey);
  localStorage.setItem("werk.model", state.settings.model);
  localStorage.setItem("werk.backupDir", state.settings.backupDir);
  localStorage.setItem("werk.devDirs", state.settings.devDirs);
  closeSettings();
  toast("Paramètres enregistrés");
  if (state.module === "cleaner") loadModule("cleaner", true);
});

$("#rebootLater").addEventListener("click", () => { $("#rebootOverlay").hidden = true; });
$("#rebootNow").addEventListener("click", async () => {
  $("#rebootOverlay").hidden = true;
  const msg = await api.drivrReboot();
  toast(msg);
});

// Keyboard shortcuts: Ctrl+K, /, 1-6, Up/Down row navigation, Escape
window.addEventListener("keydown", (e) => {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
    e.preventDefault();
    if ($("#cmdOverlay").hidden) openCmdPalette();
    else closeCmdPalette();
    return;
  }
  if (e.key === "Escape") {
    closeCmdPalette();
    closeSettings();
    $("#rebootOverlay").hidden = true;
    return;
  }

  const tag = document.activeElement?.tagName;
  const inInput = tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT";
  if (inInput || !$("#cmdOverlay").hidden) return;

  if (e.key === "/") {
    e.preventDefault();
    $("#globalSearch").focus();
    return;
  }

  const modKeys = { "1": "drivr", "2": "apps", "3": "cleaner", "4": "startup", "5": "network", "6": "audit" };
  if (modKeys[e.key]) {
    e.preventDefault();
    switchModule(modKeys[e.key]);
    return;
  }

  if (e.key === "ArrowDown" || e.key === "ArrowUp") {
    const items = getFilteredItems();
    if (!items.length) return;
    e.preventDefault();
    const cur = items.findIndex((x) => x.id === state.selectedId);
    const next = e.key === "ArrowDown"
      ? (cur + 1) % items.length
      : (cur - 1 + items.length) % items.length;
    state.selectedId = items[next].id;
    renderTable();
    renderInspector();
    const row = document.querySelector(`tr[data-id="${state.selectedId}"]`);
    row?.scrollIntoView({ block: "nearest" });
  }
});

// Hot-Plug listeners
listenEvent("device-connected", async (dev) => {
  toast(`Périphérique connecté : ${dev.name}`);
  state.flashId = dev.id;
  state.selectedId = dev.id;
  await loadModule("drivr", true);
});

listenEvent("device-disconnected", async (dev) => {
  toast(`Périphérique retiré : ${dev.name}`);
  state.flashId = null;
  await loadModule("drivr", true);
});

// Boot
(async () => {
  state.sysInfo = await api.systemInfo();
  await loadModule("drivr");
})();
