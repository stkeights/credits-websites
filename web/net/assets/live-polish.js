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

// xcr-credits.net: one-click copy for 256-bit ledger state roots and subtle live-value change
// highlight flashes. Strict CSP compliant (no inline styles or element.style mutations).
import { el, $$, hashNode } from "./ui.js";

const SVG_NS = "http://www.w3.org/2000/svg";
const COPIED_MS = 1800;
const FLASH_MS = 950;

let copyDelegationReady = false;
const copiedTimers = new WeakMap();
const lastValues = new Map();
const flashTimers = new WeakMap();

function svgEl(tag, attrs = {}) {
  const node = document.createElementNS(SVG_NS, tag);
  for (const [k, v] of Object.entries(attrs)) {
    node.setAttribute(k, String(v));
  }
  return node;
}

function copyIcon() {
  const svg = svgEl("svg", {
    class: "copy-root-ico copy-root-ico-copy",
    viewBox: "0 0 16 16",
    width: 14,
    height: 14,
    fill: "none",
    stroke: "currentColor",
    "stroke-width": "1.5",
    "stroke-linecap": "round",
    "stroke-linejoin": "round",
    "aria-hidden": "true",
    focusable: "false",
  });
  svg.append(
    svgEl("rect", { x: 5.5, y: 5.5, width: 8, height: 8, rx: 1.5 }),
    svgEl("path", { d: "M10.5 5.5V3.5A1.5 1.5 0 0 0 9 2H3.5A1.5 1.5 0 0 0 2 3.5V9a1.5 1.5 0 0 0 1.5 1.5h2" }),
  );
  return svg;
}

function checkIcon() {
  const svg = svgEl("svg", {
    class: "copy-root-ico copy-root-ico-check",
    viewBox: "0 0 16 16",
    width: 14,
    height: 14,
    fill: "none",
    stroke: "currentColor",
    "stroke-width": "1.75",
    "stroke-linecap": "round",
    "stroke-linejoin": "round",
    "aria-hidden": "true",
    focusable: "false",
  });
  svg.append(svgEl("path", { d: "M3.25 8.5 6.5 11.75 13 4.75" }));
  return svg;
}

async function copyText(text) {
  if (typeof navigator !== "undefined" && navigator.clipboard && typeof navigator.clipboard.writeText === "function") {
    try {
      await navigator.clipboard.writeText(text);
      return true;
    } catch {
      // Fall back to execCommand when clipboard permission or secure context is unavailable.
    }
  }
  if (typeof document === "undefined" || !document.body) return false;
  const prevFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  const ta = el("textarea", {
    class: "copy-fallback-input",
    readonly: true,
    tabindex: "-1",
    "aria-hidden": "true",
  });
  ta.value = text;
  document.body.appendChild(ta);
  let ok = false;
  try {
    ta.focus({ preventScroll: true });
    ta.select();
    ta.setSelectionRange(0, text.length);
    ok = document.execCommand("copy");
  } catch {
    ok = false;
  } finally {
    ta.remove();
    if (prevFocus && prevFocus.isConnected) {
      prevFocus.focus({ preventScroll: true });
    }
  }
  return ok;
}

function setCopiedFeedback(btn) {
  const prevTimer = copiedTimers.get(btn);
  if (prevTimer) clearTimeout(prevTimer);

  btn.classList.add("is-copied");
  btn.setAttribute("aria-label", "Copied ledger state root");
  const label = btn.querySelector(".copy-root-label");
  if (label) label.textContent = "Copied";

  const timer = setTimeout(() => {
    copiedTimers.delete(btn);
    btn.classList.remove("is-copied");
    btn.setAttribute("aria-label", "Copy ledger state root");
    const currentLabel = btn.querySelector(".copy-root-label");
    if (currentLabel) currentLabel.textContent = "Copy";
  }, COPIED_MS);
  copiedTimers.set(btn, timer);
}

// One-time delegated click handler so nodes cloned by ui.js fill() via cloneNode(true) always work.
function initCopyDelegation() {
  if (copyDelegationReady || typeof document === "undefined") return;
  copyDelegationReady = true;
  document.addEventListener("click", (ev) => {
    const target = ev.target instanceof Element ? ev.target : ev.target?.parentElement;
    const btn = target ? target.closest("button.copy-root-btn[data-copy-hex]") : null;
    if (!btn) return;
    const hex = btn.getAttribute("data-copy-hex");
    if (!hex) return;
    copyText(hex).then((ok) => {
      if (ok) setCopiedFeedback(btn);
    });
  });
}

export function stateRootWithCopy(hex) {
  initCopyDelegation();
  const value = String(hex ?? "");
  const btn = el(
    "button",
    {
      type: "button",
      class: "copy-root-btn",
      "aria-label": "Copy ledger state root",
      title: "Copy full 256-bit state root",
      "data-copy-hex": value,
    },
    copyIcon(),
    checkIcon(),
    el("span", { class: "copy-root-label" }, "Copy"),
  );
  return el("span", { class: "root-copy-wrap" }, hashNode(value), btn);
}

function escapeAttrValue(value) {
  const s = String(value);
  if (typeof CSS !== "undefined" && typeof CSS.escape === "function") return CSS.escape(s);
  return s.replace(/["\\]/g, "\\$&");
}

function triggerFlash(node, cls, durationMs) {
  let map = flashTimers.get(node);
  if (!map) {
    map = new Map();
    flashTimers.set(node, map);
  }
  const existing = map.get(cls);
  if (existing) clearTimeout(existing);

  node.classList.remove(cls);
  // Force reflow so rapid consecutive ticks cleanly restart the keyframe animation.
  void node.offsetWidth;
  node.classList.add(cls);

  const timer = setTimeout(() => {
    node.classList.remove(cls);
    const current = flashTimers.get(node);
    if (current && current.get(cls) === timer) {
      current.delete(cls);
    }
  }, durationMs);
  map.set(cls, timer);
}

export function flashOnChange(name, valueKey) {
  const key = String(valueKey);
  if (!lastValues.has(name)) {
    lastValues.set(name, key);
    return false;
  }
  if (lastValues.get(name) === key) {
    return false;
  }
  lastValues.set(name, key);

  if (typeof document === "undefined") return true;
  const nodes = $$(`[data-live="${escapeAttrValue(name)}"]`);
  const cards = new Set();
  for (const node of nodes) {
    triggerFlash(node, "live-changed", FLASH_MS);
    const card = node.closest(".stat, .hs-stat");
    if (card) cards.add(card);
  }
  for (const card of cards) {
    triggerFlash(card, "stat-flash", FLASH_MS);
  }
  return true;
}
