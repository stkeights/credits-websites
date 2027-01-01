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

// xcr-credits.net: live 1-second pulse indicator and 60-second epoch seal progress bar.
// Strictly CSP-safe: uses classes and native <progress> attributes only, never inline CSS.

const EPOCH_CADENCE_S = 60;
const SEAL_PULSE_MS = 900;

let lastEpoch = null;
let tickerId = null;
let visibilityHandler = null;
const sealedTimers = new WeakMap();

function getElapsedSeconds(snapshot) {
  if (!snapshot || !snapshot.epochChangedAt) return null;
  const ts = snapshot.epochChangedAt instanceof Date
    ? snapshot.epochChangedAt.getTime()
    : new Date(snapshot.epochChangedAt).getTime();
  if (!Number.isFinite(ts)) return null;
  return Math.max(0, Math.floor((Date.now() - ts) / 1000));
}

function formatProgressLabel(snapshot, elapsed) {
  if (!snapshot.online) return "Network offline";
  if (elapsed === null) return "60s seal cadence";
  if (elapsed < EPOCH_CADENCE_S) {
    return `${elapsed}s / ${EPOCH_CADENCE_S}s · ~${EPOCH_CADENCE_S - elapsed}s to next seal`;
  }
  if (elapsed < EPOCH_CADENCE_S * 2) {
    return `${elapsed}s · sealing next epoch…`;
  }
  return `${Math.floor(elapsed / 60)}m ${elapsed % 60}s since last seal`;
}

function pillState(snapshot) {
  if (!snapshot.online) return { cls: "is-offline", label: "Offline" };
  if (snapshot.source === "fallback") return { cls: "is-fallback", label: "Snapshot · 60s" };
  return { cls: "is-live", label: "Live · 1s" };
}

function updateLivePills(snapshot) {
  const { cls, label } = pillState(snapshot);
  const targets = document.querySelectorAll('[data-live="live-pill"]');

  for (const host of targets) {
    host.classList.remove("skeleton");
    host.removeAttribute("aria-busy");

    // Reuse an existing .live-pill node when present so the CSS dot animation never resets each second.
    let pill = host.firstElementChild;
    if (!pill || !pill.classList.contains("live-pill")) {
      pill = document.createElement("span");
      pill.className = "live-pill";
      const dot = document.createElement("span");
      dot.className = "live-dot";
      dot.setAttribute("aria-hidden", "true");
      pill.append(dot, document.createTextNode(label));
      host.replaceChildren(pill);
    }

    pill.classList.toggle("is-live", cls === "is-live");
    pill.classList.toggle("is-fallback", cls === "is-fallback");
    pill.classList.toggle("is-offline", cls === "is-offline");

    const textNode = pill.lastChild;
    if (textNode && textNode.nodeType === Node.TEXT_NODE) {
      if (textNode.nodeValue !== label) textNode.nodeValue = label;
    } else {
      pill.append(document.createTextNode(label));
    }
  }
}

function ensureProgressElements(container) {
  container.classList.remove("skeleton");
  container.removeAttribute("aria-busy");
  container.classList.add("epoch-progress");

  let bar = container.querySelector("progress.epoch-bar") || container.querySelector("progress");
  if (!bar) {
    bar = document.createElement("progress");
    bar.className = "epoch-bar";
    bar.max = EPOCH_CADENCE_S;
    bar.value = 0;
    bar.setAttribute("aria-label", "Epoch seal progress");
    container.prepend(bar);
  } else {
    bar.classList.add("epoch-bar");
    if (bar.max !== EPOCH_CADENCE_S) bar.max = EPOCH_CADENCE_S;
  }

  let label = container.querySelector(".epoch-bar-label");
  if (!label) {
    label = document.createElement("span");
    label.className = "epoch-bar-label";
    container.append(label);
  }

  return { bar, label };
}

/**
 * Updates every `[data-epoch-progress]` container's native `<progress>` bar and countdown label.
 */
export function updateProgress(snapshot) {
  if (!snapshot || typeof document === "undefined") return;
  const containers = document.querySelectorAll("[data-epoch-progress]");
  if (containers.length === 0) return;

  const elapsed = getElapsedSeconds(snapshot);
  const online = Boolean(snapshot.online);
  const value = !online || elapsed === null ? 0 : Math.min(elapsed, EPOCH_CADENCE_S);
  const isSealing = online && elapsed !== null && elapsed >= EPOCH_CADENCE_S;
  const isStalled = Boolean(snapshot.epochStalled);
  const text = formatProgressLabel(snapshot, elapsed);

  for (const container of containers) {
    const { bar, label } = ensureProgressElements(container);
    if (bar.value !== value) bar.value = value;
    bar.setAttribute("aria-valuetext", text);

    bar.classList.toggle("is-sealing", isSealing);
    bar.classList.toggle("is-stalled", isStalled);
    bar.classList.toggle("is-offline", !online);

    container.classList.toggle("is-sealing", isSealing);
    container.classList.toggle("is-stalled", isStalled);
    container.classList.toggle("is-offline", !online);

    if (label.textContent !== text) label.textContent = text;
  }
}

function pulseSealedContainers() {
  const containers = document.querySelectorAll("[data-epoch-progress]");
  for (const container of containers) {
    const existing = sealedTimers.get(container);
    if (existing) clearTimeout(existing);
    container.classList.add("epoch-just-sealed");
    const id = setTimeout(() => {
      container.classList.remove("epoch-just-sealed");
      sealedTimers.delete(container);
    }, SEAL_PULSE_MS);
    sealedTimers.set(container, id);
  }
}

/**
 * Renders the live source pill (`[data-live="live-pill"]`) and 60s epoch seal progress bar
 * (`[data-epoch-progress]`), pulsing `.epoch-just-sealed` whenever `snapshot.epoch` advances.
 */
export function renderEpochPulse(snapshot) {
  if (!snapshot || typeof document === "undefined") return;

  updateLivePills(snapshot);
  updateProgress(snapshot);

  const hasEpoch = typeof snapshot.epoch === "number" && Number.isFinite(snapshot.epoch);
  if (hasEpoch) {
    if (lastEpoch !== null && snapshot.epoch > lastEpoch) {
      pulseSealedContainers();
    }
    lastEpoch = snapshot.epoch;
  }
}

/**
 * Starts a 1-second interval that keeps `[data-epoch-progress]` ticking smoothly between epoch
 * transitions whenever a snapshot is available and the tab is visible.
 */
export function startEpochTicker(getLatestSnapshot) {
  if (typeof getLatestSnapshot !== "function" || typeof document === "undefined") return null;

  if (tickerId !== null) {
    clearInterval(tickerId);
    tickerId = null;
  }
  if (visibilityHandler !== null) {
    document.removeEventListener("visibilitychange", visibilityHandler);
    visibilityHandler = null;
  }

  const tick = () => {
    if (document.hidden) return;
    const latest = getLatestSnapshot();
    if (latest) updateProgress(latest);
  };

  tickerId = setInterval(tick, 1000);
  visibilityHandler = () => {
    if (!document.hidden) tick();
  };
  document.addEventListener("visibilitychange", visibilityHandler);

  return tickerId;
}
