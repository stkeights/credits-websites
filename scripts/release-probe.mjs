// Accept and refuse for the decisions a visitor or the org builder relies on.
// No browser, no site regeneration, no request to the public network.
//
//   node scripts/release-probe.mjs
//
// from the xcr-websites root.

import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";
import { classify, countU64, health, inspect, normalise, parseJsonPreservingU64, STALE_AFTER_S } from "../web/net/assets/data.js";
import { fmtInt } from "../web/net/assets/ui.js";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const require = createRequire(import.meta.url);
const pay = require(join(root, "web", "com", "pay.js"));

const failures = [];

function fail(what) {
  failures.push(what);
}

function hex(chars) {
  return "ab".repeat(chars / 2) + (chars % 2 === 1 ? "a" : "");
}

function classifyIs(raw, kind, value) {
  const got = classify(raw);
  if (got.kind !== kind || got.value !== value) {
    fail(`xcr-websites.classify ${JSON.stringify(raw)} was ${got.kind} ${JSON.stringify(got.value)}, wanted ${kind} ${JSON.stringify(value)}`);
  }
}

function healthIs(snapshot, level, word) {
  const got = health(snapshot);
  if (got.level !== level || got.word !== word) {
    fail(`xcr-websites.health ${JSON.stringify(snapshot)} was ${got.level} ${got.word}, wanted ${level} ${word}`);
  }
}

function accepted(fragment, kind, bits) {
  let got;
  try {
    got = pay.parse(fragment);
  } catch (e) {
    fail(`xcr-websites.pay accepted ${JSON.stringify(fragment)} was refused ${e && e.kind ? e.kind : e}`);
    return;
  }
  if (got.kind !== kind || got.bits !== bits) {
    fail(`xcr-websites.pay ${JSON.stringify(fragment)} was ${got.kind} bits=${got.bits}, wanted ${kind} bits=${bits}`);
  }
}

function refused(fragment, kind) {
  try {
    pay.parse(fragment);
    fail(`xcr-websites.pay refused ${JSON.stringify(fragment)} was accepted`);
  } catch (e) {
    if (!e || e.kind !== kind) {
      fail(`xcr-websites.pay ${JSON.stringify(fragment)} was ${e && e.kind ? e.kind : e}, wanted ${kind}`);
    }
  }
}

const addr64 = hex(64);
classifyIs("", "empty", "");
classifyIs("   ", "empty", "");
classifyIs("@" + "a".repeat(64), "handle", "@" + "a".repeat(64));
classifyIs("@" + "a".repeat(65), "invalid", "@" + "a".repeat(65));
classifyIs("@", "invalid", "@");
classifyIs("  @Ab.C  ", "handle", "@ab.c");
classifyIs("address:" + hex(6), "address", "address:" + hex(6));
classifyIs("address:" + hex(5), "invalid", "address:" + hex(5));
classifyIs("address:" + hex(134), "address", "address:" + hex(134));
classifyIs("address:" + hex(135), "invalid", "address:" + hex(135));
classifyIs("0", "epoch", 0);
classifyIs("epoch 12", "epoch", 12);
classifyIs("#3", "epoch", 3);
classifyIs("1".repeat(15), "epoch", Number("1".repeat(15)));
classifyIs("0x" + hex(6), "transaction", hex(6));
classifyIs("0x" + hex(5), "invalid", "0x" + hex(5));
classifyIs("0x" + hex(140), "transaction", hex(140));
classifyIs("0x" + hex(141), "invalid", "0x" + hex(141));
classifyIs("not a thing", "invalid", "not a thing");

healthIs({ online: false, ageSeconds: 0, synced: true }, "down", "Offline");
healthIs({ online: true, ageSeconds: STALE_AFTER_S, synced: true }, "ok", "Healthy");
healthIs({ online: true, ageSeconds: STALE_AFTER_S + 1, synced: true }, "warn", "Out of date");
healthIs({ online: true, ageSeconds: 0, synced: false }, "warn", "Syncing");
const mainnetDown = health({ online: false, ageSeconds: 0, synced: true, network: "xcr-mainnet-2027" });
if (!/mainnet/i.test(mainnetDown.answer) || /practice network/i.test(mainnetDown.answer)) {
  fail(`xcr-websites.health mainnet label did not adapt: ${JSON.stringify(mainnetDown)}`);
}

const closed = await inspect("address:" + hex(6));
if (!closed || closed.available !== false) {
  fail(`xcr-websites.inspect a closed lookup was ${JSON.stringify(closed)}`);
}

const pub = "xcr:" + addr64;
accepted(pub, "Public address", null);
accepted(pub + "?amount=1.5", "Public address", 1500000000000n);
accepted(pub + "?amount=25", "Public address", 25000000000000n);
accepted(pub + "?amount=20000000", "Public address", 20000000000000000000n); // > 2^64 bits (u128)
accepted(pub + "?bits=1", "Public address", 1n);
accepted(pub + "?bits=18446744073709551616", "Public address", 18446744073709551616n); // 2^64 fits u128
accepted(pub + "?bits=340282366920938463463374607431768211455", "Public address", 340282366920938463463374607431768211455n); // u128::MAX
accepted(pub + "?chips=1", "Public address", 10000000000n);
accepted(pub + "?amount=0.000000000001", "Public address", 1n);
accepted(pub + "?amount=0.000001", "Public address", 1000000n);
accepted("xcr:address:" + hex(12), "Public address", null);
accepted("xcr:address:" + hex(72), "Public address", null);
accepted("xcr:address/private:" + addr64, "Private address", null);
accepted("xcr:address/private:" + addr64 + "?amount=2.5", "Private address", 2500000000000n);
accepted(encodeURIComponent("xcr:address/private:" + addr64 + "?amount=1"), "Private address", 1000000000000n);
accepted("xcr:address/shielded:" + addr64, "Shielded address", null);
accepted("xcr:address/shielded:" + addr64 + "?amount=4.950000000001", "Shielded address", 4950000000001n);
accepted(encodeURIComponent("xcr:address/shielded:" + addr64 + "?amount=1.25&inv=ORDER-1"), "Shielded address", 1250000000000n);
accepted("xcr:ADDRESS/SHIELDED:" + hex(2440) + "?bits=18446744073709551616", "Shielded address", 18446744073709551616n);
accepted("xcr:xcrsid1_" + addr64, "Private address (short code)", null);
accepted("xcr:@ab", "Handle: paid privately when possible", null);
accepted("xcr:name.xcr", "Handle: paid privately when possible", null);
accepted("xcr:user@example.com", "Domain handle: paid privately", null);
accepted("xcr:$pay.example", "Domain handle: paid privately", null);
accepted(pub + "?note=" + "n".repeat(64), "Public address", null);
accepted(encodeURIComponent(pub + "?amount=1"), "Public address", 1000000000000n);

for (const [bits, want] of [
  [1n, "0.000000000001 XCR"],
  [25000000000000n, "25 XCR"],
  [1250500000000000n, "1,250.5 XCR"],
  [4950000000001n, "4.950000000001 XCR"],
  [18446744073709551616n, "18,446,744.073709551616 XCR"],
  [20000000000000000000n, "20,000,000 XCR"],
]) {
  const got = pay.xcr(bits);
  if (got !== want) {
    fail(`xcr-websites.pay xcr(${bits}) was ${JSON.stringify(got)}, wanted ${JSON.stringify(want)}`);
  }
}

refused("xcr:address:" + hex(11), "recipient");
refused("xcr:address:" + hex(73), "recipient");
refused("xcr:address/private:" + hex(63), "recipient");
refused("xcr:address/private:short", "recipient");
refused("xcr:address/shielded:" + hex(63), "recipient");
refused("xcr:address/shielded:short", "recipient");
refused("xcr:foo/bar", "recipient");
refused("xcr:address/private/" + addr64, "recipient");
refused("xcr:address/private:" + addr64 + "/extra", "recipient");
refused("xcr:address/shielded/" + addr64, "recipient");
refused("xcr:address/shielded:" + addr64 + "/extra", "recipient");
refused("xcr:../" + addr64, "recipient");
refused("xcr:foo\\bar", "recipient");
refused("xcr:xcrsid1_" + hex(63), "recipient");
refused("xcr:@", "recipient");
refused("hello", "none");
refused("xcr://other", "none");
refused("xcr://claim", "cash");
refused("xcr%3a%2f%2fclaim", "cash");
refused("a".repeat(8193), "long");
refused("a".repeat(8192), "none");
refused(pub + "?", "damaged");
refused(pub + "?amount=0", "damaged");
refused(pub + "?amount=0.0000000000001", "damaged"); // 13 fractional digits rejected
refused(pub + "?bits=0", "damaged");
refused(pub + "?bits=340282366920938463463374607431768211456", "damaged"); // 2^128 overflows u128
refused(pub + "?amount=1&bits=1", "damaged");
refused(pub + "?nope=1", "damaged");
refused(pub + "?note=", "damaged");
refused(pub + "?note=" + "n".repeat(65), "damaged");
refused(pub + "?note=%0A", "damaged");
refused(pub + "?note=%00", "hidden");
refused(pub + "?note=%E2%80%8B", "hidden");

// u64 counters above Number.MAX_SAFE_INTEGER (2^53 - 1) must preserve exact digits without Number() rounding.
const parsedSnap = parseJsonPreservingU64(
  `{"generated_unix":1798761600,"network":"xcr-mainnet-2027","network_online":true,"consensus_synced":true,"epoch":42,"circulating_supply":"100.000000000000","total_burned":"0.000000000000","finalized_tx_count":9007199254740993,"canonical_state_root":"${addr64}"}`,
  ["finalized_tx_count"]
);
const normSnap = normalise(parsedSnap);
if (normSnap.finalizedTx !== "9007199254740993" || !(normSnap.finalizedTx > 0)) {
  fail(`xcr-websites.net u64 finalized_tx_count lost precision: ${JSON.stringify(normSnap.finalizedTx)}`);
}
const normStrField = normalise({
  generated_unix: 1798761600,
  network: "xcr-mainnet-2027",
  network_online: true,
  consensus_synced: true,
  epoch: 42,
  finalized_tx_count: 9007199254740992, // already-rounded JS number must be overridden by *_str
  finalized_tx_count_str: "18446744073709551615",
});
if (normStrField.finalizedTx !== "18446744073709551615") {
  fail(`xcr-websites.net finalized_tx_count_str was ${JSON.stringify(normStrField.finalizedTx)}`);
}
const parsedInspect = parseJsonPreservingU64(
  `{"found":true,"type":"account","nonce":18446744073709551615}`,
  ["nonce"]
);
if (countU64(parsedInspect.nonce) !== "18446744073709551615") {
  fail(`xcr-websites.net u64 nonce lost precision: ${JSON.stringify(parsedInspect.nonce)}`);
}
if (countU64("18446744073709551616") !== null || countU64(-1) !== null || countU64(9007199254740992) !== null) {
  fail("xcr-websites.net countU64 accepted out-of-range or precision-lost value");
}
for (const [val, want] of [
  [null, "–"],
  [undefined, "–"],
  [0, "0"],
  [1234567, "1,234,567"],
  ["9007199254740993", "9,007,199,254,740,993"],
  [9007199254740993n, "9,007,199,254,740,993"],
  ["18446744073709551615", "18,446,744,073,709,551,615"],
  [18446744073709551615n, "18,446,744,073,709,551,615"],
]) {
  const got = fmtInt(val);
  if (got !== want) {
    fail(`xcr-websites.net fmtInt(${String(val)}) was ${JSON.stringify(got)}, wanted ${JSON.stringify(want)}`);
  }
}

const out = mkdtempSync(join(tmpdir(), "credits-org-probe-"));
let org = "not run";
try {
  const compile = spawnSync(
    "rustc",
    ["--edition", "2021", "--test", join("web", "org", "tools", "build.rs"), "--out-dir", out],
    { cwd: root, encoding: "utf8" }
  );
  if (compile.status !== 0) {
    fail(`xcr-websites.org the builder did not compile:\n${compile.stderr || compile.stdout}`);
  } else {
    const exe = join(out, process.platform === "win32" ? "build.exe" : "build");
    const env = { ...process.env };
    delete env.XCR_CORE_DIR;
    const run = spawnSync(exe, ["--exact", "release_probe::the_release_probe_passes"], {
      cwd: root,
      encoding: "utf8",
      env,
    });
    org = (run.stdout || "") + (run.stderr || "");
    if (run.status !== 0) {
      fail(`xcr-websites.org the builder probe failed:\n${org}`);
    }
  }
} finally {
  rmSync(out, { recursive: true, force: true });
}

const lines = [
  "component xcr-websites classify pay health inspect org-builder",
  "xcr-websites.classify empty_handle_address_epoch_transaction_accepted invalid_refused",
  "xcr-websites.pay request_accepted cash_long_damaged_hidden_recipient_refused",
  "xcr-websites.health offline_refused fresh_accepted stale_and_syncing_warned",
  "xcr-websites.inspect closed_lookup_refused",
  "xcr-websites.org upgrades_accepted missing_source_refused",
];

if (failures.length > 0) {
  console.error(failures.join("\n"));
  process.exit(1);
}
for (const line of lines) console.log(line);
