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

// xcr-credits.net: Live Epoch & State-Root Activity Tape.
// Observes live snapshots during the visitor's session and renders a calm, CSP-safe ring buffer
// of epoch seals, finalized transaction bursts, and ledger state-root transitions.
import { $$, el, fmtInt, utc } from "./ui.js";

const MAX_EVENTS = 8;

const events = [];
let lastEpoch = null;
let lastTx = null;
let lastSupply = null;
let lastStateRoot = null;
let totalObserved = 0;
let nextEventId = 1;

function toBigIntOrNull(v) {
  if (v === null || v === undefined) return null;
  if (typeof v === "bigint") return v >= 0n ? v : null;
  if (typeof v === "number") return Number.isSafeInteger(v) && v >= 0 ? BigInt(v) : null;
  if (typeof v === "string") {
    const s = v.trim();
    if (/^[0-9]+$/.test(s)) return BigInt(s);
  }
  return null;
}

function toValidDate(value, fallback) {
  if (value instanceof Date && Number.isFinite(value.getTime())) return value;
  if (typeof value === "number" && Number.isFinite(value)) {
    const d = new Date(value);
    if (Number.isFinite(d.getTime())) return d;
  }
  if (typeof value === "string" && value.length > 0) {
    const d = new Date(value);
    if (Number.isFinite(d.getTime())) return d;
  }
  return fallback;
}

function parseTimestamp(raw) {
  if (!raw) return NaN;
  if (/^[0-9]+$/.test(raw)) return Number(raw);
  return Date.parse(raw);
}

/** Exact fixed-point BigInt difference for XCR decimal strings (e.g. "+100 XCR", "+99.85 XCR"). */
function diffSupply(prevStr, curStr) {
  if (typeof prevStr !== "string" || typeof curStr !== "string") return null;
  const mA = /^([0-9]+)(?:\.([0-9]+))?$/.exec(prevStr.trim());
  const mB = /^([0-9]+)(?:\.([0-9]+))?$/.exec(curStr.trim());
  if (!mA || !mB) return null;

  const fracA = mA[2] || "";
  const fracB = mB[2] || "";
  const scale = Math.max(fracA.length, fracB.length);
  const valA = BigInt(mA[1] + fracA.padEnd(scale, "0"));
  const valB = BigInt(mB[1] + fracB.padEnd(scale, "0"));
  const delta = valB - valA;
  if (delta === 0n) return null;

  const sign = delta > 0n ? "+" : "-";
  const abs = delta > 0n ? delta : -delta;
  const unit = 10n ** BigInt(scale);
  const intPart = abs / unit;
  const fracRaw = scale > 0 ? (abs % unit).toString().padStart(scale, "0").replace(/0+$/, "") : "";
  return `${sign}${fmtInt(intPart)}${fracRaw ? `.${fracRaw}` : ""} XCR`;
}

function truncateRoot(hex) {
  if (typeof hex !== "string" || !hex) return "–";
  if (hex.length <= 17) return hex;
  return `${hex.slice(0, 8)}\u2026${hex.slice(-8)}`;
}

function formatRelativeAge(tsMs, nowMs = Date.now()) {
  const sec = Math.max(0, (nowMs - tsMs) / 1000);
  if (sec < 5) return "just now";
  if (sec < 90) return `${Math.floor(sec)}s ago`;
  const min = Math.round(sec / 60);
  if (min < 90) return `${min}m ago`;
  const hr = Math.round(min / 60);
  if (hr < 48) return `${hr}h ago`;
  return `${Math.round(hr / 24)}d ago`;
}

function buildBadges(ev) {
  const badges = [];
  if (ev.kind === "current") {
    badges.push(el("span", { class: "tape-badge tape-badge--emerald" }, ev.label));
    return badges;
  }
  if (ev.kind === "seal") {
    if (ev.supplyDelta) {
      badges.push(el("span", { class: "tape-badge tape-badge--emerald" }, ev.supplyDelta));
    }
    if (ev.txDelta > 0n) {
      badges.push(el("span", { class: "tape-badge tape-badge--blue" }, `+${fmtInt(ev.txDelta)} tx`));
    }
    if (badges.length === 0) {
      badges.push(el("span", { class: "tape-badge tape-badge--emerald" }, ev.label));
    }
    return badges;
  }
  if (ev.kind === "tx") {
    badges.push(el("span", { class: "tape-badge tape-badge--blue" }, `+${fmtInt(ev.txDelta)} tx`));
    return badges;
  }
  badges.push(el("span", { class: "tape-badge tape-badge--blue" }, ev.label));
  return badges;
}

function buildRow(ev, explorerBase, isFresh, nowMs) {
  const tsMs = ev.observedAt.getTime();
  const rowCls = isFresh ? "tape-row is-new" : "tape-row";
  const dotCls = `tape-dot tape-dot--${ev.kind}`;
  const href = `${explorerBase}?q=${encodeURIComponent(String(ev.epoch))}`;

  const left = el(
    "span",
    { class: "tape-left" },
    el("span", { class: dotCls, "aria-hidden": "true" }),
    el("strong", { class: "tape-epoch" }, `Epoch #${fmtInt(ev.epoch)}`),
    ...buildBadges(ev),
  );

  const middle = el(
    "span",
    {
      class: "tape-root",
      title: ev.stateRoot ? `State root ${ev.stateRoot}` : null,
    },
    truncateRoot(ev.stateRoot),
  );

  const right = el(
    "time",
    {
      class: "tape-age",
      "data-tape-ts": String(tsMs),
      datetime: ev.observedAt.toISOString(),
      title: utc(ev.observedAt),
    },
    formatRelativeAge(tsMs, nowMs),
  );

  return el("li", { class: "tape-item" }, el("a", { class: rowCls, href }, left, middle, right));
}

function renderTape(freshId = null) {
  if (typeof document === "undefined") return;
  const nowMs = Date.now();

  for (const container of $$("[data-live-tape]")) {
    container.classList.remove("skeleton");
    container.removeAttribute("aria-busy");
    const explorerBase = container.dataset.explorerBase ?? "explorer/";
    const items = events.map((ev) => buildRow(ev, explorerBase, freshId !== null && ev.id === freshId, nowMs));

    if (container.tagName === "OL" || container.tagName === "UL") {
      container.classList.add("tape-list");
      container.replaceChildren(...items);
    } else {
      container.replaceChildren(el("ol", { class: "tape-list" }, ...items));
    }
  }

  const countText = totalObserved === 1
    ? "1 observed"
    : `${fmtInt(totalObserved)} observed this session`;
  for (const node of $$("[data-tape-count]")) {
    node.classList.remove("skeleton");
    node.removeAttribute("aria-busy");
    if (node.textContent !== countText) node.textContent = countText;
  }
}

function pushEvent(entry) {
  events.unshift(entry);
  if (events.length > MAX_EVENTS) events.length = MAX_EVENTS;
  totalObserved += 1;
}

/**
 * Records a live network snapshot into the session ring buffer (max 8 entries) and updates
 * `[data-live-tape]` and `[data-tape-count]` whenever an epoch seal, tx burst, or state-root
 * change is observed.
 */
export function recordSnapshotEvent(snapshot) {
  if (!snapshot || !snapshot.online || snapshot.epoch === null || snapshot.epoch === undefined) {
    return;
  }
  const epoch = Number(snapshot.epoch);
  if (!Number.isSafeInteger(epoch) || epoch < 0) return;

  const curTx = toBigIntOrNull(snapshot.finalizedTx);
  const curSupply = typeof snapshot.supply === "string" ? snapshot.supply : null;
  const curRoot = typeof snapshot.stateRoot === "string" && snapshot.stateRoot ? snapshot.stateRoot : null;

  if (lastEpoch === null) {
    const observedAt = toValidDate(snapshot.epochChangedAt, toValidDate(snapshot.generatedAt, new Date()));
    const entry = {
      id: nextEventId++,
      kind: "current",
      label: "Latest seal",
      epoch,
      stateRoot: curRoot,
      observedAt,
      txDelta: 0n,
      supplyDelta: null,
      txTotal: curTx,
    };
    pushEvent(entry);
    lastEpoch = epoch;
    lastTx = curTx;
    lastSupply = curSupply;
    lastStateRoot = curRoot;
    renderTape(null);
    return;
  }

  // Ignore out-of-order snapshots (e.g., transient fallback from live gateway to periodic snapshot).
  if (epoch < lastEpoch) {
    tickTapeAges();
    return;
  }

  if (epoch > lastEpoch) {
    const txDelta = curTx !== null && lastTx !== null && curTx > lastTx ? curTx - lastTx : 0n;
    const supplyDelta = diffSupply(lastSupply, curSupply);
    const observedAt = toValidDate(snapshot.epochChangedAt, new Date());
    const entry = {
      id: nextEventId++,
      kind: "seal",
      label: "Epoch sealed",
      epoch,
      stateRoot: curRoot,
      observedAt,
      txDelta,
      supplyDelta,
      txTotal: curTx,
    };
    pushEvent(entry);
    lastEpoch = epoch;
    if (curTx !== null) lastTx = curTx;
    if (curSupply !== null) lastSupply = curSupply;
    if (curRoot !== null) lastStateRoot = curRoot;
    renderTape(entry.id);
    return;
  }

  // Same epoch: guard against stale tx counter regressions while detecting tx bursts or root updates.
  if (curTx !== null && lastTx !== null && curTx < lastTx) {
    tickTapeAges();
    return;
  }

  const txIncreased = curTx !== null && lastTx !== null && curTx > lastTx;
  const rootChanged = curRoot !== null && lastStateRoot !== null && curRoot !== lastStateRoot;

  if (txIncreased || rootChanged) {
    const txDelta = txIncreased ? curTx - lastTx : 0n;
    const entry = {
      id: nextEventId++,
      kind: txIncreased ? "tx" : "state",
      label: txIncreased ? `+${fmtInt(txDelta)} tx` : "State updated",
      epoch,
      stateRoot: curRoot ?? lastStateRoot,
      observedAt: new Date(),
      txDelta,
      supplyDelta: null,
      txTotal: curTx ?? lastTx,
    };
    pushEvent(entry);
    if (curTx !== null) lastTx = curTx;
    if (curSupply !== null) lastSupply = curSupply;
    if (curRoot !== null) lastStateRoot = curRoot;
    renderTape(entry.id);
    return;
  }

  if (lastTx === null && curTx !== null) lastTx = curTx;
  if (lastSupply === null && curSupply !== null) lastSupply = curSupply;
  if (lastStateRoot === null && curRoot !== null) lastStateRoot = curRoot;
  tickTapeAges();
}

/**
 * Refreshes every `<time data-tape-ts="...">` inside `[data-live-tape]` in place without
 * re-rendering the list. Designed to be called once per second.
 */
export function tickTapeAges() {
  if (typeof document === "undefined") return;
  const nowMs = Date.now();
  for (const node of $$("[data-live-tape] time[data-tape-ts]")) {
    const tsMs = parseTimestamp(node.dataset.tapeTs);
    if (!Number.isFinite(tsMs)) continue;
    const next = formatRelativeAge(tsMs, nowMs);
    if (node.textContent !== next) node.textContent = next;
  }
}
