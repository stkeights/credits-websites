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
// :=================#####=================#####=================:  Copyright (c) 2026-2027 Credits    //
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

// xcr-credits.net home: network health, aggregate network totals, latest epoch, live stream, and mainnet uptime.
import { $, $$, el, icon, fill, showTileWhen, fmtInt, amountNodes, renderHealth, startLive, startCountdown, statusChip, longDate } from "./ui.js";
import { renderEpochPulse, startEpochTicker } from "./live-epoch.js";
import { renderUptimeCard, startUptimeTicker } from "./live-uptime.js";
import { recordSnapshotEvent, tickTapeAges } from "./live-tape.js";
import { stateRootWithCopy, flashOnChange } from "./live-polish.js";

let genesis = new Date("2027-01-01T00:00:00Z");
let latestSnapshot = null;
let lastStateRootKey = null;

function render(s) {
  latestSnapshot = s;
  genesis = s.mainnetGenesis;
  renderHealth(s);
  fill("epoch", fmtInt(s.epoch));
  fill("epoch-status", s.epoch === null
    ? statusChip("down", "Offline")
    : (s.epochStalled ? statusChip("warn", "Delayed") : statusChip("ok", "Confirmed")));
  fill("supply", ...amountNodes(s.supply));
  fill("burned", ...amountNodes(s.burned));
  fill("tx-count", fmtInt(s.finalizedTx));
  showTileWhen("tx-count", s.finalizedTx > 0);
  fill("active-miners", fmtInt(s.activeMiners));
  showTileWhen("active-miners", s.activeMiners !== null && s.activeMiners > 0);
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
  fill("genesis", longDate(s.mainnetGenesis));
  for (const a of $$('[data-live-href="epoch-link"]')) a.href = s.epoch === null ? "explorer/" : `explorer/?q=${s.epoch}`;

  // Flash counters subtly when live figures actually advance
  if (s.online) {
    if (s.epoch !== null) flashOnChange("epoch", s.epoch);
    if (s.supply !== null) flashOnChange("supply", s.supply);
    if (s.burned !== null) flashOnChange("burned", s.burned);
    if (s.finalizedTx !== null) flashOnChange("tx-count", s.finalizedTx);
    if (s.activeMiners !== null && s.activeMiners > 0) flashOnChange("active-miners", s.activeMiners);
    if (s.stateRoot) flashOnChange("state-root", s.stateRoot);
  }

  // Post-genesis: swap static countdown wrapper for live uptime & issuance card
  const postGenesis = Date.now() >= s.mainnetGenesis.getTime();
  const cdWrap = $("[data-countdown-wrap]");
  if (cdWrap) cdWrap.hidden = postGenesis;
  const mainnetTitle = $("#mainnet-title");
  if (mainnetTitle && postGenesis) mainnetTitle.textContent = "Mainnet uptime & issuance";

  renderEpochPulse(s);
  renderUptimeCard(s);
  recordSnapshotEvent(s);
}

async function loadNetworkAdvisory() {
  const mount = $("[data-network-advisory]");
  if (!mount) return;
  try {
    const res = await fetch("status/summary.json", { cache: "no-store" });
    if (!res.ok) return;
    const data = await res.json();
    const b = data && data.banner;
    if (!b || !b.show) {
      mount.hidden = true;
      return;
    }
    const cls = b.level === "danger" ? "banner danger" : b.level === "warning" ? "banner warning" : "banner";
    const ico = b.level === "danger" ? "x-circle" : b.level === "warning" ? "warning" : "info";
    const actions = [
      el("a", { class: "btn btn-outline btn-sm", href: b.href || "status/" }, b.link_text || "View status & advisories"),
    ];
    if (b.funds_safe) {
      actions.push(el("span", { class: "chip success" }, icon("shield-check", "i i-sm"), "Funds 100% safe"));
    }
    mount.replaceChildren(
      el(
        "div",
        { class: cls, role: "note" },
        icon(ico),
        el(
          "div",
          {},
          el("strong", {}, b.title || "Network advisory"),
          el("p", {}, b.detail || ""),
          el("div", { class: "advisory-actions" }, ...actions)
        )
      )
    );
    mount.hidden = false;
  } catch {
    // Advisory banner stays cleanly hidden if summary.json is unavailable.
  }
}

loadNetworkAdvisory();
startLive(render);
startCountdown(() => genesis);
startEpochTicker(() => latestSnapshot);
startUptimeTicker(() => latestSnapshot);
setInterval(tickTapeAges, 1000);
