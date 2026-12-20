/* ============================================================================================== */
/*                          ..::-----::..                                                         */
/*                    ..::--=============--::..                     CREDITS (XCR)                 */
/*              ..::--=========================--::..               ----------------------------- */
/*        ..::--=====================================--::..         PEOPLE * PROGRESS * SECURITY  */
/*  ..::--==================-------------==================--::..                                 */
/* :==================-------------------------==================:  INTEGRITY                     */
/* :==============---------------------------------==============:  INNOVATION                    */
/* :==========-----------------------------------------==========:  OPPORTUNITY FOR ALL           */
/* :=========--------###---------------------###--------=========:                                */
/* :=========-------#####-------------------#####-------=========:  SPDX-License-Identifier:      */
/* :=========--------#####-----------------#####--------=========:  Apache-2.0                    */
/* :=================#####=================#####=================:  Copyright (c) 2026 Credits    */
/* :---------======###############################======---------:                                */
/* :---------======###############################======---------:  ----------------------------- */
/* :---------=======+++++#####+++++++++#####+++++=======---------:  nllv jpap lqxn dwdn uhlr xbci */
/* :---------=============#####=======#####=============---------:  rbcv sxal cupc inxn zczz wjjy */
/*  :---------========#########################========---------:   zlpn jdzq tmkj ggpe rxjt bwoe */
/*  :---------=========#######################=========---------:   lnlk qsyw sbyw jrpd verh sjhs */
/*  :----------=============######+######=============----------:   xgdo xgfu                     */
/*   :----------=============###########=============----------:    ----------------------------- */
/*    :----------=============#########=============----------:                                   */
/*     :-----------============#######============-----------:       VALORES * CONNEXIO * AUCTIO  */
/*      :-----------============#####============-----------:                                     */
/*        :-----------===========###===========-----------:                                       */
/*         :------------==========#==========------------:                                        */
/*           :-------------===============-------------:                                          */
/*             ::---------------=====---------------::                                            */
/*                ::-------------------------------::                                             */
/*                   ::-------------------------::                                                */
/*                       :::---------------:::                                                    */
/*                            :::::::::::                                                         */
/* ============================================================================================== */

/*
 * Interactive codebase architecture map viewer for xcr-credits.dev/maps/.
 * Strict-CSP compliant: zero inline scripts, zero inline CSS attributes, SVG transforms & CSS classes only.
 */
(function () {
  "use strict";

  const SVG_NS = "http://www.w3.org/2000/svg";
  const VALID_VIEWS = ["ecosystem", "xcr-protocol", "xcr-core", "xcr-console"];

  const BOUNDARY_LABELS = {
    "CONSENSUS-FROZEN": "Consensus",
    "P2P-WIRE-FROZEN": "P2P Wire",
    "UPGRADE-ABI-FROZEN": "Upgrade ABI",
    "CUSTODY-STORAGE-FROZEN": "Custody",
    "INTEROP-FROZEN": "Interop",
    "SAFE-LOCAL": "Safe Local",
  };

  const CARD_W = 214;
  const CARD_H = 68;
  const CARD_GAP_X = 22;
  const LANE_HEADER_W = 166;
  const LANE_PAD_X = 20;
  const LANE_PAD_Y = 14;
  const LANE_H = CARD_H + LANE_PAD_Y * 2;
  const MIN_SCALE = 0.2;
  const MAX_SCALE = 2.8;

  const state = {
    view: "ecosystem",
    cache: Object.create(null),
    graph: null,
    nodeById: new Map(),
    deps: new Map(),
    revDeps: new Map(),
    layout: null,
    selectedId: null,
    hoveredId: null,
    filter: "all",
    search: "",
    traceMode: "direct",
    moduleQuery: "",
    tx: 0,
    ty: 0,
    scale: 1,
    dragging: false,
    dragMoved: false,
    dragStartX: 0,
    dragStartY: 0,
    dragOriginTx: 0,
    dragOriginTy: 0,
    nodeEls: new Map(),
    edgeEls: [],
  };

  const els = {
    workspace: document.getElementById("maps-workspace"),
    stage: document.getElementById("maps-stage"),
    status: document.getElementById("maps-status"),
    svg: document.getElementById("maps-svg"),
    viewport: document.getElementById("maps-viewport"),
    layerBands: document.getElementById("maps-layer-bands"),
    layerEdges: document.getElementById("maps-layer-edges"),
    layerNodes: document.getElementById("maps-layer-nodes"),
    subtitle: document.getElementById("maps-subtitle"),
    statCrates: document.getElementById("stat-crates"),
    statEdges: document.getElementById("stat-edges"),
    statModules: document.getElementById("stat-modules"),
    statLoc: document.getElementById("stat-loc"),
    searchInput: document.getElementById("maps-search-input"),
    searchCount: document.getElementById("maps-search-count"),
    zoomReadout: document.getElementById("zoom-readout"),
    btnZoomIn: document.getElementById("btn-zoom-in"),
    btnZoomOut: document.getElementById("btn-zoom-out"),
    btnZoomFit: document.getElementById("btn-zoom-fit"),
    btnZoomReset: document.getElementById("btn-zoom-reset"),
    btnExportSvg: document.getElementById("btn-export-svg"),
    btnExportJson: document.getElementById("btn-export-json"),
    btnToggleDrawer: document.getElementById("btn-toggle-drawer"),
    traceDirect: document.getElementById("trace-direct"),
    traceTransitive: document.getElementById("trace-transitive"),
    inspectorEmpty: document.getElementById("inspector-empty"),
    inspectorDetail: document.getElementById("inspector-detail"),
    overviewHeading: document.getElementById("overview-heading"),
    overviewDesc: document.getElementById("overview-desc"),
    overviewRepos: document.getElementById("overview-repos"),
    overviewBoundaries: document.getElementById("overview-boundaries"),
    detailRepo: document.getElementById("detail-repo"),
    detailLayer: document.getElementById("detail-layer"),
    detailName: document.getElementById("detail-name"),
    detailPath: document.getElementById("detail-path"),
    detailSummary: document.getElementById("detail-summary"),
    detailBadges: document.getElementById("detail-badges"),
    detailTags: document.getElementById("detail-tags"),
    detailRustdoc: document.getElementById("detail-rustdoc"),
    detailUpCount: document.getElementById("detail-up-count"),
    detailUpstream: document.getElementById("detail-upstream"),
    detailDownCount: document.getElementById("detail-down-count"),
    detailDownstream: document.getElementById("detail-downstream"),
    detailModCount: document.getElementById("detail-mod-count"),
    moduleSearchInput: document.getElementById("module-search-input"),
    detailModules: document.getElementById("detail-modules"),
    btnClearSelection: document.getElementById("btn-clear-selection"),
    btnFocusNode: document.getElementById("btn-focus-node"),
  };

  function svgEl(tag, attrs, text) {
    const el = document.createElementNS(SVG_NS, tag);
    if (attrs) {
      for (const [k, v] of Object.entries(attrs)) {
        if (v !== undefined && v !== null) {
          el.setAttribute(k, String(v));
        }
      }
    }
    if (text !== undefined && text !== null) {
      el.textContent = String(text);
    }
    return el;
  }

  function htmlEl(tag, className, text) {
    const el = document.createElement(tag);
    if (className) el.className = className;
    if (text !== undefined && text !== null) el.textContent = String(text);
    return el;
  }

  function formatLoc(n) {
    if (n >= 100000) return (n / 1000).toFixed(0) + "k";
    if (n >= 10000) return (n / 1000).toFixed(1) + "k";
    if (n >= 1000) return (n / 1000).toFixed(1) + "k";
    return String(n);
  }

  function formatNumber(n) {
    return Number(n).toLocaleString("en-US");
  }

  function clamp(v, lo, hi) {
    return Math.max(lo, Math.min(hi, v));
  }

  function setStatus(msg) {
    if (!msg) {
      els.status.hidden = true;
      els.status.textContent = "";
    } else {
      els.status.hidden = false;
      els.status.textContent = msg;
    }
  }

  function parseHash() {
    const raw = window.location.hash.replace(/^#/, "");
    const params = new URLSearchParams(raw);
    const view = params.get("view");
    const crate = params.get("crate");
    return {
      view: VALID_VIEWS.includes(view) ? view : "ecosystem",
      crate: crate || null,
    };
  }

  function writeHash() {
    const params = new URLSearchParams();
    if (state.view !== "ecosystem") {
      params.set("view", state.view);
    }
    if (state.selectedId) {
      params.set("crate", state.selectedId);
    }
    const next = params.toString();
    const target = next ? "#" + next : window.location.pathname + window.location.search;
    if (window.history && typeof window.history.replaceState === "function") {
      window.history.replaceState(null, "", target);
    }
  }

  async function fetchView(view) {
    if (state.cache[view]) {
      return state.cache[view];
    }
    const resp = await fetch("data/" + view + ".json", { cache: "no-cache" });
    if (!resp.ok) {
      throw new Error("HTTP " + resp.status + " loading data/" + view + ".json");
    }
    const json = await resp.json();
    state.cache[view] = json;
    return json;
  }

  function indexGraph(graph) {
    state.graph = graph;
    state.nodeById = new Map();
    state.deps = new Map();
    state.revDeps = new Map();

    for (const node of graph.nodes) {
      state.nodeById.set(node.id, node);
      state.deps.set(node.id, []);
      state.revDeps.set(node.id, []);
    }
    for (const edge of graph.edges) {
      const out = state.deps.get(edge.from);
      if (out) out.push(edge.to);
      const inc = state.revDeps.get(edge.to);
      if (inc) inc.push(edge.from);
    }
  }

  function computeLayout(graph) {
    const isEco = graph.view === "ecosystem";
    const laneGapY = isEco ? 16 : 24;
    const repoHeaderH = 36;
    const repoPadX = 16;
    const repoPadY = 14;
    const repoGapY = 30;
    const outerPad = 32;

    // Group nodes into ordered lanes matching graph.layers.
    const lanes = graph.layers.map((layer) => {
      const nodes = graph.nodes.filter(
        (n) => n.repo === layer.repo && n.layer.rank === layer.rank
      );
      return {
        repo: layer.repo,
        rank: layer.rank,
        label: layer.label,
        nodes,
      };
    });

    // Deterministic barycenter ordering (2 sweeps) to minimize edge crossings.
    const posIndex = new Map();
    const refreshIndex = () => {
      posIndex.clear();
      for (const lane of lanes) {
        const count = Math.max(1, lane.nodes.length);
        lane.nodes.forEach((n, idx) => {
          posIndex.set(n.id, (idx + 0.5) / count);
        });
      }
    };
    refreshIndex();

    for (let pass = 0; pass < 2; pass++) {
      // Top-down pass using incoming dependents
      for (let i = 1; i < lanes.length; i++) {
        lanes[i].nodes.sort((a, b) => {
          const sa = barycenterScore(state.revDeps.get(a.id), posIndex);
          const sb = barycenterScore(state.revDeps.get(b.id), posIndex);
          if (sa !== sb) return sa - sb;
          return a.name.localeCompare(b.name);
        });
        refreshIndex();
      }
      // Bottom-up pass using outgoing dependencies
      for (let i = lanes.length - 2; i >= 0; i--) {
        lanes[i].nodes.sort((a, b) => {
          const sa = barycenterScore(state.deps.get(a.id), posIndex);
          const sb = barycenterScore(state.deps.get(b.id), posIndex);
          if (sa !== sb) return sa - sb;
          return a.name.localeCompare(b.name);
        });
        refreshIndex();
      }
    }

    const maxCols = lanes.reduce((m, l) => Math.max(m, l.nodes.length), 1);
    const cardsAreaW = maxCols * CARD_W + Math.max(0, maxCols - 1) * CARD_GAP_X;
    const laneW = LANE_HEADER_W + LANE_PAD_X * 2 + cardsAreaW;
    const totalW = outerPad * 2 + (isEco ? laneW + repoPadX * 2 : laneW);

    const repoBands = [];
    const laneBoxes = [];
    const nodePos = new Map();

    let cursorY = outerPad;

    if (isEco) {
      const repoList = graph.repos;
      for (let rIdx = 0; rIdx < repoList.length; rIdx++) {
        const repoMeta = repoList[rIdx];
        const repoLanes = lanes.filter((l) => l.repo === repoMeta.id);
        const bandX = outerPad;
        const bandY = cursorY;
        const bandW = laneW + repoPadX * 2;
        cursorY += repoHeaderH + repoPadY;

        for (let lIdx = 0; lIdx < repoLanes.length; lIdx++) {
          const lane = repoLanes[lIdx];
          const lx = bandX + repoPadX;
          const ly = cursorY;
          laneBoxes.push({
            repo: lane.repo,
            rank: lane.rank,
            label: lane.label,
            count: lane.nodes.length,
            x: lx,
            y: ly,
            w: laneW,
            h: LANE_H,
          });
          placeLaneNodes(lane, lx, ly, laneW, nodePos);
          cursorY += LANE_H;
          if (lIdx + 1 < repoLanes.length) {
            cursorY += laneGapY;
          }
        }

        cursorY += repoPadY;
        const bandH = cursorY - bandY;
        repoBands.push({
          id: repoMeta.id,
          label: repoMeta.label,
          role: repoMeta.role,
          crate_count: repoMeta.crate_count,
          x: bandX,
          y: bandY,
          w: bandW,
          h: bandH,
        });

        if (rIdx + 1 < repoList.length) {
          cursorY += repoGapY;
        }
      }
    } else {
      for (let lIdx = 0; lIdx < lanes.length; lIdx++) {
        const lane = lanes[lIdx];
        const lx = outerPad;
        const ly = cursorY;
        laneBoxes.push({
          repo: lane.repo,
          rank: lane.rank,
          label: lane.label,
          count: lane.nodes.length,
          x: lx,
          y: ly,
          w: laneW,
          h: LANE_H,
        });
        placeLaneNodes(lane, lx, ly, laneW, nodePos);
        cursorY += LANE_H;
        if (lIdx + 1 < lanes.length) {
          cursorY += laneGapY;
        }
      }
    }

    const totalH = cursorY + outerPad;
    return {
      width: totalW,
      height: totalH,
      repoBands,
      laneBoxes,
      nodePos,
    };
  }

  function barycenterScore(neighbors, posIndex) {
    if (!neighbors || neighbors.length === 0) return 0.5;
    let sum = 0;
    let count = 0;
    for (const id of neighbors) {
      const p = posIndex.get(id);
      if (p !== undefined) {
        sum += p;
        count += 1;
      }
    }
    return count > 0 ? sum / count : 0.5;
  }

  function placeLaneNodes(lane, lx, ly, laneW, nodePos) {
    const n = lane.nodes.length;
    if (n === 0) return;
    const rowW = n * CARD_W + (n - 1) * CARD_GAP_X;
    const availW = laneW - LANE_HEADER_W - LANE_PAD_X * 2;
    const startX = lx + LANE_HEADER_W + LANE_PAD_X + Math.max(0, (availW - rowW) / 2);
    const y = ly + LANE_PAD_Y;

    lane.nodes.forEach((node, idx) => {
      const x = startX + idx * (CARD_W + CARD_GAP_X);
      nodePos.set(node.id, {
        x,
        y,
        w: CARD_W,
        h: CARD_H,
        cx: x + CARD_W / 2,
        cy: y + CARD_H / 2,
      });
    });
  }

  function computeEdgePaths(graph, layout) {
    // Group outgoing/incoming edges per node to fan anchor ports smoothly.
    const outGroups = new Map();
    const inGroups = new Map();

    for (const edge of graph.edges) {
      if (!outGroups.has(edge.from)) outGroups.set(edge.from, []);
      outGroups.get(edge.from).push(edge);
      if (!inGroups.has(edge.to)) inGroups.set(edge.to, []);
      inGroups.get(edge.to).push(edge);
    }

    for (const list of outGroups.values()) {
      list.sort((a, b) => {
        const pa = layout.nodePos.get(a.to);
        const pb = layout.nodePos.get(b.to);
        return (pa ? pa.cx : 0) - (pb ? pb.cx : 0);
      });
    }
    for (const list of inGroups.values()) {
      list.sort((a, b) => {
        const pa = layout.nodePos.get(a.from);
        const pb = layout.nodePos.get(b.from);
        return (pa ? pa.cx : 0) - (pb ? pb.cx : 0);
      });
    }

    const outIndex = new Map();
    for (const [id, list] of outGroups.entries()) {
      list.forEach((e, idx) => outIndex.set(e.from + "->" + e.to, { idx, len: list.length }));
    }
    const inIndex = new Map();
    for (const [id, list] of inGroups.entries()) {
      list.forEach((e, idx) => inIndex.set(e.from + "->" + e.to, { idx, len: list.length }));
    }

    return graph.edges.map((edge) => {
      const from = layout.nodePos.get(edge.from);
      const to = layout.nodePos.get(edge.to);
      if (!from || !to) return { edge, d: "" };

      const key = edge.from + "->" + edge.to;
      const oMeta = outIndex.get(key) || { idx: 0, len: 1 };
      const iMeta = inIndex.get(key) || { idx: 0, len: 1 };

      const spreadFrom = Math.min(from.w * 0.68, Math.max(0, (oMeta.len - 1) * 10));
      const spreadTo = Math.min(to.w * 0.68, Math.max(0, (iMeta.len - 1) * 10));

      const x1 =
        oMeta.len > 1
          ? from.cx - spreadFrom / 2 + (spreadFrom * oMeta.idx) / (oMeta.len - 1)
          : from.cx;
      const x2 =
        iMeta.len > 1
          ? to.cx - spreadTo / 2 + (spreadTo * iMeta.idx) / (iMeta.len - 1)
          : to.cx;

      let d;
      if (Math.abs(from.y - to.y) < 4) {
        // Same-layer horizontal dependency: arch cleanly beneath the row.
        const y1 = from.y + from.h;
        const y2 = to.y + to.h;
        const arch = Math.min(34, 16 + Math.abs(x2 - x1) * 0.04);
        d =
          "M " +
          r1(x1) +
          " " +
          r1(y1) +
          " C " +
          r1(x1) +
          " " +
          r1(y1 + arch) +
          ", " +
          r1(x2) +
          " " +
          r1(y2 + arch) +
          ", " +
          r1(x2) +
          " " +
          r1(y2 + 3);
      } else if (from.y < to.y) {
        // Standard downward flow: bottom of `from` -> top of `to`.
        const y1 = from.y + from.h;
        const y2 = to.y - 3;
        const dy = y2 - y1;
        const bend = clamp(dy * 0.44, 24, 160);
        d =
          "M " +
          r1(x1) +
          " " +
          r1(y1) +
          " C " +
          r1(x1) +
          " " +
          r1(y1 + bend) +
          ", " +
          r1(x2) +
          " " +
          r1(y2 - bend) +
          ", " +
          r1(x2) +
          " " +
          r1(y2);
      } else {
        // Upward edge (rare): top of `from` -> bottom of `to`.
        const y1 = from.y;
        const y2 = to.y + to.h + 3;
        const dy = y1 - y2;
        const bend = clamp(dy * 0.44, 24, 140);
        d =
          "M " +
          r1(x1) +
          " " +
          r1(y1) +
          " C " +
          r1(x1) +
          " " +
          r1(y1 - bend) +
          ", " +
          r1(x2) +
          " " +
          r1(y2 + bend) +
          ", " +
          r1(x2) +
          " " +
          r1(y2);
      }

      return { edge, d };
    });
  }

  function r1(n) {
    return Math.round(n * 10) / 10;
  }

  function clearChildren(el) {
    while (el.firstChild) {
      el.removeChild(el.firstChild);
    }
  }

  function renderGraph(graph) {
    const layout = computeLayout(graph);
    state.layout = layout;
    state.nodeEls = new Map();
    state.edgeEls = [];

    clearChildren(els.layerBands);
    clearChildren(els.layerEdges);
    clearChildren(els.layerNodes);

    // 1. Repository bands (Ecosystem view)
    for (const band of layout.repoBands) {
      const g = svgEl("g", { class: "repo-band" });
      g.appendChild(
        svgEl("rect", {
          x: band.x,
          y: band.y,
          width: band.w,
          height: band.h,
          rx: 16,
          ry: 16,
          class: "repo-band-bg repo-" + band.id,
        })
      );
      g.appendChild(
        svgEl(
          "text",
          { x: band.x + 18, y: band.y + 23, class: "repo-band-title" },
          band.label + " (" + band.crate_count + ")"
        )
      );
      g.appendChild(
        svgEl(
          "text",
          { x: band.x + 190, y: band.y + 23, class: "repo-band-role" },
          band.role
        )
      );
      els.layerBands.appendChild(g);
    }

    // 2. Architectural layer swimlanes
    for (const lane of layout.laneBoxes) {
      const g = svgEl("g", { class: "lane-group" });
      g.appendChild(
        svgEl("rect", {
          x: lane.x,
          y: lane.y,
          width: lane.w,
          height: lane.h,
          rx: 12,
          ry: 12,
          class: "lane-rect",
        })
      );
      g.appendChild(
        svgEl(
          "text",
          { x: lane.x + 16, y: lane.y + lane.h / 2 - 4, class: "lane-label" },
          lane.label
        )
      );
      g.appendChild(
        svgEl(
          "text",
          { x: lane.x + 16, y: lane.y + lane.h / 2 + 13, class: "lane-count" },
          lane.count + (lane.count === 1 ? " crate" : " crates")
        )
      );
      els.layerBands.appendChild(g);
    }

    // 3. Curved dependency edges
    const routed = computeEdgePaths(graph, layout);
    for (const item of routed) {
      if (!item.d) continue;
      const cls =
        item.edge.kind === "cross" ? "edge-path edge-cross" : "edge-path edge-intra";
      const path = svgEl("path", {
        d: item.d,
        class: cls,
        "marker-end": "url(#arrow-default)",
        "data-from": item.edge.from,
        "data-to": item.edge.to,
        "data-kind": item.edge.kind,
      });
      els.layerEdges.appendChild(path);
      state.edgeEls.push({ el: path, edge: item.edge });
    }

    // 4. Crate cards
    for (const node of graph.nodes) {
      const pos = layout.nodePos.get(node.id);
      if (!pos) continue;

      const g = svgEl("g", {
        class: "node-group",
        transform: "translate(" + r1(pos.x) + " " + r1(pos.y) + ")",
        tabindex: "0",
        role: "button",
        "aria-label":
          node.name +
          ", " +
          node.repo +
          ", " +
          node.layer.label +
          ", " +
          formatNumber(node.loc) +
          " lines",
        "data-id": node.id,
      });

      const title = svgEl(
        "title",
        null,
        node.name +
          " (" +
          node.repo +
          " · " +
          node.layer.label +
          ")\n" +
          node.summary +
          "\nLOC: " +
          formatNumber(node.loc) +
          " · Modules: " +
          node.file_count +
          " · unsafe: " +
          node.unsafe_policy +
          (node.no_std ? " · #![no_std]" : "")
      );
      g.appendChild(title);

      g.appendChild(
        svgEl("rect", {
          x: 0,
          y: 0,
          width: CARD_W,
          height: CARD_H,
          rx: 10,
          ry: 10,
          class: "node-card",
        })
      );

      // Left repository accent bar
      g.appendChild(
        svgEl("rect", {
          x: 0,
          y: 8,
          width: 4.5,
          height: CARD_H - 16,
          rx: 2,
          ry: 2,
          class: "node-accent repo-" + node.repo,
        })
      );

      // Crate name
      g.appendChild(
        svgEl("text", { x: 14, y: 24, class: "node-title" }, truncateText(node.name, 22))
      );

      // Status pill (unsafe policy override or no_std)
      let pillText = "";
      let pillKind = "";
      if (node.unsafe_policy !== "forbid") {
        pillText = "unsafe:" + node.unsafe_policy;
        pillKind = "pill-unsafe";
      } else if (node.no_std) {
        pillText = "no_std";
        pillKind = "pill-nostd";
      }
      if (pillText) {
        const pillW = pillText.length * 6.2 + 12;
        const pillX = CARD_W - pillW - 9;
        g.appendChild(
          svgEl("rect", {
            x: r1(pillX),
            y: 10,
            width: r1(pillW),
            height: 17,
            rx: 8.5,
            ry: 8.5,
            class: "node-pill-bg " + pillKind,
          })
        );
        g.appendChild(
          svgEl(
            "text",
            { x: CARD_W - 15, y: 22, class: "node-pill-text " + pillKind },
            pillText
          )
        );
      }

      // LOC & module count subline
      g.appendChild(
        svgEl(
          "text",
          { x: 14, y: 44, class: "node-meta" },
          formatLoc(node.loc) +
            " LOC · " +
            node.file_count +
            (node.file_count === 1 ? " mod" : " mods")
        )
      );

      // Boundary tag indicator dots along bottom-right
      if (node.boundary_tags.length > 0) {
        const dotR = 4;
        const dotStep = 11;
        const startDotX = CARD_W - 13 - (node.boundary_tags.length - 1) * dotStep;
        node.boundary_tags.forEach((tag, idx) => {
          const dot = svgEl("circle", {
            cx: r1(startDotX + idx * dotStep),
            cy: CARD_H - 13,
            r: dotR,
            class: "bdot-" + tag,
          });
          dot.appendChild(svgEl("title", null, "[" + tag + "]"));
          g.appendChild(dot);
        });
      }

      // Layer label subtle caption at bottom-left
      const inCount = (state.revDeps.get(node.id) || []).length;
      const outCount = (state.deps.get(node.id) || []).length;
      g.appendChild(
        svgEl(
          "text",
          { x: 14, y: 59, class: "node-meta" },
          outCount + " dep" + (outCount === 1 ? "" : "s") + " · " + inCount + " used-by"
        )
      );

      g.addEventListener("pointerenter", () => {
        if (!state.dragging) {
          state.hoveredId = node.id;
          applyVisualState();
        }
      });
      g.addEventListener("pointerleave", () => {
        if (state.hoveredId === node.id) {
          state.hoveredId = null;
          applyVisualState();
        }
      });
      g.addEventListener("click", (ev) => {
        ev.stopPropagation();
        if (state.dragMoved) return;
        selectNode(node.id);
      });
      g.addEventListener("keydown", (ev) => {
        if (ev.key === "Enter" || ev.key === " ") {
          ev.preventDefault();
          selectNode(node.id);
        }
      });

      els.layerNodes.appendChild(g);
      state.nodeEls.set(node.id, g);
    }

    updateHeaderStats(graph);
    renderOverviewPanel(graph);
  }

  function truncateText(str, max) {
    return str.length > max ? str.slice(0, max - 1) + "\u2026" : str;
  }

  function updateHeaderStats(graph) {
    els.subtitle.textContent = graph.subtitle;
    els.statCrates.textContent = formatNumber(graph.stats.crate_count);
    els.statEdges.textContent = formatNumber(graph.stats.edge_count);
    els.statModules.textContent = formatNumber(graph.stats.module_count);
    els.statLoc.textContent = formatLoc(graph.stats.total_loc);
  }

  function matchesFilter(node) {
    const f = state.filter;
    if (f === "all") return true;
    if (f === "no_std") return Boolean(node.no_std);
    if (f === "unsafe") return node.unsafe_policy !== "forbid";
    return node.boundary_tags.includes(f);
  }

  function matchesSearch(node, query) {
    if (!query) return true;
    if (node.name.toLowerCase().includes(query)) return true;
    if (node.repo.toLowerCase().includes(query)) return true;
    if (node.layer.label.toLowerCase().includes(query)) return true;
    if (node.summary.toLowerCase().includes(query)) return true;
    for (const tag of node.boundary_tags) {
      if (tag.toLowerCase().includes(query)) return true;
    }
    for (const mod of node.modules) {
      if (mod.name.toLowerCase().includes(query)) return true;
      if (mod.rel_path.toLowerCase().includes(query)) return true;
    }
    return false;
  }

  function collectTrace(anchorId) {
    const directUp = new Set(state.deps.get(anchorId) || []);
    const directDown = new Set(state.revDeps.get(anchorId) || []);
    const allUp = new Set(directUp);
    const allDown = new Set(directDown);

    if (state.traceMode === "transitive") {
      const qUp = Array.from(directUp);
      while (qUp.length > 0) {
        const cur = qUp.shift();
        for (const nxt of state.deps.get(cur) || []) {
          if (!allUp.has(nxt) && nxt !== anchorId) {
            allUp.add(nxt);
            qUp.push(nxt);
          }
        }
      }
      const qDown = Array.from(directDown);
      while (qDown.length > 0) {
        const cur = qDown.shift();
        for (const nxt of state.revDeps.get(cur) || []) {
          if (!allDown.has(nxt) && nxt !== anchorId) {
            allDown.add(nxt);
            qDown.push(nxt);
          }
        }
      }
    }

    return { directUp, directDown, allUp, allDown };
  }

  function applyVisualState() {
    if (!state.graph) return;

    const query = state.search.trim().toLowerCase();
    const hasFilter = state.filter !== "all";
    const hasSearch = query.length > 0;

    const matchedIds = new Set();
    for (const node of state.graph.nodes) {
      if (matchesFilter(node) && matchesSearch(node, query)) {
        matchedIds.add(node.id);
      }
    }

    if (hasSearch || hasFilter) {
      els.searchCount.textContent =
        matchedIds.size + " / " + state.graph.nodes.length;
    } else {
      els.searchCount.textContent = "";
    }

    const activeId = state.hoveredId || state.selectedId;
    const trace = activeId ? collectTrace(activeId) : null;

    for (const [id, el] of state.nodeEls.entries()) {
      const isSelected = id === state.selectedId;
      const isActive = id === activeId;
      const inFilter = matchedIds.has(id);

      let isUp = false;
      let isDown = false;
      let dimmed = false;

      if (trace) {
        isUp = trace.allUp.has(id);
        isDown = trace.allDown.has(id);
        dimmed = !(isActive || isUp || isDown);
      } else if (hasFilter || hasSearch) {
        dimmed = !inFilter;
      }

      el.classList.toggle("is-selected", isSelected);
      el.classList.toggle("is-upstream", !isActive && isUp);
      el.classList.toggle("is-downstream", !isActive && isDown);
      el.classList.toggle("is-search-match", !trace && (hasSearch || hasFilter) && inFilter);
      el.classList.toggle("is-dimmed", dimmed);
    }

    for (const item of state.edgeEls) {
      const { el, edge } = item;
      el.classList.remove(
        "is-dimmed",
        "is-upstream",
        "is-upstream-indirect",
        "is-downstream",
        "is-downstream-indirect"
      );

      if (trace) {
        const isDirectUp = edge.from === activeId && trace.directUp.has(edge.to);
        const isDirectDown = edge.to === activeId && trace.directDown.has(edge.from);
        const isIndirectUp =
          !isDirectUp &&
          state.traceMode === "transitive" &&
          trace.allUp.has(edge.from) &&
          trace.allUp.has(edge.to);
        const isIndirectDown =
          !isDirectDown &&
          state.traceMode === "transitive" &&
          trace.allDown.has(edge.from) &&
          trace.allDown.has(edge.to);

        if (isDirectUp) {
          el.classList.add("is-upstream");
          el.setAttribute("marker-end", "url(#arrow-upstream)");
        } else if (isDirectDown) {
          el.classList.add("is-downstream");
          el.setAttribute("marker-end", "url(#arrow-downstream)");
        } else if (isIndirectUp) {
          el.classList.add("is-upstream-indirect");
          el.setAttribute("marker-end", "url(#arrow-upstream)");
        } else if (isIndirectDown) {
          el.classList.add("is-downstream-indirect");
          el.setAttribute("marker-end", "url(#arrow-downstream)");
        } else {
          el.classList.add("is-dimmed");
          el.setAttribute("marker-end", "url(#arrow-default)");
        }
      } else if (hasFilter || hasSearch) {
        const bothMatch = matchedIds.has(edge.from) && matchedIds.has(edge.to);
        if (!bothMatch) {
          el.classList.add("is-dimmed");
        }
        el.setAttribute("marker-end", "url(#arrow-default)");
      } else {
        el.setAttribute("marker-end", "url(#arrow-default)");
      }
    }
  }

  function renderOverviewPanel(graph) {
    els.overviewHeading.textContent = graph.title;
    els.overviewDesc.textContent =
      "Select any crate card on the canvas to trace dependencies, inspect boundary tags, and browse its source modules.";

    clearChildren(els.overviewRepos);
    const repoTitle = htmlEl("h3", null, "Repositories in view");
    els.overviewRepos.appendChild(repoTitle);
    for (const repo of graph.repos) {
      const card = htmlEl("div", "overview-repo-card repo-" + repo.id);
      const head = htmlEl("div", "overview-repo-head");
      head.appendChild(htmlEl("span", "mono", repo.label));
      head.appendChild(htmlEl("span", "chip num", repo.crate_count + " crates"));
      card.appendChild(head);
      card.appendChild(htmlEl("p", "overview-repo-role", repo.role));
      els.overviewRepos.appendChild(card);
    }

    clearChildren(els.overviewBoundaries);
    const bTitle = htmlEl("h3", null, "Boundary annotations");
    els.overviewBoundaries.appendChild(bTitle);
    const counts = new Map();
    for (const key of Object.keys(BOUNDARY_LABELS)) {
      counts.set(key, 0);
    }
    for (const node of graph.nodes) {
      for (const tag of node.boundary_tags) {
        counts.set(tag, (counts.get(tag) || 0) + 1);
      }
    }
    const ul = htmlEl("ul", "boundary-summary-list");
    for (const [tag, count] of counts.entries()) {
      const li = htmlEl("li", "boundary-summary-item");
      const left = htmlEl("span", "boundary-summary-left btag-" + tag);
      left.appendChild(htmlEl("span", "pill-dot"));
      left.appendChild(document.createTextNode(tag));
      li.appendChild(left);
      li.appendChild(htmlEl("span", "count-badge num", count + " crates"));
      ul.appendChild(li);
    }
    els.overviewBoundaries.appendChild(ul);
  }

  function selectNode(id, shouldCenter) {
    if (!id || !state.nodeById.has(id)) {
      clearSelection();
      return;
    }
    state.selectedId = id;
    state.moduleQuery = "";
    els.moduleSearchInput.value = "";
    renderInspectorDetail(state.nodeById.get(id));
    applyVisualState();
    writeHash();
    if (shouldCenter) {
      centerOnNode(id);
    }
  }

  function clearSelection() {
    state.selectedId = null;
    els.inspectorDetail.hidden = true;
    els.inspectorEmpty.hidden = false;
    applyVisualState();
    writeHash();
  }

  function renderInspectorDetail(node) {
    els.inspectorEmpty.hidden = true;
    els.inspectorDetail.hidden = false;

    els.detailRepo.textContent = node.repo;
    els.detailLayer.textContent = node.layer.label;
    els.detailName.textContent = node.name;
    els.detailPath.textContent = node.repo + "/" + node.path;
    els.detailSummary.textContent = node.summary;
    els.detailRustdoc.setAttribute("href", node.rustdoc_url);

    clearChildren(els.detailBadges);
    const unsafeClass =
      node.unsafe_policy === "forbid"
        ? "chip success"
        : node.unsafe_policy === "deny"
          ? "chip warning"
          : "chip danger";
    els.detailBadges.appendChild(
      htmlEl("span", unsafeClass, "unsafe_code = " + node.unsafe_policy)
    );
    if (node.no_std) {
      els.detailBadges.appendChild(htmlEl("span", "chip info", "#![no_std]"));
    }
    els.detailBadges.appendChild(
      htmlEl("span", "chip num", formatNumber(node.loc) + " LOC")
    );
    els.detailBadges.appendChild(
      htmlEl(
        "span",
        "chip num",
        node.file_count + (node.file_count === 1 ? " file" : " files")
      )
    );

    clearChildren(els.detailTags);
    for (const tag of node.boundary_tags) {
      const badge = htmlEl("span", "boundary-badge btag-" + tag);
      badge.appendChild(htmlEl("span", "pill-dot"));
      badge.appendChild(document.createTextNode(tag));
      els.detailTags.appendChild(badge);
    }

    const upIds = (state.deps.get(node.id) || []).slice().sort();
    const downIds = (state.revDeps.get(node.id) || []).slice().sort();
    els.detailUpCount.textContent = String(upIds.length);
    els.detailDownCount.textContent = String(downIds.length);

    renderDepChipList(els.detailUpstream, upIds, "dep-up", "No workspace dependencies in this view.");
    renderDepChipList(els.detailDownstream, downIds, "dep-down", "Leaf crate in this view (no dependents).");

    renderModuleTree(node);
  }

  function renderDepChipList(container, ids, dirClass, emptyText) {
    clearChildren(container);
    if (ids.length === 0) {
      container.appendChild(htmlEl("p", "dep-chip-empty", emptyText));
      return;
    }
    for (const targetId of ids) {
      const target = state.nodeById.get(targetId);
      if (!target) continue;
      const btn = htmlEl("button", "dep-chip " + dirClass);
      btn.type = "button";
      btn.appendChild(document.createTextNode(target.name));
      if (state.view === "ecosystem") {
        const shortRepo = target.repo.replace("xcr-", "");
        btn.appendChild(htmlEl("span", "dep-chip-repo", shortRepo));
      }
      btn.addEventListener("click", () => selectNode(target.id, true));
      container.appendChild(btn);
    }
  }

  function renderModuleTree(node) {
    const q = state.moduleQuery.trim().toLowerCase();
    const filtered = node.modules.filter((m) => {
      if (!q) return true;
      if (m.name.toLowerCase().includes(q)) return true;
      if (m.rel_path.toLowerCase().includes(q)) return true;
      if (m.summary.toLowerCase().includes(q)) return true;
      return m.boundary_tags.some((t) => t.toLowerCase().includes(q));
    });

    els.detailModCount.textContent =
      q ? filtered.length + " / " + node.modules.length : String(node.modules.length);

    clearChildren(els.detailModules);
    if (filtered.length === 0) {
      const li = htmlEl("li", "module-row");
      li.appendChild(htmlEl("p", "dep-chip-empty", "No modules match filter."));
      els.detailModules.appendChild(li);
      return;
    }

    for (const mod of filtered) {
      const li = htmlEl("li", "module-row");
      const head = htmlEl("div", "module-row-head");
      head.appendChild(htmlEl("span", "module-name", mod.rel_path));
      head.appendChild(
        htmlEl(
          "span",
          "module-metrics num",
          formatNumber(mod.loc) + " LOC · " + mod.pub_items + " pub"
        )
      );
      li.appendChild(head);

      if (mod.summary) {
        li.appendChild(htmlEl("p", "module-summary", mod.summary));
      }
      if (mod.boundary_tags.length > 0) {
        const tagsWrap = htmlEl("div", "module-tags");
        for (const tag of mod.boundary_tags) {
          const b = htmlEl("span", "boundary-badge btag-" + tag);
          b.appendChild(htmlEl("span", "pill-dot"));
          b.appendChild(document.createTextNode(BOUNDARY_LABELS[tag] || tag));
          tagsWrap.appendChild(b);
        }
        li.appendChild(tagsWrap);
      }
      els.detailModules.appendChild(li);
    }
  }

  // ---------- Pan & Zoom (strict SVG transform attribute only) ----------

  function applyTransform() {
    els.viewport.setAttribute(
      "transform",
      "translate(" + r1(state.tx) + " " + r1(state.ty) + ") scale(" + state.scale.toFixed(4) + ")"
    );
    els.zoomReadout.textContent = Math.round(state.scale * 100) + "%";
  }

  function fitToViewport() {
    if (!state.layout) return;
    const rect = els.stage.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;
    const pad = 28;
    const availW = Math.max(120, rect.width - pad * 2);
    const availH = Math.max(120, rect.height - pad * 2 - 28);
    const sx = availW / state.layout.width;
    const sy = availH / state.layout.height;
    state.scale = clamp(Math.min(sx, sy, 1.08), MIN_SCALE, MAX_SCALE);
    state.tx = (rect.width - state.layout.width * state.scale) / 2;
    state.ty = Math.max(14, (rect.height - 28 - state.layout.height * state.scale) / 2);
    applyTransform();
  }

  function centerOnNode(id) {
    if (!state.layout) return;
    const pos = state.layout.nodePos.get(id);
    if (!pos) return;
    const rect = els.stage.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;
    const targetScale = clamp(Math.max(state.scale, 0.88), MIN_SCALE, MAX_SCALE);
    state.scale = targetScale;
    state.tx = rect.width / 2 - pos.cx * targetScale;
    state.ty = rect.height / 2 - pos.cy * targetScale;
    applyTransform();
  }

  function zoomAt(clientX, clientY, factor) {
    const rect = els.stage.getBoundingClientRect();
    const px = clientX - rect.left;
    const py = clientY - rect.top;
    const nextScale = clamp(state.scale * factor, MIN_SCALE, MAX_SCALE);
    const ratio = nextScale / state.scale;
    state.tx = px - (px - state.tx) * ratio;
    state.ty = py - (py - state.ty) * ratio;
    state.scale = nextScale;
    applyTransform();
  }

  function zoomCenter(factor) {
    const rect = els.stage.getBoundingClientRect();
    zoomAt(rect.left + rect.width / 2, rect.top + rect.height / 2, factor);
  }

  // ---------- Exports ----------

  function downloadBlob(blob, filename) {
    const url = URL.createObjectURL(blob);
    const link = document.createElement("a");
    link.href = url;
    link.download = filename;
    document.body.appendChild(link);
    link.click();
    document.body.removeChild(link);
    window.setTimeout(() => URL.revokeObjectURL(url), 1000);
  }

  function exportSvg() {
    if (!state.layout || !state.graph) return;
    const pad = 20;
    const w = Math.ceil(state.layout.width + pad * 2);
    const h = Math.ceil(state.layout.height + pad * 2);

    const clone = els.svg.cloneNode(true);
    clone.setAttribute("xmlns", SVG_NS);
    clone.setAttribute("width", String(w));
    clone.setAttribute("height", String(h));
    clone.setAttribute("viewBox", "0 0 " + w + " " + h);

    const cloneVp = clone.querySelector("#maps-viewport");
    if (cloneVp) {
      cloneVp.setAttribute("transform", "translate(" + pad + " " + pad + ") scale(1)");
    }

    // Bake resolved CSS styles onto exported SVG nodes as presentation attributes (no inline style=).
    const origNodes = els.svg.querySelectorAll(
      "rect, path, text, circle"
    );
    const cloneNodes = clone.querySelectorAll(
      "rect, path, text, circle"
    );
    for (let i = 0; i < origNodes.length && i < cloneNodes.length; i++) {
      const cs = window.getComputedStyle(origNodes[i]);
      const dst = cloneNodes[i];
      const tag = dst.tagName.toLowerCase();
      if (cs.fill) dst.setAttribute("fill", cs.fill);
      if (cs.stroke && cs.stroke !== "none") dst.setAttribute("stroke", cs.stroke);
      if (cs.strokeWidth && cs.strokeWidth !== "0px") {
        dst.setAttribute("stroke-width", cs.strokeWidth);
      }
      if (cs.strokeDasharray && cs.strokeDasharray !== "none") {
        dst.setAttribute("stroke-dasharray", cs.strokeDasharray);
      }
      if (cs.strokeOpacity && cs.strokeOpacity !== "1") {
        dst.setAttribute("stroke-opacity", cs.strokeOpacity);
      }
      if (cs.opacity && cs.opacity !== "1") {
        dst.setAttribute("opacity", cs.opacity);
      }
      if (tag === "text") {
        if (cs.fontFamily) dst.setAttribute("font-family", cs.fontFamily);
        if (cs.fontSize) dst.setAttribute("font-size", cs.fontSize);
        if (cs.fontWeight) dst.setAttribute("font-weight", cs.fontWeight);
        if (cs.textAnchor && cs.textAnchor !== "start") {
          dst.setAttribute("text-anchor", cs.textAnchor);
        }
      }
    }

    const bgColor = window.getComputedStyle(els.stage).backgroundColor || "#eef2f8";
    const bgRect = svgEl("rect", {
      x: 0,
      y: 0,
      width: w,
      height: h,
      fill: bgColor,
    });
    const defs = clone.querySelector("defs");
    if (defs && defs.nextSibling) {
      clone.insertBefore(bgRect, defs.nextSibling);
    } else {
      clone.insertBefore(bgRect, clone.firstChild);
    }

    const serializer = new XMLSerializer();
    const xml = '<?xml version="1.0" encoding="UTF-8"?>\n' + serializer.serializeToString(clone);
    const blob = new Blob([xml], { type: "image/svg+xml;charset=utf-8" });
    downloadBlob(blob, "credits-arch-" + state.view + ".svg");
  }

  function exportJsonIr() {
    if (!state.graph) return;
    const json = JSON.stringify(state.graph, null, 2) + "\n";
    const blob = new Blob([json], { type: "application/json;charset=utf-8" });
    downloadBlob(blob, "credits-arch-" + state.view + ".json");
  }

  // ---------- View switching ----------

  async function switchView(view, initialCrateId) {
    if (!VALID_VIEWS.includes(view)) view = "ecosystem";
    state.view = view;
    state.hoveredId = null;

    for (const btn of document.querySelectorAll("[data-view]")) {
      btn.setAttribute("aria-selected", btn.getAttribute("data-view") === view ? "true" : "false");
    }

    setStatus("Loading " + view + " architecture IR…");
    try {
      const graph = await fetchView(view);
      indexGraph(graph);
      renderGraph(graph);
      setStatus("");

      if (initialCrateId && state.nodeById.has(initialCrateId)) {
        state.selectedId = initialCrateId;
        renderInspectorDetail(state.nodeById.get(initialCrateId));
      } else {
        state.selectedId = null;
        els.inspectorDetail.hidden = true;
        els.inspectorEmpty.hidden = false;
      }

      applyVisualState();
      fitToViewport();
      writeHash();
    } catch (err) {
      setStatus("Could not load architecture map: " + String(err.message || err));
    }
  }

  // ---------- Event wiring ----------

  function bindEvents() {
    for (const btn of document.querySelectorAll("[data-view]")) {
      btn.addEventListener("click", () => {
        const nextView = btn.getAttribute("data-view");
        if (nextView !== state.view) {
          switchView(nextView, null);
        }
      });
    }

    for (const pill of document.querySelectorAll("[data-filter]")) {
      pill.addEventListener("click", () => {
        const next = pill.getAttribute("data-filter") || "all";
        state.filter = next;
        for (const p of document.querySelectorAll("[data-filter]")) {
          const active = p.getAttribute("data-filter") === next;
          p.classList.toggle("is-active", active);
          p.setAttribute("aria-pressed", active ? "true" : "false");
        }
        applyVisualState();
      });
    }

    els.searchInput.addEventListener("input", () => {
      state.search = els.searchInput.value;
      applyVisualState();
    });

    els.moduleSearchInput.addEventListener("input", () => {
      state.moduleQuery = els.moduleSearchInput.value;
      if (state.selectedId && state.nodeById.has(state.selectedId)) {
        renderModuleTree(state.nodeById.get(state.selectedId));
      }
    });

    const setTrace = (mode) => {
      state.traceMode = mode;
      els.traceDirect.setAttribute("aria-pressed", mode === "direct" ? "true" : "false");
      els.traceTransitive.setAttribute("aria-pressed", mode === "transitive" ? "true" : "false");
      applyVisualState();
    };
    els.traceDirect.addEventListener("click", () => setTrace("direct"));
    els.traceTransitive.addEventListener("click", () => setTrace("transitive"));

    els.btnZoomIn.addEventListener("click", () => zoomCenter(1.2));
    els.btnZoomOut.addEventListener("click", () => zoomCenter(1 / 1.2));
    els.btnZoomFit.addEventListener("click", fitToViewport);
    els.btnZoomReset.addEventListener("click", () => {
      state.filter = "all";
      state.search = "";
      els.searchInput.value = "";
      for (const p of document.querySelectorAll("[data-filter]")) {
        const active = p.getAttribute("data-filter") === "all";
        p.classList.toggle("is-active", active);
        p.setAttribute("aria-pressed", active ? "true" : "false");
      }
      clearSelection();
      fitToViewport();
    });

    els.btnExportSvg.addEventListener("click", exportSvg);
    els.btnExportJson.addEventListener("click", exportJsonIr);

    els.btnToggleDrawer.addEventListener("click", () => {
      const collapsed = els.workspace.classList.toggle("is-drawer-collapsed");
      els.btnToggleDrawer.setAttribute("aria-expanded", collapsed ? "false" : "true");
      window.setTimeout(fitToViewport, 30);
    });

    els.btnClearSelection.addEventListener("click", clearSelection);
    els.btnFocusNode.addEventListener("click", () => {
      if (state.selectedId) centerOnNode(state.selectedId);
    });

    // Pan & wheel zoom on SVG stage
    els.stage.addEventListener("pointerdown", (ev) => {
      if (ev.button !== 0) return;
      if (ev.target.closest(".node-group")) return;
      state.dragging = true;
      state.dragMoved = false;
      state.dragStartX = ev.clientX;
      state.dragStartY = ev.clientY;
      state.dragOriginTx = state.tx;
      state.dragOriginTy = state.ty;
      els.stage.classList.add("is-panning");
      if (els.stage.setPointerCapture) {
        els.stage.setPointerCapture(ev.pointerId);
      }
    });

    els.stage.addEventListener("pointermove", (ev) => {
      if (!state.dragging) return;
      const dx = ev.clientX - state.dragStartX;
      const dy = ev.clientY - state.dragStartY;
      if (Math.abs(dx) > 3 || Math.abs(dy) > 3) {
        state.dragMoved = true;
      }
      state.tx = state.dragOriginTx + dx;
      state.ty = state.dragOriginTy + dy;
      applyTransform();
    });

    const endDrag = (ev) => {
      if (!state.dragging) return;
      state.dragging = false;
      els.stage.classList.remove("is-panning");
      if (els.stage.releasePointerCapture && ev.pointerId !== undefined) {
        try {
          els.stage.releasePointerCapture(ev.pointerId);
        } catch (_) {
          // ignore if capture already released
        }
      }
    };
    els.stage.addEventListener("pointerup", endDrag);
    els.stage.addEventListener("pointercancel", endDrag);

    els.svg.addEventListener("click", (ev) => {
      if (state.dragMoved) {
        state.dragMoved = false;
        return;
      }
      if (!ev.target.closest(".node-group")) {
        clearSelection();
      }
    });

    els.stage.addEventListener(
      "wheel",
      (ev) => {
        ev.preventDefault();
        const factor = ev.deltaY < 0 ? 1.12 : 1 / 1.12;
        zoomAt(ev.clientX, ev.clientY, factor);
      },
      { passive: false }
    );

    // Keyboard shortcuts
    document.addEventListener("keydown", (ev) => {
      const target = ev.target;
      const inInput =
        target &&
        (target.tagName === "INPUT" ||
          target.tagName === "TEXTAREA" ||
          target.isContentEditable);

      if (ev.key === "Escape") {
        if (inInput && target === els.searchInput && els.searchInput.value) {
          els.searchInput.value = "";
          state.search = "";
          applyVisualState();
          return;
        }
        if (state.selectedId) {
          clearSelection();
        }
        return;
      }

      if (inInput) return;

      if (ev.key === "/") {
        ev.preventDefault();
        els.searchInput.focus();
      } else if (ev.key === "+" || ev.key === "=") {
        ev.preventDefault();
        zoomCenter(1.2);
      } else if (ev.key === "-" || ev.key === "_") {
        ev.preventDefault();
        zoomCenter(1 / 1.2);
      } else if (ev.key === "0") {
        ev.preventDefault();
        fitToViewport();
      }
    });

    window.addEventListener("resize", () => {
      if (state.layout) {
        fitToViewport();
      }
    });

    window.addEventListener("hashchange", () => {
      const parsed = parseHash();
      if (parsed.view !== state.view) {
        switchView(parsed.view, parsed.crate);
      } else if (parsed.crate !== state.selectedId) {
        if (parsed.crate) {
          selectNode(parsed.crate, true);
        } else {
          clearSelection();
        }
      }
    });
  }

  function init() {
    bindEvents();
    const initial = parseHash();
    switchView(initial.view, initial.crate);
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init);
  } else {
    init();
  }
})();
