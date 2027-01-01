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
// :=================#####=================#####=================:  Copyright (c) 2026 Credits    //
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

// xcr-credits.net: Live Mainnet Uptime, Seal Cadence & Issuance Card.
// Renders into [data-mainnet-live] once now >= snapshot.mainnetGenesis, updating text nodes
// in-place on 1-second ticks with zero inline styles (strict CSP: style-src 'self').
import { $, el, fmtInt, fmtAmount, icon } from "./ui.js";

const DEFAULT_GENESIS_MS = Date.parse("2027-01-01T00:00:00Z");
const CHIPS_DECIMALS = 12;
const CHIPS_PER_XCR = 10n ** BigInt(CHIPS_DECIMALS);

/** WeakMap keyed by [data-mainnet-live] container holding mounted DOM element refs. */
const mounted = new WeakMap();

function getGenesisMs(snapshot) {
  const g = snapshot?.mainnetGenesis;
  if (g instanceof Date && Number.isFinite(g.getTime())) return g.getTime();
  if (typeof g === "number" && Number.isFinite(g)) return g;
  if (typeof g === "string") {
    const parsed = Date.parse(g);
    if (!Number.isNaN(parsed)) return parsed;
  }
  return DEFAULT_GENESIS_MS;
}

function setText(node, value) {
  const text = String(value);
  if (node.textContent !== text) node.textContent = text;
}

function parseXcrToChips(value) {
  if (value === null || value === undefined) return null;
  const raw = String(value).trim().replace(/,/g, "");
  const match = /^([0-9]+)(?:\.([0-9]+))?$/.exec(raw);
  if (!match) return null;
  const whole = BigInt(match[1]);
  const fracRaw = match[2] || "";
  const fracPadded = fracRaw.slice(0, CHIPS_DECIMALS).padEnd(CHIPS_DECIMALS, "0");
  return whole * CHIPS_PER_XCR + BigInt(fracPadded);
}

function formatChipsAsDecimal(chips) {
  const whole = chips / CHIPS_PER_XCR;
  const rem = chips % CHIPS_PER_XCR;
  if (rem === 0n) return whole.toString();
  const frac = rem.toString().padStart(CHIPS_DECIMALS, "0").replace(/0+$/, "");
  return `${whole.toString()}.${frac}`;
}

function formatGrossMinted(supply, burned) {
  const supplyChips = parseXcrToChips(supply);
  const burnedChips = parseXcrToChips(burned);
  if (supplyChips === null && burnedChips === null) return "–";
  const totalChips = (supplyChips ?? 0n) + (burnedChips ?? 0n);
  return `${fmtAmount(formatChipsAsDecimal(totalChips))} XCR`;
}

function formatSealCadence(epoch, uptimeSec) {
  const ep = typeof epoch === "number" ? epoch : Number(epoch);
  if (!Number.isFinite(ep) || ep <= 0 || !Number.isFinite(uptimeSec) || uptimeSec <= 0) {
    return "–";
  }
  return `${(uptimeSec / ep).toFixed(1)}s / epoch`;
}

function updateUptimeTiles(refs, uptimeSec) {
  let s = Math.max(0, Math.floor(uptimeSec));
  const days = Math.floor(s / 86400); s %= 86400;
  const hours = Math.floor(s / 3600); s %= 3600;
  const minutes = Math.floor(s / 60);
  const seconds = s % 60;

  setText(refs.daysEl, fmtInt(days));
  setText(refs.hoursEl, String(hours).padStart(2, "0"));
  setText(refs.minutesEl, String(minutes).padStart(2, "0"));
  setText(refs.secondsEl, String(seconds).padStart(2, "0"));
}

function buildCard() {
  const daysEl = el("dd", { "data-uptime": "days" }, "0");
  const hoursEl = el("dd", { "data-uptime": "hours" }, "00");
  const minutesEl = el("dd", { "data-uptime": "minutes" }, "00");
  const secondsEl = el("dd", { "data-uptime": "seconds" }, "00");

  const uptimeGrid = el("dl", {
    class: "countdown uptime-grid",
    "data-uptime-grid": "",
    "aria-label": "Live mainnet uptime since genesis",
  },
    el("div", {}, el("dt", {}, "days"), daysEl),
    el("div", {}, el("dt", {}, "hours"), hoursEl),
    el("div", {}, el("dt", {}, "minutes"), minutesEl),
    el("div", {}, el("dt", {}, "seconds"), secondsEl),
  );

  const cadenceEl = el("span", { class: "issuance-val" }, "–");
  const mintedEl = el("span", { class: "issuance-val" }, "–");

  const metricsGrid = el("dl", {
    class: "issuance-metrics",
    "data-issuance-metrics": "",
  },
    el("div", { class: "issuance-metric" },
      el("dt", { class: "issuance-label" }, icon("clock", "i i-sm"), "Avg. seal cadence"),
      el("dd", { class: "issuance-dd" },
        cadenceEl,
        el("span", { class: "issuance-sub" }, "60s target"),
      ),
    ),
    el("div", { class: "issuance-metric" },
      el("dt", { class: "issuance-label" }, icon("coins", "i i-sm"), "Epoch reward"),
      el("dd", { class: "issuance-dd" },
        el("span", { class: "issuance-val" }, "100 XCR / epoch"),
        el("span", { class: "issuance-sub" }, "~6,000 XCR / hr"),
      ),
    ),
    el("div", { class: "issuance-metric" },
      el("dt", { class: "issuance-label" }, icon("seal-check", "i i-sm"), "Total minted (gross)"),
      el("dd", { class: "issuance-dd" },
        mintedEl,
        el("span", { class: "issuance-sub" }, "100% earned from Epoch 0"),
      ),
    ),
  );

  const feeSplit = el("div", { class: "fee-split", "data-fee-split": "" },
    el("div", { class: "fee-split-head" },
      el("span", { class: "fee-split-title" }, icon("scales", "i i-sm"), "Fee split"),
      el("span", { class: "fee-split-note" }, "Every transaction fee"),
    ),
    el("div", {
      class: "fee-bar",
      role: "img",
      "aria-label": "Fee split: 70% Nodes, 15% Endurance, 15% Burned",
    },
      el("span", { class: "fee-seg fee-seg-nodes" }),
      el("span", { class: "fee-seg fee-seg-endurance" }),
      el("span", { class: "fee-seg fee-seg-burn" }),
    ),
    el("ul", { class: "fee-legend" },
      el("li", { class: "fee-legend-item" },
        el("span", { class: "fee-dot fee-dot-nodes", "aria-hidden": "true" }),
        el("span", { class: "fee-legend-pct" }, "70%"),
        el("span", { class: "fee-legend-label" }, "Nodes"),
      ),
      el("li", { class: "fee-legend-item" },
        el("span", { class: "fee-dot fee-dot-endurance", "aria-hidden": "true" }),
        el("span", { class: "fee-legend-pct" }, "15%"),
        el("span", { class: "fee-legend-label" }, "Endurance"),
      ),
      el("li", { class: "fee-legend-item" },
        el("span", { class: "fee-dot fee-dot-burn", "aria-hidden": "true" }),
        el("span", { class: "fee-legend-pct" }, "15%"),
        el("span", { class: "fee-legend-label" }, "Burned"),
      ),
    ),
  );

  const root = el("div", { class: "live-uptime" },
    el("div", { class: "uptime-header" },
      el("span", { class: "uptime-live-dot", "aria-hidden": "true" }),
      el("span", { class: "uptime-kicker" }, "Mainnet uptime since genesis"),
    ),
    uptimeGrid,
    metricsGrid,
    feeSplit,
  );

  return { root, daysEl, hoursEl, minutesEl, secondsEl, cadenceEl, mintedEl };
}

function ensureMounted(container) {
  let refs = mounted.get(container);
  if (!refs || !container.contains(refs.root)) {
    refs = buildCard();
    container.replaceChildren(refs.root);
    mounted.set(container, refs);
  }
  return refs;
}

/**
 * Renders or updates the Live Mainnet Uptime, Seal Cadence & Issuance Card inside
 * `[data-mainnet-live]`. Stays hidden before `snapshot.mainnetGenesis`; once reached, mounts
 * once and updates text nodes in-place without DOM thrashing or flicker.
 */
export function renderUptimeCard(snapshot) {
  const container = $("[data-mainnet-live]");
  if (!container) return;

  const genesisMs = getGenesisMs(snapshot);
  const nowMs = Date.now();
  if (!snapshot || nowMs < genesisMs) {
    container.hidden = true;
    return;
  }

  const refs = ensureMounted(container);
  const uptimeSec = Math.floor((nowMs - genesisMs) / 1000);

  updateUptimeTiles(refs, uptimeSec);
  setText(refs.cadenceEl, formatSealCadence(snapshot.epoch, uptimeSec));
  setText(refs.mintedEl, formatGrossMinted(snapshot.supply, snapshot.burned));
  container.hidden = false;
}

/**
 * Starts a 1-second ticker that updates the 4 uptime tiles (`days`, `hours`, `minutes`, `seconds`)
 * in-place while `!document.hidden`. Returns a cleanup function that stops the ticker.
 */
export function startUptimeTicker(getLatestSnapshot) {
  const tick = () => {
    if (typeof document !== "undefined" && document.hidden) return;
    const snap = typeof getLatestSnapshot === "function" ? getLatestSnapshot() : null;
    if (!snap) return;

    const container = $("[data-mainnet-live]");
    if (!container) return;

    const genesisMs = getGenesisMs(snap);
    const nowMs = Date.now();
    if (nowMs < genesisMs) {
      container.hidden = true;
      return;
    }

    const refs = mounted.get(container);
    if (!refs || !container.contains(refs.root) || container.hidden) {
      renderUptimeCard(snap);
      return;
    }

    updateUptimeTiles(refs, Math.floor((nowMs - genesisMs) / 1000));
  };

  tick();
  const intervalId = setInterval(tick, 1000);

  const onVisibilityChange = () => {
    if (!document.hidden) tick();
  };
  if (typeof document !== "undefined") {
    document.addEventListener("visibilitychange", onVisibilityChange);
  }

  return () => {
    clearInterval(intervalId);
    if (typeof document !== "undefined") {
      document.removeEventListener("visibilitychange", onVisibilityChange);
    }
  };
}
