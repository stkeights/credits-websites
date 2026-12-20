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

// xcr-credits.org: small progressive enhancements. Every page works without this file.
(function () {
  "use strict";

  // The docs contents list is collapsed on narrow screens and open beside the text on wide ones.
  var wide = window.matchMedia("(min-width: 1000px)");
  function syncToc() {
    var tocs = document.querySelectorAll("details[data-open-wide]");
    for (var i = 0; i < tocs.length; i++) tocs[i].open = wide.matches;
  }
  syncToc();
  if (wide.addEventListener) wide.addEventListener("change", syncToc);

  // Close the contents list after following a link in it on narrow screens.
  document.addEventListener("click", function (ev) {
    var link = ev.target.closest && ev.target.closest("details[data-open-wide] a");
    if (link && !wide.matches) link.closest("details").open = false;
  });

  // The theme toggle reports its state.
  var root = document.documentElement;
  function isDark() {
    var set = root.getAttribute("data-theme");
    if (set) return set === "dark";
    return window.matchMedia("(prefers-color-scheme: dark)").matches;
  }
  var toggles = document.querySelectorAll("[data-theme-toggle]");
  for (var t = 0; t < toggles.length; t++) toggles[t].setAttribute("aria-pressed", String(isDark()));

  // The header menu closes with Escape and when clicking outside it.
  var menu = document.querySelector(".nav-menu");
  if (menu) {
    document.addEventListener("keydown", function (ev) {
      if (ev.key === "Escape" && menu.open) {
        menu.open = false;
        menu.querySelector("summary").focus();
      }
    });
    document.addEventListener("click", function (ev) {
      if (menu.open && !menu.contains(ev.target)) menu.open = false;
    });
  }

  // Proof of claims: filter by category, proof tier and free-text query.
  var claimsRoot = document.querySelector("[data-claims-filter]");
  if (claimsRoot) {
    var searchInput = claimsRoot.querySelector("[data-claims-search]");
    var statusEl = claimsRoot.querySelector("[data-claims-status]");
    var resetBtn = claimsRoot.querySelector("[data-claims-reset]");
    var catBtns = claimsRoot.querySelectorAll("[data-claims-cat]");
    var proofBtns = claimsRoot.querySelectorAll("[data-claims-proof]");
    var cards = document.querySelectorAll("[data-claims-list] .claim-card");
    var emptyEl = document.querySelector("[data-claims-empty]");
    var activeCat = "all";
    var activeProof = "all";
    var total = cards.length;

    function applyClaimsFilter() {
      var q = searchInput ? searchInput.value.trim().toLowerCase() : "";
      var terms = q ? q.split(/\s+/) : [];
      var shown = 0;
      for (var i = 0; i < cards.length; i++) {
        var card = cards[i];
        var okCat = activeCat === "all" || card.getAttribute("data-cat") === activeCat;
        var okProof = activeProof === "all" || card.getAttribute("data-proof") === activeProof;
        var okText = true;
        if (terms.length > 0) {
          var hay = card.getAttribute("data-search") || "";
          for (var j = 0; j < terms.length; j++) {
            if (hay.indexOf(terms[j]) === -1) {
              okText = false;
              break;
            }
          }
        }
        var visible = okCat && okProof && okText;
        card.hidden = !visible;
        if (visible) shown++;
      }
      if (statusEl) statusEl.textContent = "Showing " + shown + " of " + total + " claims";
      if (emptyEl) emptyEl.hidden = shown > 0;
      if (resetBtn) resetBtn.hidden = activeCat === "all" && activeProof === "all" && !q;
    }

    function setActive(btns, attr, val) {
      for (var i = 0; i < btns.length; i++) {
        var on = btns[i].getAttribute(attr) === val;
        btns[i].setAttribute("aria-pressed", String(on));
        btns[i].classList.toggle("is-active", on);
      }
    }

    for (var c = 0; c < catBtns.length; c++) {
      catBtns[c].addEventListener("click", function () {
        activeCat = this.getAttribute("data-claims-cat") || "all";
        setActive(catBtns, "data-claims-cat", activeCat);
        applyClaimsFilter();
      });
    }
    for (var p = 0; p < proofBtns.length; p++) {
      proofBtns[p].addEventListener("click", function () {
        activeProof = this.getAttribute("data-claims-proof") || "all";
        setActive(proofBtns, "data-claims-proof", activeProof);
        applyClaimsFilter();
      });
    }
    if (searchInput) {
      var timer = null;
      searchInput.addEventListener("input", function () {
        clearTimeout(timer);
        timer = setTimeout(applyClaimsFilter, 60);
      });
      searchInput.addEventListener("keydown", function (ev) {
        if (ev.key === "Escape" && searchInput.value) {
          searchInput.value = "";
          applyClaimsFilter();
        }
      });
    }
    if (resetBtn) {
      resetBtn.addEventListener("click", function () {
        activeCat = "all";
        activeProof = "all";
        if (searchInput) searchInput.value = "";
        setActive(catBtns, "data-claims-cat", "all");
        setActive(proofBtns, "data-claims-proof", "all");
        applyClaimsFilter();
      });
    }
  }
})();
