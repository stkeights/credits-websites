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

// xcr-credits.net: the one place the site gets aggregate network data from.
//
// Reads the periodic network-only snapshot published by `xcr-explorer --snapshot` as explorer.json
// on the `explorer-data` branch (carrying strictly aggregate network and ledger totals, with no
// individual device listings, regions, or private transaction amounts).

const GATEWAY = "https://live.xcr-credits.net";
const SNAPSHOT_URL = "https://raw.githubusercontent.com/stkeights/credits/explorer-data/explorer.json";

/** Seconds after which a snapshot counts as out of date (tolerates brief CDN/publisher jitter). */
export const STALE_AFTER_S = 5 * 60;
/** Seconds without an epoch advance before the network is flagged as delayed (expected ~60 s/epoch). */
export const EPOCH_STALL_AFTER_S = 10 * 60;
/** How often pages re-read live network state (paused automatically when the tab is hidden). */
export const REFRESH_MS = 1000;
export const RAW_SNAPSHOT_URL = SNAPSHOT_URL;
export const LOOKUPS_AVAILABLE = GATEWAY !== null;
export const SEARCH_PLACEHOLDER = LOOKUPS_AVAILABLE
  ? "Payment, address, @handle or epoch"
  : "Epoch number (e.g. 1200)";

/**
 * A snapshot file on this site itself, named by `?data=/path` (used to preview a snapshot before
 * it is published). Anything that resolves to another origin is ignored: a browser reads
 * "/\\host" and "/<tab>/host" as "//host", so the path is resolved first and its origin checked,
 * not its first characters.
 */
function sameOriginOverride() {
  const raw = new URLSearchParams(location.search).get("data");
  if (!raw || !raw.startsWith("/")) return null;
  let url;
  try {
    url = new URL(raw, location.origin);
  } catch {
    return null;
  }
  return url.origin === location.origin ? url.pathname + url.search : null;
}

function amount(s) {
  const m = /([0-9]+(?:\.[0-9]+)?)/.exec(String(s ?? ""));
  return m ? m[1] : "0";
}
const U64_MAX = 18446744073709551615n;
const count = (n) => (Number.isSafeInteger(n) && n >= 0 ? n : null);

/**
 * Parses a non-negative `u64` counter without IEEE-754 precision loss above `2^53 - 1`.
 * Preserves canonical decimal digit strings for string/BigInt inputs (and large JSON integer
 * literals quoted before `JSON.parse`), while keeping safe JS integers working cleanly.
 */
export function countU64(n) {
  if (typeof n === "bigint") {
    return n >= 0n && n <= U64_MAX ? n.toString() : null;
  }
  if (typeof n === "string") {
    const s = n.trim();
    if (!/^[0-9]{1,20}$/.test(s)) return null;
    const v = BigInt(s);
    return v <= U64_MAX ? v.toString() : null;
  }
  if (Number.isSafeInteger(n) && n >= 0) return n;
  return null;
}

/**
 * Quotes unquoted 16..20-digit unsigned integer literals for known `u64` counter fields before
 * `JSON.parse` so values above `Number.MAX_SAFE_INTEGER` (`9007199254740991`) never lose precision.
 */
export function parseJsonPreservingU64(rawText, fields) {
  const pattern = new RegExp(`([,{]\\s*"(?:${fields.join("|")})"\\s*:\\s*)([0-9]{16,20})(?=[\\s,}\\]])`, "g");
  return JSON.parse(String(rawText).replace(pattern, '$1"$2"'));
}

/** Latest time a snapshot can claim: the largest a Date holds is far beyond any real one. */
const MAX_UNIX_S = 4102444800; // 2100-01-01
const isHex64 = (s) => typeof s === "string" && /^[0-9a-f]{64}$/i.test(s);

export function normalise(d, source = "live") {
  const online = d.network_online === true;
  const stateRoot = isHex64(d.canonical_state_root) ? d.canonical_state_root.toLowerCase() : null;
  const generatedAt = new Date(d.generated_unix * 1000);
  const genesis = typeof d.mainnet_genesis_utc === "string" ? Date.parse(d.mainnet_genesis_utc) : NaN;
  const epochChangedUnix = Number.isFinite(d.epoch_changed_unix)
    && d.epoch_changed_unix > 0
    && d.epoch_changed_unix <= MAX_UNIX_S
    ? d.epoch_changed_unix
    : null;
  const epochChangedAt = epochChangedUnix !== null ? new Date(epochChangedUnix * 1000) : null;
  const epochAgeSeconds = epochChangedAt !== null
    ? Math.max(0, (Date.now() - epochChangedAt.getTime()) / 1000)
    : null;
  const epochStalled = online && epochAgeSeconds !== null && epochAgeSeconds > EPOCH_STALL_AFTER_S;
  return {
    source,
    generatedAt,
    ageSeconds: Math.max(0, (Date.now() - generatedAt.getTime()) / 1000),
    epochChangedAt,
    epochAgeSeconds,
    epochStalled,
    network: typeof d.network === "string" ? d.network.slice(0, 64) : "",
    mainnetGenesis: Number.isNaN(genesis) ? new Date("2027-01-01T00:00:00Z") : new Date(genesis),
    online,
    synced: d.consensus_synced === true,
    epoch: online ? count(d.epoch) : null,
    supply: online ? amount(d.circulating_supply) : null,
    burned: online ? amount(d.total_burned) : null,
    finalizedTx: online ? (countU64(d.finalized_tx_count_str) ?? countU64(d.finalized_tx_count)) : null,
    activeMiners: online ? count(d.active_miners) : null,
    stateRoot,
  };
}

export function isMainnet(s) {
  const id = String(s?.network ?? "").toLowerCase();
  return id === "xcr-mainnet-2027" || id.includes("mainnet");
}

/** Human-readable network label derived from the snapshot's chain domain (`xcr-mainnet-2027` vs testnet). */
export function networkLabel(s) {
  const id = String(s?.network ?? "").toLowerCase();
  if (id === "xcr-mainnet-2027" || id.includes("mainnet")) return "Credits mainnet";
  if (id.includes("devnet")) return "local devnet";
  return "practice network";
}

/** Sentence-subject network phrasing ("Credits mainnet" vs "The practice network"). */
export function networkSubject(s) {
  return isMainnet(s) ? "Credits mainnet" : `The ${networkLabel(s)}`;
}

/** Prepositional-object network phrasing ("Credits mainnet" vs "the practice network"). */
export function networkObject(s) {
  return isMainnet(s) ? "Credits mainnet" : `the ${networkLabel(s)}`;
}

/**
 * Overall network health, in plain words, from a normalised snapshot.
 * level: "ok" | "warn" | "down"
 */
export function health(s) {
  const subj = networkSubject(s);
  const obj = networkObject(s);
  if (!s.online) {
    return {
      level: "down",
      word: "Offline",
      answer: `No. ${subj} isn't answering right now.`,
      title: `${subj} is offline`,
      detail: "The last network snapshot received no response from the mesh.",
    };
  }
  if (s.ageSeconds > STALE_AFTER_S) {
    return {
      level: "warn",
      word: "Out of date",
      answer: "We can't say for sure: the last snapshot is over 5 minutes old.",
      title: "Status may be out of date",
      detail: "The last network snapshot is older than 5 minutes.",
    };
  }
  if (s.epochStalled) {
    return {
      level: "warn",
      word: "Delayed",
      answer: `Online, but epoch sealing on ${obj} is delayed.`,
      title: `${subj} epoch sealing is delayed`,
      detail: "Nodes are online, but the latest epoch hasn't advanced for over 10 minutes (expected about every 60 seconds).",
    };
  }
  if (s.synced) {
    return {
      level: "ok",
      word: "Healthy",
      answer: `Yes. ${subj} is online and confirming payments.`,
      title: `${subj} is online and in sync`,
      detail: "Nodes agree on the latest epoch and ledger state root.",
    };
  }
  return {
    level: "warn",
    word: "Syncing",
    answer: `Online, catching up on the latest epoch on ${obj}.`,
    title: `${subj} is online and catching up`,
    detail: "Nodes are synchronising the latest epoch transition.",
  };
}

async function fetchSnapshotJson(url, cacheMode, source) {
  const r = await fetch(url, { cache: cacheMode, credentials: "omit", referrerPolicy: "no-referrer" });
  if (!r.ok) throw new Error(`HTTP ${r.status}`);
  const d = parseJsonPreservingU64(await r.text(), ["finalized_tx_count"]);
  if (!d || typeof d !== "object" || !Number.isFinite(d.generated_unix) || d.generated_unix < 0 || d.generated_unix > MAX_UNIX_S) throw new Error("Unexpected snapshot format");
  return normalise(d, source);
}

/** Reads the latest snapshot from the live gateway, falling back to the periodic GitHub snapshot. */
export async function snapshot() {
  const override = sameOriginOverride();
  if (override) return fetchSnapshotJson(override, "no-store", "fallback");
  if (GATEWAY) {
    try {
      return await fetchSnapshotJson(`${GATEWAY}/api/explorer`, "default", "live");
    } catch {
      // Fall back to the periodic GitHub snapshot if the live gateway is briefly unreachable.
    }
  }
  return fetchSnapshotJson(`${SNAPSHOT_URL}?t=${Math.floor(Date.now() / 30000)}`, "no-store", "fallback");
}

export function classify(raw) {
  const q = String(raw ?? "").trim();
  if (!q) return { kind: "empty", value: "" };
  if (/^@[a-z0-9_.-]{1,64}$/i.test(q)) return { kind: "handle", value: q.toLowerCase() };
  if (/^address:[0-9a-f]{6,134}$/i.test(q)) return { kind: "address", value: q.toLowerCase() };
  const epoch = /^(?:epoch\s*|#)?([0-9]{1,15})$/i.exec(q);
  if (epoch) return { kind: "epoch", value: Number(epoch[1]) };
  const hex = /^(?:0x)?([0-9a-f]{6,140})$/i.exec(q);
  if (hex) return { kind: "transaction", value: hex[1].toLowerCase() };
  return { kind: "invalid", value: q };
}

export async function inspect(query) {
  if (!GATEWAY) return { available: false };
  const r = await fetch(`${GATEWAY}/api/inspect?q=${encodeURIComponent(query)}`, { cache: "no-store", credentials: "omit", referrerPolicy: "no-referrer" });
  if (!r.ok) throw new Error(`HTTP ${r.status}`);
  const d = parseJsonPreservingU64(await r.text(), ["nonce"]);
  if (d && d.found && d.type === "account") {
    d.balance = amount(d.balance);
    d.nonce = countU64(d.nonce_str) ?? countU64(d.nonce);
  }
  return { available: true, ...d };
}
