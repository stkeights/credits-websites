#!/usr/bin/env node
// Validates web/net/status/summary.json and deterministically generates an RFC 4287 Atom 1.0
// feed (feed.atom) with zero third-party dependencies.
//
// Usage:
//   node scripts/build-status-feed.mjs
//   node scripts/build-status-feed.mjs --out target/sites/net/status/feed.atom

import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const srcPath = join(root, "web", "net", "status", "summary.json");

let outPath = join(root, "web", "net", "status", "feed.atom");
const args = process.argv.slice(2);
for (let i = 0; i < args.length; i += 1) {
  if (args[i] === "--out" && args[i + 1]) {
    outPath = resolve(args[i + 1]);
    i += 1;
  }
}

const VALID_INDICATORS = new Set(["none", "minor", "major", "critical", "maintenance"]);
const VALID_COMPONENT_STATUSES = new Set([
  "operational",
  "degraded_performance",
  "partial_outage",
  "major_outage",
  "under_maintenance",
]);
const VALID_LIVE_SIGNALS = new Set(["none", "online", "consensus", "gateway"]);
const VALID_DAY_STATUSES = new Set(["operational", "degraded", "outage", "maintenance"]);
const VALID_INCIDENT_STATES = new Set(["investigating", "identified", "monitoring", "resolved"]);
const VALID_SEVERITIES = new Set(["SEV-1", "SEV-2", "SEV-3"]);
const VALID_WORK_STATUSES = new Set(["planned", "in_progress", "in_review", "completed"]);
const VALID_PHASES = new Set([
  "drafted",
  "audited",
  "code_released",
  "signalling",
  "grace_window",
  "active",
]);

function assert(cond, msg) {
  if (!cond) {
    throw new Error(`summary.json validation failed: ${msg}`);
  }
}

function isIsoTimestamp(value) {
  return typeof value === "string" && /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$/.test(value) && !Number.isNaN(Date.parse(value));
}

function isIsoDate(value) {
  return typeof value === "string" && /^\d{4}-\d{2}-\d{2}$/.test(value) && !Number.isNaN(Date.parse(`${value}T00:00:00Z`));
}

function xmlEscape(str) {
  return String(str)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&apos;");
}

const raw = readFileSync(srcPath, "utf8");
const data = JSON.parse(raw);

assert(data.schema_version === 1, "schema_version must be 1");
assert(data.page && typeof data.page.name === "string" && data.page.url, "page metadata missing");
assert(isIsoTimestamp(data.page.updated_at), "page.updated_at must be UTC ISO-8601 (YYYY-MM-DDTHH:MM:SSZ)");
assert(data.status && VALID_INDICATORS.has(data.status.indicator), `invalid status.indicator: ${data.status?.indicator}`);
assert(typeof data.status.funds_safe === "boolean", "status.funds_safe must be boolean");
assert(Array.isArray(data.components) && data.components.length > 0, "components must be a non-empty array");

const componentIds = new Set();
for (const c of data.components) {
  assert(typeof c.id === "string" && c.id.length > 0, "component missing id");
  assert(!componentIds.has(c.id), `duplicate component id: ${c.id}`);
  componentIds.add(c.id);
  assert(VALID_COMPONENT_STATUSES.has(c.status), `invalid status on component ${c.id}: ${c.status}`);
  assert(VALID_LIVE_SIGNALS.has(c.live_signal || "none"), `invalid live_signal on ${c.id}`);
}

assert(Array.isArray(data.daily_history), "daily_history must be an array");
for (const d of data.daily_history) {
  assert(isIsoDate(d.date), `invalid daily_history date: ${d.date}`);
  assert(VALID_DAY_STATUSES.has(d.status), `invalid daily_history status on ${d.date}: ${d.status}`);
}

assert(Array.isArray(data.incidents), "incidents must be an array");
for (const inc of data.incidents) {
  assert(typeof inc.id === "string" && inc.id.length > 0, "incident missing id");
  assert(VALID_SEVERITIES.has(inc.severity), `invalid severity on ${inc.id}: ${inc.severity}`);
  assert(VALID_INCIDENT_STATES.has(inc.state), `invalid state on ${inc.id}: ${inc.state}`);
  assert(isIsoTimestamp(inc.started_at), `invalid started_at on ${inc.id}`);
  assert(isIsoTimestamp(inc.updated_at), `invalid updated_at on ${inc.id}`);
  assert(inc.resolved_at === null || isIsoTimestamp(inc.resolved_at), `invalid resolved_at on ${inc.id}`);
  assert(Array.isArray(inc.affected_components), `affected_components missing on ${inc.id}`);
  for (const cid of inc.affected_components) {
    assert(componentIds.has(cid), `unknown affected_component ${cid} on ${inc.id}`);
  }
  assert(Array.isArray(inc.updates) && inc.updates.length > 0, `updates missing on ${inc.id}`);
  for (const u of inc.updates) {
    assert(VALID_INCIDENT_STATES.has(u.state), `invalid update state on ${inc.id}: ${u.state}`);
    assert(isIsoTimestamp(u.timestamp), `invalid update timestamp on ${inc.id}`);
  }
}

assert(Array.isArray(data.ongoing_work), "ongoing_work must be an array");
for (const w of data.ongoing_work) {
  assert(typeof w.id === "string" && w.id.length > 0, "ongoing_work item missing id");
  assert(VALID_WORK_STATUSES.has(w.status), `invalid ongoing_work status on ${w.id}: ${w.status}`);
}

assert(Array.isArray(data.protocol_changes), "protocol_changes must be an array");
for (const p of data.protocol_changes) {
  assert(typeof p.id === "string" && p.id.length > 0, "protocol_change missing id");
  assert(VALID_PHASES.has(p.phase), `invalid protocol_change phase on ${p.id}: ${p.phase}`);
  assert(p.activation_epoch === null || (Number.isInteger(p.activation_epoch) && p.activation_epoch >= 0), `invalid activation_epoch on ${p.id}`);
}

assert(Array.isArray(data.remediations), "remediations must be an array");
for (const r of data.remediations) {
  assert(typeof r.id === "string" && r.id.length > 0, "remediation missing id");
  assert(isIsoDate(r.date), `invalid remediation date on ${r.id}`);
  assert(isIsoTimestamp(r.timestamp), `invalid remediation timestamp on ${r.id}`);
}

const entries = [];
const baseUrl = data.page.url.replace(/\/$/, "");

for (const inc of data.incidents) {
  const lines = [
    `Severity: ${inc.severity} · State: ${inc.state.toUpperCase()}`,
    inc.funds_safe ? "Funds safety: All funds and finalized balances remain 100% safe." : "Funds safety: See advisory details.",
    `For users: ${inc.user_impact}`,
    `For node operators: ${inc.operator_action}`,
    "",
    "Timeline:",
    ...inc.updates.map((u) => `- [${u.timestamp}] (${u.state.toUpperCase()}) ${u.body}`),
  ];
  entries.push({
    id: `urn:xcr-credits:status:incident:${inc.id}`,
    title: `[${inc.severity} · ${inc.state.toUpperCase()}] ${inc.title}`,
    link: `${baseUrl}/#${encodeURIComponent(inc.id)}`,
    updated: inc.updated_at,
    published: inc.started_at,
    category: "incident",
    summary: lines.join("\n"),
  });
}

for (const p of data.protocol_changes) {
  const lines = [
    `Phase: ${p.phase.replace(/_/g, " ").toUpperCase()} · Activation: ${p.activation_display}`,
    p.funds_guarantee,
    "",
    p.summary,
    "",
    "Operator actions:",
    ...(p.operator_actions || []).map((a) => `- ${a}`),
  ];
  entries.push({
    id: `urn:xcr-credits:status:protocol:${p.id}`,
    title: `[Protocol Advisory] ${p.name}`,
    link: `${baseUrl}/#${encodeURIComponent(p.id)}`,
    updated: data.page.updated_at,
    published: data.page.updated_at,
    category: "protocol-change",
    summary: lines.join("\n"),
  });
}

for (const r of data.remediations) {
  const lines = [
    `Release: ${r.release} · Category: ${r.category}`,
    `Impact: ${r.impact}`,
    r.summary,
    `Verification: ${r.verification}`,
  ];
  entries.push({
    id: `urn:xcr-credits:status:remediation:${r.id}`,
    title: `[Remediation · ${r.release}] ${r.title}`,
    link: `${baseUrl}/#${encodeURIComponent(r.id)}`,
    updated: r.timestamp,
    published: r.timestamp,
    category: "remediation",
    summary: lines.join("\n"),
  });
}

entries.sort((a, b) => Date.parse(b.updated) - Date.parse(a.updated) || a.id.localeCompare(b.id));

const atomLines = [
  '<?xml version="1.0" encoding="utf-8"?>',
  '<feed xmlns="http://www.w3.org/2005/Atom">',
  `  <title>${xmlEscape(data.page.name)}</title>`,
  `  <subtitle>${xmlEscape(data.status.description)}</subtitle>`,
  `  <id>urn:xcr-credits:status:feed:v1</id>`,
  `  <updated>${xmlEscape(data.page.updated_at)}</updated>`,
  `  <link rel="alternate" type="text/html" href="${xmlEscape(data.page.url)}"/>`,
  `  <link rel="self" type="application/atom+xml" href="${xmlEscape(data.page.feed_url)}"/>`,
  "  <author>",
  "    <name>Credits Network Contributors</name>",
  "    <uri>https://xcr-credits.net/status/</uri>",
  "  </author>",
];

for (const e of entries) {
  atomLines.push("  <entry>");
  atomLines.push(`    <id>${xmlEscape(e.id)}</id>`);
  atomLines.push(`    <title>${xmlEscape(e.title)}</title>`);
  atomLines.push(`    <link rel="alternate" type="text/html" href="${xmlEscape(e.link)}"/>`);
  atomLines.push(`    <published>${xmlEscape(e.published)}</published>`);
  atomLines.push(`    <updated>${xmlEscape(e.updated)}</updated>`);
  atomLines.push(`    <category term="${xmlEscape(e.category)}"/>`);
  atomLines.push(`    <summary type="text">${xmlEscape(e.summary)}</summary>`);
  atomLines.push("  </entry>");
}

atomLines.push("</feed>");
atomLines.push("");

mkdirSync(dirname(outPath), { recursive: true });
writeFileSync(outPath, atomLines.join("\n"), "utf8");
console.log(`validated summary.json and wrote ${entries.length} Atom entries to ${outPath}`);
