// ============================================================================================== //
//                          ..::-----::..                                                         //
//                    ..::--=============--::..                     CREDITS (XCR)                 //
//              ..::--=========================--::..               ----------------------------- //
//        ..::--=====================================--::..         PEOPLE * PROGRESS * SECURITY  //
//  ..::--==================-------------==================--::..                                 //
// :==================-------------------------==================:  INTEGRITY                     //
// :==============---------------------------------==============:  INNOVATION                    //
// :==========-----------------------------------------==========:  OPPORTUNITY FOR ALL           //
// :=========--------###---------------------###--------=========:                                //
// :=========-------#####-------------------#####-------=========:  SPDX-License-Identifier:      //
// :=========--------#####-----------------#####--------=========:  Apache-2.0                    //
// :=================#####=================#####=================:  Copyright (c) 2026-2027 Credits //
// :---------======###############################======---------:                                //
// :---------======###############################======---------:  ----------------------------- //
// :---------=======+++++#####+++++++++#####+++++=======---------:  nllv jpap lqxn dwdn uhlr xbci //
// :---------=============#####=======#####=============---------:  rbcv sxal cupc inxn zczz wjjy //
//  :---------========#########################========---------:   zlpn jdzq tmkj ggpe rxjt bwoe //
//  :---------=========#######################=========---------:   lnlk qsyw sbyw jrpd verh sjhs //
//  :----------=============######+######=============----------:   xgdo xgfu                     //
//   :----------=============###########=============----------:    ----------------------------- //
//    :----------=============#########=============----------:                                   //
//     :-----------============#######============-----------:       VALORES * CONNEXIO * AUCTIO  //
//      :-----------============#####============-----------:                                     //
//        :-----------===========###===========-----------:                                       //
//         :------------==========#==========------------:                                        //
//           :-------------===============-------------:                                          //
//             ::---------------=====---------------::                                            //
//                ::-------------------------------::                                             //
//                   ::-------------------------::                                                //
//                       :::---------------:::                                                    //
//                            :::::::::::                                                         //
// ============================================================================================== //

// xcr-credits.net/status/: live consensus health, conservative component status matrix, daily
// reliability bar, 4-stage incident timelines & postmortems, upcoming protocol upgrade tracker,
// and filterable work & remediation log. Strictly zero-innerHTML / zero-inline-style CSP safe.
import { $, $$, el, icon, fill, fmtInt, fmtAmount, renderHealth, startLive, statusChip, utc } from "./ui.js";
import { health } from "./data.js";
import { renderEpochPulse, startEpochTicker } from "./live-epoch.js";
import { stateRootWithCopy, flashOnChange } from "./live-polish.js";

const SUMMARY_URL = "summary.json";
const PHASE_ORDER = [
  { id: "drafted", label: "Drafted" },
  { id: "audited", label: "Audited" },
  { id: "code_released", label: "Code Released" },
  { id: "signalling", label: "Signalling ≥85%" },
  { id: "grace_window", label: "Grace Window" },
  { id: "active", label: "Active" },
];

const COMPONENT_SEVERITY = {
  operational: 0,
  under_maintenance: 1,
  degraded_performance: 2,
  partial_outage: 3,
  major_outage: 4,
};

let latestSnapshot = null;
let latestSummary = null;
let lastStateRootKey = null;

function fmtIsoUtc(iso) {
  if (!iso) return "";
  const d = new Date(iso);
  return Number.isNaN(d.getTime()) ? String(iso) : utc(d);
}

function componentChip(status) {
  switch (status) {
    case "operational":
      return el("span", { class: "chip success" }, icon("check-circle", "i i-sm"), "Operational");
    case "under_maintenance":
      return el("span", { class: "chip info" }, icon("clock", "i i-sm"), "Maintenance");
    case "degraded_performance":
      return el("span", { class: "chip warning" }, icon("warning", "i i-sm"), "Degraded");
    case "partial_outage":
      return el("span", { class: "chip warning" }, icon("warning", "i i-sm"), "Partial outage");
    case "major_outage":
      return el("span", { class: "chip danger" }, icon("x-circle", "i i-sm"), "Major outage");
    default:
      return el("span", { class: "chip info" }, icon("info", "i i-sm"), String(status || "Unknown"));
  }
}

function stateBadge(state, labelOverride) {
  const s = String(state || "").toLowerCase();
  const text = labelOverride || s.replace(/_/g, " ").replace(/^\w/, (c) => c.toUpperCase());
  if (s === "resolved" || s === "completed" || s === "active" || s === "operational") {
    return el("span", { class: "chip success" }, icon("check-circle", "i i-sm"), text);
  }
  if (s === "investigating" || s === "critical" || s === "outage") {
    return el("span", { class: "chip danger" }, icon("x-circle", "i i-sm"), text);
  }
  if (s === "identified" || s === "monitoring" || s === "degraded" || s === "minor" || s === "action-required") {
    return el("span", { class: "chip warning" }, icon("warning", "i i-sm"), text);
  }
  return el("span", { class: "chip info" }, icon("info", "i i-sm"), text);
}

function worstStatus(a, b) {
  const sa = COMPONENT_SEVERITY[a] ?? 0;
  const sb = COMPONENT_SEVERITY[b] ?? 0;
  return sb > sa ? b : a;
}

function liveComponentStatus(component, snap) {
  const declared = component.status || "operational";
  if (!snap) return declared;
  const sig = component.live_signal || "none";
  if (sig === "none") return declared;
  if (sig === "online") {
    return snap.online ? declared : worstStatus(declared, "major_outage");
  }
  if (sig === "consensus") {
    if (!snap.online) return worstStatus(declared, "major_outage");
    if (snap.epochStalled || !snap.synced) return worstStatus(declared, "degraded_performance");
    return declared;
  }
  if (sig === "gateway") {
    if (snap.source === "fallback") return worstStatus(declared, "degraded_performance");
    return declared;
  }
  return declared;
}

function renderComponentMatrix(summary, snap) {
  const mount = $("[data-component-matrix]");
  if (!mount || !summary || !Array.isArray(summary.components)) return;

  const groups = new Map();
  let worstOverall = "operational";

  for (const c of summary.components) {
    const eff = liveComponentStatus(c, snap);
    worstOverall = worstStatus(worstOverall, eff);
    const g = c.group || "Network Services";
    if (!groups.has(g)) groups.set(g, []);
    groups.get(g).push({ component: c, effective: eff });
  }

  const nodes = [];
  for (const [groupName, items] of groups.entries()) {
    const list = el(
      "div",
      { class: "component-list" },
      ...items.map(({ component, effective }) =>
        el(
          "div",
          { class: "component-row" },
          el(
            "div",
            { class: "component-info" },
            el("div", { class: "component-name" }, component.name),
            el("div", { class: "component-desc" }, component.description || "")
          ),
          componentChip(effective)
        )
      )
    );
    nodes.push(el("div", { class: "component-group" }, el("h3", { class: "component-group-title" }, groupName), list));
  }
  mount.replaceChildren(...nodes);

  const overallChip = $("[data-overall-chip]");
  if (overallChip) {
    const label = summary.status && summary.status.label ? summary.status.label : worstOverall.replace(/_/g, " ");
    const cls = worstOverall === "operational"
      ? "chip success"
      : worstOverall === "major_outage"
        ? "chip danger"
        : worstOverall === "under_maintenance"
          ? "chip info"
          : "chip warning";
    const ico = worstOverall === "operational"
      ? "check-circle"
      : worstOverall === "major_outage"
        ? "x-circle"
        : worstOverall === "under_maintenance"
          ? "clock"
          : "warning";
    overallChip.className = cls;
    overallChip.replaceChildren(icon(ico, "i i-sm"), label);
  }
}

function renderUptimeStrip(summary) {
  const mount = $("[data-uptime-strip]");
  if (!mount || !summary || !Array.isArray(summary.daily_history) || summary.daily_history.length === 0) return;

  const days = summary.daily_history.slice(-90);
  const bars = el(
    "div",
    {
      class: "uptime-bars",
      role: "img",
      "aria-label": `Daily reliability across ${days.length} day${days.length === 1 ? "" : "s"} since ${days[0].date}`,
    },
    ...days.map((d) =>
      el("span", {
        class: `uptime-day is-${d.status || "operational"}`,
        title: `${d.date} · ${(d.status || "operational").toUpperCase()}: ${d.note || "No incidents recorded."}`,
      })
    )
  );

  const notes = days
    .filter((d) => d.status && d.status !== "operational" && d.note)
    .slice(-5)
    .reverse();

  const children = [
    el(
      "div",
      { class: "uptime-head" },
      el("h3", {}, `Daily reliability history (${days.length} day${days.length === 1 ? "" : "s"} since Genesis)`),
      el("span", { class: "muted" }, "Rolling window up to 90 days · never painted green")
    ),
    bars,
    el(
      "div",
      { class: "uptime-foot" },
      el("span", {}, days[0].date),
      el(
        "div",
        { class: "uptime-legend" },
        el("span", {}, el("i", { class: "uptime-swatch is-operational" }), "Operational"),
        el("span", {}, el("i", { class: "uptime-swatch is-degraded" }), "Degraded"),
        el("span", {}, el("i", { class: "uptime-swatch is-maintenance" }), "Maintenance"),
        el("span", {}, el("i", { class: "uptime-swatch is-outage" }), "Outage")
      ),
      el("span", {}, days[days.length - 1].date)
    ),
  ];

  if (notes.length > 0) {
    children.push(
      el(
        "ul",
        { class: "uptime-notes" },
        ...notes.map((n) => el("li", {}, el("strong", {}, `${n.date} (${n.status}): `), n.note))
      )
    );
  }

  mount.replaceChildren(...children);
}

function renderIncidents(summary) {
  const mount = $("[data-active-incidents]");
  const chip = $("[data-incidents-chip]");
  if (!mount || !summary || !Array.isArray(summary.incidents)) return;

  const active = summary.incidents.filter((i) => i.state !== "resolved");
  if (chip) {
    if (active.length === 0) {
      chip.className = "chip success";
      chip.replaceChildren(icon("check-circle", "i i-sm"), "No active incidents");
    } else {
      const hasSev1 = active.some((i) => i.severity === "SEV-1");
      chip.className = hasSev1 ? "chip danger" : "chip warning";
      chip.replaceChildren(icon(hasSev1 ? "x-circle" : "warning", "i i-sm"), `${active.length} active`);
    }
  }

  if (summary.incidents.length === 0) {
    mount.replaceChildren(
      el("p", { class: "row muted" }, icon("check-circle", "i"), "No active or recent incidents recorded.")
    );
    return;
  }

  const componentNames = new Map((summary.components || []).map((c) => [c.id, c.name]));

  const cards = summary.incidents.map((inc) => {
    const tags = [stateBadge(inc.state, `${inc.severity} · ${inc.state.toUpperCase()}`)];
    if (inc.funds_safe) {
      tags.push(el("span", { class: "chip success" }, icon("shield-check", "i i-sm"), "Funds 100% safe"));
    }
    for (const cid of inc.affected_components || []) {
      tags.push(el("span", { class: "chip info" }, componentNames.get(cid) || cid));
    }

    const metaParts = [
      `ID: ${inc.id}`,
      `Started ${fmtIsoUtc(inc.started_at)}`,
      `Updated ${fmtIsoUtc(inc.updated_at)}`,
    ];
    if (inc.resolved_at) {
      metaParts.push(`Resolved ${fmtIsoUtc(inc.resolved_at)}`);
    } else if (inc.next_update_at) {
      metaParts.push(`Next update by ${fmtIsoUtc(inc.next_update_at)}`);
    }

    const timeline = el(
      "ol",
      { class: "incident-timeline" },
      ...(inc.updates || []).map((u) =>
        el(
          "li",
          { class: "timeline-entry" },
          el(
            "div",
            { class: "timeline-head" },
            stateBadge(u.state),
            el("span", { class: "timeline-time" }, fmtIsoUtc(u.timestamp))
          ),
          el("p", {}, u.body)
        )
      )
    );

    const children = [
      el(
        "div",
        { class: "status-item-head" },
        el("h3", { class: "status-item-title" }, inc.title),
        el("div", { class: "status-tags" }, ...tags)
      ),
      el("p", { class: "status-meta" }, metaParts.join(" · ")),
      el(
        "div",
        { class: "audience-grid" },
        el(
          "div",
          { class: "audience-box" },
          el("h4", {}, icon("users-three", "i i-sm"), "For users"),
          el("p", {}, inc.user_impact || "")
        ),
        el(
          "div",
          { class: "audience-box" },
          el("h4", {}, icon("terminal-window", "i i-sm"), "For node operators"),
          el("p", {}, inc.operator_action || "")
        )
      ),
      timeline,
    ];

    if (inc.postmortem) {
      const pm = inc.postmortem;
      const pmBody = el(
        "div",
        { class: "postmortem-body" },
        el("div", {}, el("h4", {}, "Root cause"), el("p", {}, pm.root_cause || "")),
        pm.contributing_factors && pm.contributing_factors.length
          ? el(
              "div",
              {},
              el("h4", {}, "Contributing factors"),
              el("ul", { class: "status-list" }, ...pm.contributing_factors.map((f) => el("li", {}, f)))
            )
          : null,
        pm.preventive_actions && pm.preventive_actions.length
          ? el(
              "div",
              {},
              el("h4", {}, "Preventive actions & fixes"),
              el("ul", { class: "status-list" }, ...pm.preventive_actions.map((a) => el("li", {}, a)))
            )
          : null
      );
      children.push(
        el(
          "details",
          { class: "postmortem-details" },
          el("summary", {}, `Post-incident review (${pm.status || "published"}) — root cause & action items`),
          pmBody
        )
      );
    }

    return el("article", { class: "status-item", id: inc.id }, ...children);
  });

  mount.replaceChildren(...cards);
}

function formatEpochCountdown(targetEpoch, snap) {
  if (typeof targetEpoch !== "number") return null;
  if (!snap || typeof snap.epoch !== "number") {
    return `Activates at epoch ${fmtInt(targetEpoch)}`;
  }
  const rem = targetEpoch - snap.epoch;
  if (rem <= 0) {
    return `Active since epoch ${fmtInt(targetEpoch)}`;
  }
  const mins = rem;
  const days = Math.floor(mins / 1440);
  const hours = Math.floor((mins % 1440) / 60);
  const remMins = mins % 60;
  const eta = days > 0 ? `~${days}d ${hours}h` : hours > 0 ? `~${hours}h ${remMins}m` : `~${remMins}m`;
  return `Epoch ${fmtInt(targetEpoch)} (${fmtInt(rem)} epochs · ${eta})`;
}

function renderProtocolChanges(summary, snap) {
  const mount = $("[data-protocol-changes]");
  const chip = $("[data-protocol-chip]");
  if (!mount || !summary || !Array.isArray(summary.protocol_changes)) return;

  if (chip) {
    const count = summary.protocol_changes.length;
    chip.className = count > 0 ? "chip info" : "chip success";
    chip.replaceChildren(
      icon(count > 0 ? "info" : "check-circle", "i i-sm"),
      count > 0 ? `${count} active advisor${count === 1 ? "y" : "ies"}` : "None scheduled"
    );
  }

  const cards = summary.protocol_changes.map((p) => {
    const curIdx = PHASE_ORDER.findIndex((ph) => ph.id === p.phase);
    const phaseTrack = el(
      "ol",
      { class: "phase-track", "aria-label": `${p.name} upgrade phases` },
      ...PHASE_ORDER.map((ph, idx) => {
        const cls = curIdx >= 0 && idx < curIdx
          ? "phase-step is-done"
          : idx === curIdx
            ? "phase-step is-current"
            : "phase-step is-upcoming";
        return el("li", { class: cls }, ph.label);
      })
    );

    const countdownText = formatEpochCountdown(p.activation_epoch, snap) || p.activation_display || "TBD";

    const linksRow = p.links && p.links.length
      ? el(
          "div",
          { class: "status-links" },
          ...p.links.map((l) => el("a", { href: l.href }, l.label))
        )
      : null;

    return el(
      "article",
      { class: "status-item", id: p.id },
      el(
        "div",
        { class: "status-item-head" },
        el("h3", { class: "status-item-title" }, p.name),
        el(
          "div",
          { class: "status-tags" },
          stateBadge(p.phase, p.phase.replace(/_/g, " ").replace(/^\w/, (c) => c.toUpperCase())),
          el("span", { class: "countdown-pill" }, icon("hourglass", "i i-sm"), countdownText)
        )
      ),
      el(
        "div",
        { class: "funds-safe-callout" },
        icon("shield-check", "i"),
        el("div", {}, el("strong", {}, "Zero-Fund-Loss Guarantee"), el("p", {}, p.funds_guarantee || ""))
      ),
      phaseTrack,
      el("p", {}, p.summary || ""),
      el(
        "div",
        { class: "audience-grid" },
        el(
          "div",
          { class: "audience-box" },
          el("h4", {}, icon("users-three", "i i-sm"), "What users need to do"),
          el("ul", {}, ...(p.user_actions || []).map((a) => el("li", {}, a)))
        ),
        el(
          "div",
          { class: "audience-box" },
          el("h4", {}, icon("terminal-window", "i i-sm"), "What node operators need to do"),
          el("ul", {}, ...(p.operator_actions || []).map((a) => el("li", {}, a)))
        )
      ),
      p.technical_changes && p.technical_changes.length
        ? el(
            "details",
            { class: "postmortem-details" },
            el("summary", {}, `Technical scope (${p.technical_changes.length} change areas)`),
            el(
              "div",
              { class: "postmortem-body" },
              el("ul", { class: "status-list" }, ...p.technical_changes.map((t) => el("li", {}, t)))
            )
          )
        : null,
      linksRow
    );
  });

  mount.replaceChildren(...cards);
}

function renderOngoingWork(summary) {
  const mount = $("[data-ongoing-work]");
  if (!mount || !summary || !Array.isArray(summary.ongoing_work)) return;

  const cards = summary.ongoing_work.map((w) =>
    el(
      "article",
      { class: "status-item", id: w.id },
      el(
        "div",
        { class: "status-item-head" },
        el("h4", { class: "status-item-title" }, w.title),
        el("div", { class: "status-tags" }, stateBadge(w.status), el("span", { class: "chip info" }, w.target || ""))
      ),
      el("p", { class: "status-meta" }, `Area: ${w.owner_area || "Network"}`),
      el("p", {}, w.summary || "")
    )
  );
  mount.replaceChildren(...cards);
}

function renderRemediations(summary) {
  const mount = $("[data-remediations]");
  if (!mount || !summary || !Array.isArray(summary.remediations)) return;

  const cards = summary.remediations.map((r) =>
    el(
      "article",
      { class: "status-item", id: r.id },
      el(
        "div",
        { class: "status-item-head" },
        el("h4", { class: "status-item-title" }, r.title),
        el(
          "div",
          { class: "status-tags" },
          el("span", { class: "chip success" }, icon("check-circle", "i i-sm"), `${r.release} · ${r.date}`),
          el("span", { class: "chip info" }, r.category || "Fix")
        )
      ),
      el("p", {}, r.summary || ""),
      el("p", { class: "status-meta" }, `Impact: ${r.impact || ""} · Verified: ${r.verification || ""}`)
    )
  );
  mount.replaceChildren(...cards);
}

function renderSummary(summary) {
  if (!summary) return;
  const upd = $("[data-status-updated]");
  if (upd && summary.page && summary.page.updated_at) {
    upd.textContent = fmtIsoUtc(summary.page.updated_at);
  }
  const fundsBox = $("[data-funds-safe]");
  if (fundsBox && summary.status) {
    fundsBox.hidden = summary.status.funds_safe !== true;
  }
  renderComponentMatrix(summary, latestSnapshot);
  renderUptimeStrip(summary);
  renderIncidents(summary);
  renderProtocolChanges(summary, latestSnapshot);
  renderOngoingWork(summary);
  renderRemediations(summary);
}

async function fetchSummary() {
  try {
    const res = await fetch(SUMMARY_URL, { cache: "no-store" });
    if (!res.ok) return;
    const data = await res.json();
    latestSummary = data;
    renderSummary(data);
  } catch {
    // Keep semantic static HTML fallback intact if summary.json cannot be fetched.
  }
}

function wireActivityFilter() {
  const buttons = $$("[data-feed-filter]");
  const workPanel = $('[data-panel="work"]');
  const remPanel = $('[data-panel="remediations"]');
  for (const btn of buttons) {
    btn.addEventListener("click", () => {
      const mode = btn.getAttribute("data-feed-filter") || "all";
      for (const b of buttons) {
        b.setAttribute("aria-selected", b === btn ? "true" : "false");
      }
      if (workPanel) workPanel.hidden = mode === "remediations";
      if (remPanel) remPanel.hidden = mode === "work";
    });
  }
}

function renderLive(s) {
  latestSnapshot = s;
  renderHealth(s);
  fill("network", s.network || "unknown");
  fill("tx-count", fmtInt(s.finalizedTx));
  fill("supply", s.supply === null ? "–" : `${fmtAmount(s.supply)} XCR`);
  fill("burned", s.burned === null ? "–" : `${fmtAmount(s.burned)} XCR`);
  const rootKey = s.stateRoot || "__offline__";
  if (rootKey !== lastStateRootKey) {
    lastStateRootKey = rootKey;
    fill("state-root", s.stateRoot ? stateRootWithCopy(s.stateRoot) : "Offline");
  }
  fill("consensus-chip", s.online
    ? (s.epochStalled
        ? statusChip("warn", "Delayed")
        : (s.synced ? statusChip("ok", "In sync") : statusChip("warn", "Syncing")))
    : statusChip("down", "Offline"));

  if (s.online) {
    if (s.epoch !== null) flashOnChange("epoch", s.epoch);
    if (s.supply !== null) flashOnChange("supply", s.supply);
    if (s.burned !== null) flashOnChange("burned", s.burned);
  }

  renderEpochPulse(s);

  const h = health(s);
  const now = $("[data-incident-now]");
  if (now) {
    if (h.level === "ok") {
      now.replaceChildren(el("p", { class: "row" }, icon("check-circle", "i"), `Live telemetry: ${h.detail} (${utc(s.generatedAt)}).`));
    } else {
      now.replaceChildren(
        el(
          "div",
          { class: `banner ${h.level === "down" ? "danger" : "warning"}`, role: "note" },
          icon(h.level === "down" ? "x-circle" : "warning"),
          el("div", {}, el("strong", {}, `Live telemetry: ${h.title}`), el("p", {}, `${h.detail} Snapshot from ${utc(s.generatedAt)}.`))
        )
      );
    }
  }

  if (latestSummary) {
    renderComponentMatrix(latestSummary, s);
    renderProtocolChanges(latestSummary, s);
  }
}

wireActivityFilter();
fetchSummary();
setInterval(() => {
  if (!document.hidden) fetchSummary();
}, 60_000);

startLive(renderLive, () => {
  const now = $("[data-incident-now]");
  if (now) now.replaceChildren();
});
startEpochTicker(() => latestSnapshot);
