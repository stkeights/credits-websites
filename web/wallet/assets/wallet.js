// SPDX-License-Identifier: Apache-2.0
// Credits (XCR) Non-Custodial Browser Wallet — Zero-CDN Vanilla ES Module + Rust WASM

const GATEWAY_BASE = "https://live.xcr-credits.net";
const NETWORK_MAINNET = 0;
const IDB_NAME = "xcr_wallet_vault_v1";
const IDB_STORE = "vault";
const IDB_KEY = "primary_xcrenc06";
const BITS_PER_CREDIT = 1_000_000_000_000n;

let wasm = null;
let activeWallet = null; // { masterSeedBytes: Uint8Array, payable_address, stealth_uri, nonce, balance_bits }
let activeBlobBytes = null;

const $ = (id) => document.getElementById(id);

function showBanner(msg, isErr = false) {
  const el = $("status-banner");
  el.textContent = msg;
  el.style.borderColor = isErr ? "#f87171" : "#34d399";
  el.hidden = false;
}

function hexToBytes(hex) {
  const clean = hex.trim();
  if (clean.length % 2 !== 0) throw new Error("Odd hex length");
  const out = new Uint8Array(clean.length / 2);
  for (let i = 0; i < out.length; i++) {
    const v = Number.parseInt(clean.slice(i * 2, i * 2 + 2), 16);
    if (Number.isNaN(v)) throw new Error("Invalid hex");
    out[i] = v;
  }
  return out;
}

function bytesToHex(bytes) {
  return Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");
}

function parseXcrToBits(text) {
  const s = text.trim();
  if (!/^\d+(\.\d{1,12})?$/.test(s)) {
    throw new Error("Enter a valid positive XCR amount (up to 12 decimals).");
  }
  const [whole, frac = ""] = s.split(".");
  return BigInt(whole) * BITS_PER_CREDIT + BigInt(frac.padEnd(12, "0"));
}

function formatBitsToXcr(bits) {
  const v = BigInt(bits);
  const whole = v / BITS_PER_CREDIT;
  const frac = (v % BITS_PER_CREDIT).toString().padStart(12, "0");
  return `${whole}.${frac} XCR`;
}

async function initWasm() {
  const resp = await fetch("assets/wallet.wasm");
  if (!resp.ok) {
    throw new Error(`Failed to load assets/wallet.wasm (${resp.status})`);
  }
  const bytes = await resp.arrayBuffer();
  const inst = await WebAssembly.instantiate(bytes, {});
  wasm = inst.instance.exports;
}

function withWasmBuf(bytes, fn) {
  const ptr = wasm.wasm_alloc(bytes.length);
  if (!ptr) throw new Error("WASM allocation failed");
  try {
    new Uint8Array(wasm.memory.buffer, ptr, bytes.length).set(bytes);
    return fn(ptr, bytes.length);
  } finally {
    wasm.wasm_free(ptr, bytes.length);
  }
}

function readWasmJson() {
  const ptr = wasm.xcr_last_result_ptr();
  const len = wasm.xcr_last_result_len();
  const raw = new Uint8Array(wasm.memory.buffer, ptr, len).slice();
  wasm.xcr_clear_result();
  const obj = JSON.parse(new TextDecoder().decode(raw));
  if (obj.error) throw new Error(obj.error);
  return obj;
}

function openVaultDb() {
  return new Promise((resolve, reject) => {
    const req = indexedDB.open(IDB_NAME, 1);
    req.onupgradeneeded = () => req.result.createObjectStore(IDB_STORE);
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}

async function saveVaultBlob(blobBytes) {
  const db = await openVaultDb();
  return new Promise((resolve, reject) => {
    const tx = db.transaction(IDB_STORE, "readwrite");
    tx.objectStore(IDB_STORE).put(blobBytes, IDB_KEY);
    tx.oncomplete = () => resolve();
    tx.onerror = () => reject(tx.error);
  });
}

async function loadVaultBlob() {
  const db = await openVaultDb();
  return new Promise((resolve, reject) => {
    const tx = db.transaction(IDB_STORE, "readonly");
    const req = tx.objectStore(IDB_STORE).get(IDB_KEY);
    req.onsuccess = () => resolve(req.result || null);
    req.onerror = () => reject(req.error);
  });
}

function sealSeedToXcrEnc06(seedBytes, passphrase) {
  const passBytes = new TextEncoder().encode(passphrase);
  const salt = crypto.getRandomValues(new Uint8Array(16));
  const noise = crypto.getRandomValues(new Uint8Array(65));
  const slotIndex = crypto.getRandomValues(new Uint8Array(1))[0] & 1;
  return withWasmBuf(seedBytes, (sPtr) =>
    withWasmBuf(passBytes, (pPtr, pLen) =>
      withWasmBuf(salt, (saltPtr) =>
        withWasmBuf(noise, (nPtr) => {
          wasm.xcr_wallet_encrypt_xcrenc06(sPtr, pPtr, pLen, saltPtr, nPtr, slotIndex);
          const res = readWasmJson();
          return hexToBytes(res.blob_hex);
        })
      )
    )
  );
}

function openBlobInWasm(blobBytes, passphrase) {
  const passBytes = new TextEncoder().encode(passphrase);
  return withWasmBuf(blobBytes, (bPtr, bLen) =>
    withWasmBuf(passBytes, (pPtr, pLen) => {
      wasm.xcr_wallet_decrypt_xcrenc06(bPtr, bLen, pPtr, pLen, NETWORK_MAINNET);
      return readWasmJson();
    })
  );
}

function openDashboard(derived, blobBytes) {
  activeWallet = {
    masterSeedBytes: hexToBytes(derived.master_seed_hex),
    payable_address: derived.payable_address,
    stealth_uri: derived.stealth_uri,
    nonce: 0,
    balance_bits: 0n,
  };
  activeBlobBytes = blobBytes;
  $("view-onboarding").hidden = true;
  $("view-dashboard").hidden = false;
  $("btn-lock").hidden = false;
  $("addr-display").textContent = activeWallet.payable_address;
  $("recv-address").textContent = activeWallet.payable_address;
  $("recv-stealth").textContent = activeWallet.stealth_uri;
  refreshBalance();
}

function lockWallet() {
  if (activeWallet && activeWallet.masterSeedBytes) {
    activeWallet.masterSeedBytes.fill(0);
  }
  activeWallet = null;
  $("view-dashboard").hidden = true;
  $("view-onboarding").hidden = false;
  $("btn-lock").hidden = true;
  showBanner("Wallet locked and keys wiped from browser memory.");
}

async function refreshBalance() {
  if (!activeWallet) return;
  try {
    const url = `${GATEWAY_BASE}/api/wallet/account?address=${encodeURIComponent(activeWallet.payable_address)}`;
    const resp = await fetch(url);
    const data = await resp.json();
    if (data.error) throw new Error(data.error);
    activeWallet.balance_bits = BigInt(data.balance_bits || "0");
    activeWallet.nonce = Number(data.nonce || 0);
    $("bal-display").textContent = formatBitsToXcr(activeWallet.balance_bits);
    $("merkle-chip").textContent = data.merkle_verified
      ? `Merkle Verified · Epoch ${data.epoch}`
      : `Live Gateway · Epoch ${data.epoch || "—"}`;
    $("acct-meta").textContent = `Nonce: ${activeWallet.nonce} · Epoch: ${data.epoch || "—"} · State root: ${(data.state_root || "").slice(0, 16)}…`;
  } catch (err) {
    $("merkle-chip").textContent = "Gateway unreachable (offline)";
    showBanner(`Balance refresh failed: ${err.message}`, true);
  }
}

async function resolveRecipient(rawInput) {
  const trimmed = rawInput.trim();
  if (trimmed.startsWith("@") || trimmed.endsWith(".xcr")) {
    const resp = await fetch(`${GATEWAY_BASE}/api/wallet/handle?name=${encodeURIComponent(trimmed)}`);
    const data = await resp.json();
    if (!data.found || !data.address) {
      throw new Error(`Handle ${trimmed} not found on-chain.`);
    }
    return data.address;
  }
  const bytes = new TextEncoder().encode(trimmed);
  const valid = withWasmBuf(bytes, (ptr, len) => wasm.xcr_wallet_validate_address(ptr, len));
  if (valid !== 1) {
    throw new Error("Invalid recipient address (expected checksummed address:... or @handle.xcr).");
  }
  return trimmed;
}

function wireTabs() {
  const tabs = [
    ["tab-create", "form-create"],
    ["tab-unlock", "form-unlock"],
    ["tab-import", "form-import"],
  ];
  for (const [tabId, formId] of tabs) {
    $(tabId).addEventListener("click", () => {
      for (const [otherTab, otherForm] of tabs) {
        const active = otherTab === tabId;
        $(otherTab).classList.toggle("active", active);
        $(otherTab).setAttribute("aria-selected", String(active));
        $(otherForm).hidden = !active;
      }
    });
  }
}

async function main() {
  wireTabs();
  try {
    await initWasm();
  } catch (err) {
    showBanner(`WASM engine failed to initialize: ${err.message}`, true);
    return;
  }

  const saved = await loadVaultBlob().catch(() => null);
  if (saved) {
    $("tab-unlock").click();
  }

  $("form-create").addEventListener("submit", async (ev) => {
    ev.preventDefault();
    try {
      const p1 = $("create-pass").value;
      const p2 = $("create-pass2").value;
      if (p1 !== p2) throw new Error("Passphrases do not match.");
      const entropy = crypto.getRandomValues(new Uint8Array(32));
      const derived = withWasmBuf(entropy, (ptr) => {
        wasm.xcr_wallet_create(ptr, NETWORK_MAINNET);
        return readWasmJson();
      });
      entropy.fill(0);
      const seedBytes = hexToBytes(derived.master_seed_hex);
      const blob = sealSeedToXcrEnc06(seedBytes, p1);
      seedBytes.fill(0);
      await saveVaultBlob(blob);
      $("create-pass").value = "";
      $("create-pass2").value = "";
      openDashboard(derived, blob);
      showBanner("Wallet created & sealed locally as XCRENC06. Download a .xcrwallet backup now.");
    } catch (err) {
      showBanner(err.message, true);
    }
  });

  $("form-unlock").addEventListener("submit", async (ev) => {
    ev.preventDefault();
    try {
      const blob = await loadVaultBlob();
      if (!blob) throw new Error("No saved browser vault found. Create or import a wallet first.");
      const pass = $("unlock-pass").value;
      const derived = openBlobInWasm(blob, pass);
      $("unlock-pass").value = "";
      openDashboard(derived, blob);
      showBanner("Vault unlocked locally.");
    } catch (err) {
      showBanner(`Unlock failed: ${err.message}`, true);
    }
  });

  $("form-import").addEventListener("submit", async (ev) => {
    ev.preventDefault();
    try {
      const file = $("import-file").files[0];
      const seedHex = $("import-seed").value.trim();
      const pass = $("import-pass").value;
      let blob;
      let derived;
      if (file) {
        blob = new Uint8Array(await file.arrayBuffer());
        derived = openBlobInWasm(blob, pass);
      } else if (seedHex.length === 64) {
        const seedBytes = hexToBytes(seedHex);
        derived = withWasmBuf(seedBytes, (ptr) => {
          wasm.xcr_wallet_from_seed(ptr, NETWORK_MAINNET);
          return readWasmJson();
        });
        blob = sealSeedToXcrEnc06(seedBytes, pass);
        seedBytes.fill(0);
      } else {
        throw new Error("Choose a .xcrwallet file or enter a 64-hex master seed.");
      }
      await saveVaultBlob(blob);
      $("import-seed").value = "";
      $("import-pass").value = "";
      openDashboard(derived, blob);
      showBanner("Wallet imported and sealed in browser IndexedDB.");
    } catch (err) {
      showBanner(`Import failed: ${err.message}`, true);
    }
  });

  $("btn-lock").addEventListener("click", lockWallet);
  $("btn-refresh").addEventListener("click", refreshBalance);

  $("btn-export").addEventListener("click", () => {
    if (!activeBlobBytes) return;
    const blob = new Blob([activeBlobBytes], { type: "application/octet-stream" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "credits-mainnet.xcrwallet";
    a.click();
    URL.revokeObjectURL(url);
  });

  $("btn-copy-addr").addEventListener("click", async () => {
    if (!activeWallet) return;
    await navigator.clipboard.writeText(activeWallet.payable_address);
    showBanner("Copied payable address to clipboard.");
  });

  $("btn-copy-stealth").addEventListener("click", async () => {
    if (!activeWallet) return;
    await navigator.clipboard.writeText(activeWallet.stealth_uri);
    showBanner("Copied Stealth V3 URI to clipboard.");
  });

  $("form-send").addEventListener("submit", async (ev) => {
    ev.preventDefault();
    if (!activeWallet) return;
    try {
      $("send-result").textContent = "Proving Bulletproof & signing ML-DSA-65 locally…";
      const recipient = await resolveRecipient($("send-to").value);
      const amtBits = parseXcrToBits($("send-amount").value);
      const feeBits = parseXcrToBits($("send-fee").value);
      const toBytes = new TextEncoder().encode(recipient);
      const ent = crypto.getRandomValues(new Uint8Array(32));
      const signed = withWasmBuf(activeWallet.masterSeedBytes, (sPtr) =>
        withWasmBuf(toBytes, (toPtr, toLen) =>
          withWasmBuf(ent, (ePtr) => {
            wasm.xcr_wallet_sign_fast_transfer(
              sPtr,
              NETWORK_MAINNET,
              toPtr,
              toLen,
              amtBits & 0xffff_ffff_ffff_ffffn,
              amtBits >> 64n,
              feeBits & 0xffff_ffff_ffff_ffffn,
              feeBits >> 64n,
              BigInt(activeWallet.nonce),
              ePtr
            );
            return readWasmJson();
          })
        )
      );
      ent.fill(0);

      const resp = await fetch(`${GATEWAY_BASE}/api/wallet/submit`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ rpc_request_hex: signed.rpc_request_hex }),
      });
      const receipt = await resp.json();
      if (!receipt.accepted) {
        throw new Error(receipt.message || receipt.error || "Rejected by network");
      }
      $("send-result").textContent = `Confirmed! tx ${receipt.tx_id || signed.tx_id_hex} (${receipt.latency_ms ?? 0} ms)`;
      $("send-amount").value = "";
      await refreshBalance();
    } catch (err) {
      $("send-result").textContent = `Send failed: ${err.message}`;
      showBanner(`Send failed: ${err.message}`, true);
    }
  });
}

main();
