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

// Credits sites: Smoked Gunmetal default dark theme + cross-site light/dark & motion sync +
// ambient ∀ & crypto/math glyph rain (disabled by default on consumer-facing xcr-credits.com).
// - Smooth sub-pixel continuous downward ∀ head movement (no GPU shadowBlur).
// - Live prefers-reduced-motion listener + WCAG 2.2.2 Pause/Play ambient motion control.
// - Zero-cookie cross-site theme & motion handoff across xcr-credits.{com,org,dev,net} via URL fragment.
(function () {
  var THEME_KEY = "xcr-theme";
  var MOTION_KEY = "xcr-motion";
  var SITES = {
    "xcr-credits.com": 1,
    "xcr-credits.org": 1,
    "xcr-credits.dev": 1,
    "xcr-credits.net": 1
  };
  var SVG_NS = "http://www.w3.org/2000/svg";
  var root = document.documentElement;
  var pendingAnchor = "";

  // Read optional incoming cross-site theme/motion handoff from location.hash synchronously before first paint.
  var incomingTheme = "";
  var incomingMotion = "";
  try {
    var rawHash = window.location && window.location.hash ? window.location.hash : "";
    if (rawHash.length > 1) {
      var parts = rawHash.slice(1).split("&");
      var kept = [];
      var changed = false;
      for (var p = 0; p < parts.length; p++) {
        var seg = parts[p];
        var tm = seg.match(/^xcr-theme=(light|dark)$/i);
        var mm = seg.match(/^xcr-motion=(paused|playing)$/i);
        if (tm) {
          incomingTheme = tm[1].toLowerCase();
          changed = true;
        } else if (mm) {
          incomingMotion = mm[1].toLowerCase();
          changed = true;
        } else if (seg.length > 0) {
          kept.push(seg);
        }
      }
      if (changed) {
        var cleanHash = kept.length ? "#" + kept.join("&") : "";
        if (kept.length) pendingAnchor = kept[0];
        if (window.history && typeof window.history.replaceState === "function") {
          window.history.replaceState(null, "", window.location.pathname + window.location.search + cleanHash);
        }
      }
    }
  } catch (e) {}

  function readWindowNamePrefs() {
    try {
      var n = window.name || "";
      if (n.indexOf("xcr-prefs:") !== 0) return {};
      return JSON.parse(n.slice(10)) || {};
    } catch (e) {
      return {};
    }
  }

  function writeWindowNamePrefs(theme, motion) {
    try {
      var cur = window.name || "";
      if (cur && cur.indexOf("xcr-prefs:") !== 0) return;
      var obj = { theme: theme };
      if (motion === "paused" || motion === "playing") obj.motion = motion;
      window.name = "xcr-prefs:" + JSON.stringify(obj);
    } catch (e) {}
  }

  function syncColorSchemeMeta(theme) {
    try {
      var meta = document.querySelector('meta[name="color-scheme"]');
      if (meta) meta.setAttribute("content", theme);
    } catch (e) {}
  }

  var namePrefs = readWindowNamePrefs();
  var motionPref = "";

  try {
    var resolved = "dark";
    if (incomingTheme === "light" || incomingTheme === "dark") {
      resolved = incomingTheme;
      localStorage.setItem(THEME_KEY, incomingTheme);
    } else {
      var saved = localStorage.getItem(THEME_KEY);
      if (saved === "light" || saved === "dark") resolved = saved;
      else if (namePrefs.theme === "light" || namePrefs.theme === "dark") resolved = namePrefs.theme;
    }
    root.setAttribute("data-theme", resolved);
    syncColorSchemeMeta(resolved);

    if (incomingMotion === "paused" || incomingMotion === "playing") {
      motionPref = incomingMotion;
      localStorage.setItem(MOTION_KEY, incomingMotion);
    } else {
      var savedMotion = localStorage.getItem(MOTION_KEY);
      if (savedMotion === "paused" || savedMotion === "playing") motionPref = savedMotion;
      else if (namePrefs.motion === "paused" || namePrefs.motion === "playing") motionPref = namePrefs.motion;
    }
    if (motionPref) root.setAttribute("data-motion", motionPref);
    writeWindowNamePrefs(resolved, motionPref);
  } catch (e) {
    var fallback = incomingTheme === "light" || incomingTheme === "dark"
      ? incomingTheme
      : (namePrefs.theme === "light" || namePrefs.theme === "dark" ? namePrefs.theme : "dark");
    root.setAttribute("data-theme", fallback);
    syncColorSchemeMeta(fallback);
    motionPref = incomingMotion || namePrefs.motion || "";
    if (motionPref) root.setAttribute("data-motion", motionPref);
  }

  function currentTheme() {
    var set = root.getAttribute("data-theme");
    return set === "light" || set === "dark" ? set : "dark";
  }

  function syncThemeButtons() {
    var isDark = currentTheme() === "dark";
    var btns = document.querySelectorAll("[data-theme-toggle]");
    for (var i = 0; i < btns.length; i++) {
      btns[i].setAttribute("aria-pressed", String(isDark));
    }
  }

  function applyTheme(next, persist) {
    if (next !== "light" && next !== "dark") return;
    root.setAttribute("data-theme", next);
    syncColorSchemeMeta(next);
    syncThemeButtons();
    if (persist) {
      try { localStorage.setItem(THEME_KEY, next); } catch (e) {}
    }
    writeWindowNamePrefs(next, motionPref);
    if (typeof window.__xcrRainRedraw === "function") window.__xcrRainRedraw();
  }

  function attachPrefsToHref(rawHref) {
    if (!rawHref) return null;
    var url;
    try {
      url = new URL(rawHref, window.location.href);
    } catch (e) {
      return null;
    }
    if ((url.protocol !== "https:" && url.protocol !== "http:") || !SITES[url.hostname]) return null;
    if (url.origin === window.location.origin) return null;
    var raw = url.hash ? url.hash.slice(1) : "";
    var segs = raw ? raw.split("&").filter(function (s) {
      return s && !/^xcr-(?:theme|motion)=/i.test(s);
    }) : [];
    segs.push("xcr-theme=" + currentTheme());
    if (motionPref === "paused" || motionPref === "playing") {
      segs.push("xcr-motion=" + motionPref);
    }
    url.hash = "#" + segs.join("&");
    return url.href;
  }

  function decorateCrossSiteLink(ev) {
    if (ev.defaultPrevented) return;
    var a = ev.target && ev.target.closest ? ev.target.closest("a[href]") : null;
    if (!a) return;
    var orig = a.getAttribute("href");
    var nextHref = attachPrefsToHref(orig);
    if (!nextHref || nextHref === orig) return;
    a.setAttribute("href", nextHref);
    setTimeout(function () {
      if (a.getAttribute("href") === nextHref) a.setAttribute("href", orig);
    }, 0);
  }

  document.addEventListener("click", function (ev) {
    var btn = ev.target && ev.target.closest ? ev.target.closest("[data-theme-toggle]") : null;
    if (btn) {
      applyTheme(currentTheme() === "dark" ? "light" : "dark", true);
      return;
    }
    var mbtn = ev.target && ev.target.closest ? ev.target.closest("[data-motion-toggle]") : null;
    if (mbtn && typeof window.__xcrMotionToggle === "function") {
      window.__xcrMotionToggle();
      return;
    }
    decorateCrossSiteLink(ev);
  });

  document.addEventListener("auxclick", function (ev) {
    if (ev.button === 1) decorateCrossSiteLink(ev);
  });

  window.addEventListener("storage", function (ev) {
    if (ev.key === THEME_KEY && (ev.newValue === "light" || ev.newValue === "dark")) {
      applyTheme(ev.newValue, false);
    } else if (ev.key === MOTION_KEY && (ev.newValue === "paused" || ev.newValue === "playing")) {
      if (typeof window.__xcrMotionApply === "function") {
        window.__xcrMotionApply(ev.newValue, false);
      }
    }
  });

  if (pendingAnchor) {
    document.addEventListener("DOMContentLoaded", function () {
      var id = pendingAnchor;
      try { id = decodeURIComponent(pendingAnchor); } catch (e) {}
      var target = document.getElementById(id);
      if (target && typeof target.scrollIntoView === "function") target.scrollIntoView();
    });
  }

  function makeMotionIcon(isPaused) {
    var svg = document.createElementNS(SVG_NS, "svg");
    svg.setAttribute("viewBox", "0 0 256 256");
    svg.setAttribute("fill", "currentColor");
    svg.setAttribute("aria-hidden", "true");
    svg.setAttribute("focusable", "false");
    var path = document.createElementNS(SVG_NS, "path");
    if (isPaused) {
      // Phosphor "play" (regular/fill silhouette): resume ambient motion
      path.setAttribute("d", "M232.4,114.49,88.32,26.35a16,16,0,0,0-16.2-.3A15.86,15.86,0,0,0,64,39.87V216.13A15.94,15.94,0,0,0,80,232a16.07,16.07,0,0,0,8.36-2.35L232.4,141.51a15.81,15.81,0,0,0,0-27ZM80,215.94V40l143.83,88Z");
    } else {
      // Phosphor "pause": pause ambient motion
      path.setAttribute("d", "M200,32H152a16,16,0,0,0-16,16V208a16,16,0,0,0,16,16h48a16,16,0,0,0,16-16V48A16,16,0,0,0,200,32Zm0,176H152V48h48ZM104,32H56A16,16,0,0,0,40,48V208a16,16,0,0,0,16,16h48a16,16,0,0,0,16-16V48A16,16,0,0,0,104,32Zm0,176H56V48h48Z");
    }
    svg.appendChild(path);
    return svg;
  }

  function isAmbientDisabled() {
    if (root && root.getAttribute("data-ambient") === "off") return true;
    if (document.body && document.body.getAttribute("data-ambient") === "off") return true;
    try {
      if (window.location && window.location.hostname === "xcr-credits.com") return true;
    } catch (e) {}
    return false;
  }

  function ensureMotionButton() {
    var existing = document.querySelectorAll("[data-motion-toggle]");
    if (existing.length > 0) return existing;
    var themeBtn = document.querySelector(".header-actions [data-theme-toggle]") || document.querySelector("[data-theme-toggle]");
    if (!themeBtn || !themeBtn.parentNode) return [];
    var btn = document.createElement("button");
    btn.className = "icon-btn motion-toggle";
    btn.setAttribute("type", "button");
    btn.setAttribute("data-motion-toggle", "");
    themeBtn.parentNode.insertBefore(btn, themeBtn);
    return [btn];
  }

  function initRain() {
    syncThemeButtons();
    if (!document.body || isAmbientDisabled()) return;
    if (document.querySelector(".xcr-rain-bg")) return;

    var canvas = document.createElement("canvas");
    canvas.className = "xcr-rain-bg";
    canvas.setAttribute("aria-hidden", "true");
    document.body.insertBefore(canvas, document.body.firstChild);

    var ctx = canvas.getContext("2d");
    if (!ctx) return;

    var LEAD = "\u2200"; // ∀ (Credits universal quantifier)
    var SYMBOLS = Array.from(
      "\u2211\u220F\u222B\u2202\u2207\u2206\u221A\u221E\u2261\u2260\u2248\u2264\u2265" +
      "\u2208\u2209\u2282\u2286\u2229\u222A\u2227\u2228\u00AC\u2295\u2297\u21D2\u21D4" +
      "\u2203\u03BB\u03C0\u03C6\u03C8\u03C9\u03A9\u03A3\u03A0\u03A6\u03A8\u2124\u211D" +
      "\u211A\u2135\u2113\u22A5\u22A2\u27E8\u27E9"
    );

    var COL_W = 22;
    var ROW_H = 20;
    var FONT_PX = 14;
    var RING = 128;
    var DEPTH_PATTERN = [0.02, 0.96, 0.28, 0.64, 0.07, 0.58, 0.92, 0.24];

    var dpr = 1;
    var cols = 0;
    var viewW = 1280;
    var viewH = 800;
    var viewRows = 42;
    var streams = [];
    var gridChars = [];
    var motionQuery = window.matchMedia ? window.matchMedia("(prefers-reduced-motion: reduce)") : null;
    var reducedMotion = motionQuery ? motionQuery.matches : false;
    var rafId = 0;
    var lastTs = 0;

    var targetScrollY = window.scrollY || window.pageYOffset || 0;
    var smoothScrollY = targetScrollY;

    function isPaused() {
      return reducedMotion || motionPref === "paused";
    }

    function syncMotionButtons() {
      var paused = isPaused();
      var label = paused ? "Play ambient motion" : "Pause ambient motion";
      var btns = document.querySelectorAll("[data-motion-toggle]");
      for (var i = 0; i < btns.length; i++) {
        btns[i].setAttribute("aria-pressed", String(paused));
        btns[i].setAttribute("aria-label", label);
        btns[i].setAttribute("title", label);
        while (btns[i].firstChild) btns[i].removeChild(btns[i].firstChild);
        btns[i].appendChild(makeMotionIcon(paused));
      }
      root.setAttribute("data-motion", paused ? "paused" : "playing");
    }

    function randSym() {
      return SYMBOLS[(Math.random() * SYMBOLS.length) | 0];
    }

    function makeStream(colIdx) {
      var baseZ = DEPTH_PATTERN[colIdx & 7];
      var z = Math.min(1, Math.max(0, baseZ + (Math.random() - 0.5) * 0.08));
      var len = 11 + ((Math.random() * 15) | 0);
      var gap = 8 + ((Math.random() * 24) | 0);
      var cycleRows = viewRows + len + gap + 2;
      var w0 = Math.random() * cycleRows;
      return {
        worldRows: w0,
        lastWorldFloor: Math.floor(w0),
        speedRows: (8 + Math.pow(z, 1.35) * 88) / ROW_H,
        parallax: 0.04 + Math.pow(z, 1.45) * 1.36,
        z: z,
        len: len,
        gap: gap,
        depth: 0.20 + z * 0.64
      };
    }

    function drawBackdrop(w, h, isDark) {
      ctx.clearRect(0, 0, w, h);
      if (isDark) {
        var grad = ctx.createLinearGradient(0, 0, 0, h);
        grad.addColorStop(0, "#101318");
        grad.addColorStop(0.55, "#0c0e11");
        grad.addColorStop(1, "#080a0d");
        ctx.fillStyle = grad;
        ctx.fillRect(0, 0, w, h);

        var rad = ctx.createRadialGradient(w * 0.5, 0, 20, w * 0.5, 0, Math.max(w, h) * 0.65);
        rad.addColorStop(0, "rgba(24, 136, 184, 0.07)");
        rad.addColorStop(1, "rgba(0, 0, 0, 0)");
        ctx.fillStyle = rad;
        ctx.fillRect(0, 0, w, h);
      } else {
        var lgrad = ctx.createLinearGradient(0, 0, 0, h);
        lgrad.addColorStop(0, "#dfe4ec");
        lgrad.addColorStop(1, "#e6e9ef");
        ctx.fillStyle = lgrad;
        ctx.fillRect(0, 0, w, h);
      }
    }

    function renderFrame(dt) {
      var w = viewW;
      var h = viewH;
      var isDark = currentTheme() === "dark";

      drawBackdrop(w, h, isDark);

      if (isPaused()) return;

      ctx.font = '500 ' + FONT_PX + 'px "JetBrains Mono", "Cambria Math", "Segoe UI Symbol", "Apple Symbols", ui-monospace, monospace';
      ctx.textAlign = "center";
      ctx.textBaseline = "top";

      var centerHalf = Math.min(600, w * 0.5);
      var quiet = w < 720 ? 0.24 : 0.30;
      var midX = w * 0.5;
      var scrollPx = smoothScrollY;

      var pHotFlip = dt > 0 ? 1 - Math.exp(-dt * 11.0) : 0;
      var pMidFlip = dt > 0 ? 1 - Math.exp(-dt * 6.5) : 0;

      for (var c = 0; c < cols; c++) {
        var s = streams[c];
        var colRing = gridChars[c];

        if (dt > 0) {
          s.worldRows += s.speedRows * dt;
          var curFloor = Math.floor(s.worldRows);
          if (curFloor !== s.lastWorldFloor) {
            for (var m = s.lastWorldFloor + 1; m <= curFloor; m++) {
              colRing[m & (RING - 1)] = randSym();
            }
            s.lastWorldFloor = curFloor;
          }
        }

        var padTopRows = s.gap + 1;
        var cycleRows = viewRows + s.len + s.gap + 2;
        var camShiftPx = scrollPx * s.parallax;
        var camRowsFloat = camShiftPx / ROW_H;
        var q = Math.floor((s.worldRows - camRowsFloat + padTopRows) / cycleRows);

        var wrappedHeadWorld = s.worldRows - q * cycleRows;
        var headY = wrappedHeadWorld * ROW_H - camShiftPx;

        var x = c * COL_W + COL_W * 0.5;
        var distFromCenter = Math.abs(x - midX);
        var edge = (distFromCenter - (centerHalf - 40)) / 100;
        edge = edge < 0 ? 0 : edge > 1 ? 1 : edge;
        var gutterBoost = quiet + (1 - quiet) * edge * edge * (3 - 2 * edge);
        var baseAlpha = s.depth * gutterBoost;

        var firstGridWorld = Math.floor(wrappedHeadWorld);
        for (var idx = 0; idx <= s.len; idx++) {
          var cellWorld = firstGridWorld - idx;
          var drawY = cellWorld * ROW_H - camShiftPx;
          if (drawY < -ROW_H || drawY > h) continue;

          var delta = wrappedHeadWorld - cellWorld;
          if (delta <= 0.22 || delta >= s.len) continue;

          var ringIdx = (cellWorld + q * cycleRows) & (RING - 1);
          if (dt > 0) {
            var pFlip = delta < 3.5 ? pHotFlip : pMidFlip;
            if (Math.random() < pFlip) {
              colRing[ringIdx] = randSym();
            }
          }

          var uIn = Math.min(1, (delta - 0.22) / 1.15);
          var fadeIn = uIn * uIn * (3 - 2 * uIn);
          var fadeOut = Math.pow(1 - delta / s.len, 1.55);
          var alpha = fadeIn * fadeOut * baseAlpha;
          if (alpha < 0.018) continue;

          if (isDark) {
            var calmAlpha = alpha * 0.82;
            if (delta <= 2.4) {
              ctx.fillStyle = "rgba(164, 214, 242, " + calmAlpha.toFixed(3) + ")";
            } else if (delta <= 6.5) {
              ctx.fillStyle = "rgba(74, 168, 222, " + calmAlpha.toFixed(3) + ")";
            } else {
              ctx.fillStyle = "rgba(38, 126, 168, " + calmAlpha.toFixed(3) + ")";
            }
          } else {
            ctx.fillStyle = "rgba(11, 94, 170, " + (alpha * 0.32).toFixed(3) + ")";
          }
          ctx.fillText(colRing[ringIdx], x, drawY);
        }

        // Smoothly traveling leading ∀ head (no GPU shadowBlur).
        if (headY >= -ROW_H && headY <= h) {
          if (isDark) {
            var headAlpha = Math.min(0.96, baseAlpha * 1.44);
            ctx.fillStyle = "rgba(237, 244, 252, " + headAlpha.toFixed(3) + ")";
            ctx.fillText(LEAD, x, headY);
          } else {
            ctx.fillStyle = "rgba(9, 77, 142, " + Math.min(0.58, baseAlpha * 0.88).toFixed(3) + ")";
            ctx.fillText(LEAD, x, headY);
          }
        }
      }
    }

    function stopLoop() {
      if (rafId) {
        cancelAnimationFrame(rafId);
        rafId = 0;
      }
    }

    function loop(ts) {
      if (isPaused()) {
        rafId = 0;
        return;
      }
      rafId = requestAnimationFrame(loop);
      if (document.hidden) {
        lastTs = ts;
        return;
      }
      var dt = Math.min((ts - lastTs) / 1000, 0.08) || 0.016;
      lastTs = ts;

      var scrollDiff = targetScrollY - smoothScrollY;
      if (Math.abs(scrollDiff) > 0.05) {
        var lerp = 1 - Math.exp(-dt * 16);
        smoothScrollY += scrollDiff * lerp;
      } else {
        smoothScrollY = targetScrollY;
      }

      renderFrame(dt);
    }

    function startLoop() {
      if (rafId || isPaused()) return;
      lastTs = performance.now ? performance.now() : 0;
      rafId = requestAnimationFrame(loop);
    }

    function applyMotion(next, persist) {
      if (next !== "paused" && next !== "playing") return;
      motionPref = next;
      if (persist) {
        try { localStorage.setItem(MOTION_KEY, next); } catch (e) {}
      }
      writeWindowNamePrefs(currentTheme(), motionPref);
      syncMotionButtons();
      if (isPaused()) {
        stopLoop();
        renderFrame(0);
      } else {
        renderFrame(0);
        startLoop();
      }
    }

    window.__xcrMotionApply = applyMotion;
    window.__xcrMotionToggle = function () {
      if (reducedMotion) {
        // Honour OS prefers-reduced-motion; if user explicitly requests play, allow overriding for this session.
        reducedMotion = false;
        applyMotion("playing", true);
        return;
      }
      applyMotion(motionPref === "paused" ? "playing" : "paused", true);
    };

    window.__xcrRainRedraw = function () {
      renderFrame(0);
    };

    function resize() {
      viewW = window.innerWidth || document.documentElement.clientWidth || 1280;
      viewH = window.innerHeight || document.documentElement.clientHeight || 800;
      viewRows = Math.ceil(viewH / ROW_H) + 2;
      dpr = Math.min(window.devicePixelRatio || 1, 2);
      canvas.width = Math.max(1, Math.floor(viewW * dpr));
      canvas.height = Math.max(1, Math.floor(viewH * dpr));
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

      var newCols = Math.ceil(viewW / COL_W);
      if (streams.length !== newCols) {
        var nextStreams = new Array(newCols);
        var nextGrid = new Array(newCols);
        for (var c = 0; c < newCols; c++) {
          if (c < streams.length) {
            nextStreams[c] = streams[c];
            nextGrid[c] = gridChars[c];
          } else {
            nextStreams[c] = makeStream(c);
            var colArr = new Array(RING);
            for (var r = 0; r < RING; r++) colArr[r] = randSym();
            nextGrid[c] = colArr;
          }
        }
        streams = nextStreams;
        gridChars = nextGrid;
        cols = newCols;
      }
      renderFrame(0);
    }

    function onReducedMotionChange(ev) {
      reducedMotion = !!(ev && ev.matches);
      syncMotionButtons();
      if (isPaused()) {
        stopLoop();
        renderFrame(0);
      } else {
        renderFrame(0);
        startLoop();
      }
    }

    if (motionQuery) {
      if (typeof motionQuery.addEventListener === "function") {
        motionQuery.addEventListener("change", onReducedMotionChange);
      } else if (typeof motionQuery.addListener === "function") {
        motionQuery.addListener(onReducedMotionChange);
      }
    }

    window.addEventListener(
      "scroll",
      function () {
        targetScrollY = window.scrollY || window.pageYOffset || 0;
      },
      { passive: true }
    );

    var resizeTimer = 0;
    window.addEventListener("resize", function () {
      clearTimeout(resizeTimer);
      resizeTimer = setTimeout(resize, 120);
    });

    ensureMotionButton();
    syncMotionButtons();
    resize();
    startLoop();
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", initRain);
  } else {
    initRain();
  }
})();
