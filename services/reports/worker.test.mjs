import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import test from "node:test";
import worker from "./worker.mjs";

const sample = () => ({ schema: 1, app: "Kiri Files", version: "1.3.5+abcdef0", platform: "linux", arch: "x86_64", created_at: new Date().toISOString(), crash_id: null, logs: "ERROR decoder failed" });

function fixture() {
  const database = new DatabaseSync(":memory:");
  database.exec(readFileSync(new URL("schema.sql", import.meta.url), "utf8"));
  const calls = [];
  const prepare = (sql) => ({
    bind(...args) { return { run: async () => ({ meta: { changes: Number(database.prepare(sql).run(...args).changes) } }) }; },
  });
  const env = {
    REPORTS: {
      prepare,
      async batch(statements) {
        database.exec("BEGIN");
        try {
          const results = [];
          for (const statement of statements) results.push(await statement.run());
          database.exec("COMMIT");
          return results;
        } catch (error) {
          database.exec("ROLLBACK");
          throw error;
        }
      },
    },
    PER_IP: { async limit(value) { calls.push(value); return { success: true }; } },
    GLOBAL: { async limit() { return { success: true }; } },
  };
  const pending = [];
  const context = { waitUntil(value) { pending.push(value); } };
  const request = (body = JSON.stringify(sample()), headers = {}) => new Request("https://kirifiles-reports.owner.workers.dev/reports", {
    method: "POST", headers: { "Content-Type": "application/json", "CF-Connecting-IP": "192.0.2.10", ...headers }, body,
  });
  return { env, context, database, calls, pending, request };
}

test("a valid report is private, stored once and returns a receipt", async () => {
  const f = fixture();
  try {
    const response = await worker.fetch(f.request(), f.env, f.context);
    assert.equal(response.status, 202);
    const { id } = await response.json();
    assert.match(id, /^[0-9a-f-]{36}$/);
    const row = f.database.prepare("SELECT * FROM reports").get();
    assert.equal(row.id, id);
    assert.equal(JSON.parse(row.payload).version, "1.3.5+abcdef0");
    assert.equal(JSON.parse(row.payload).logs, "ERROR decoder failed");
    assert.equal(row.telegram_status, "disabled");
    assert.equal(row.payload.includes("192.0.2.10"), false);
    assert.equal(response.headers.get("Access-Control-Allow-Origin"), null);
    assert.equal(response.headers.get("Cache-Control"), "no-store");
    const listing = await worker.fetch(new Request("https://receiver/reports"), f.env, f.context);
    assert.equal(listing.status, 405);
  } finally { f.database.close(); }
});

test("invalid JSON, fields, encodings and oversized bodies are rejected without storage", async () => {
  const f = fixture();
  try {
    const bad = [
      ["{", {}, 400],
      [JSON.stringify({ ...sample(), schema: 2 }), {}, 400],
      [JSON.stringify({ ...sample(), extra: "data" }), {}, 400],
      [JSON.stringify({ ...sample(), platform: "other" }), {}, 400],
      [JSON.stringify({ ...sample(), created_at: "invalid" }), {}, 400],
      [JSON.stringify({ ...sample(), crash_id: "bad" }), {}, 400],
      [JSON.stringify(sample()), { "Content-Type": "text/plain" }, 415],
      [JSON.stringify(sample()), { "Content-Encoding": "gzip" }, 415],
      [JSON.stringify(sample()), { "Content-Length": "196609" }, 413],
      ["x".repeat(196609), {}, 413],
      [new Uint8Array([0xff, 0xfe]), {}, 400],
    ];
    for (const [body, headers, status] of bad) assert.equal((await worker.fetch(f.request(body, headers), f.env, f.context)).status, status);
    assert.equal(f.database.prepare("SELECT COUNT(*) AS n FROM reports").get().n, 0);
  } finally { f.database.close(); }
});

test("rate limits and unavailable storage fail closed", async () => {
  const f = fixture();
  try {
    f.env.PER_IP.limit = async () => ({ success: false });
    assert.equal((await worker.fetch(f.request(), f.env, f.context)).status, 429);
    f.env.PER_IP.limit = async () => ({ success: true });
    f.env.GLOBAL.limit = async () => ({ success: false });
    assert.equal((await worker.fetch(f.request(), f.env, f.context)).status, 429);
    f.env.GLOBAL.limit = async () => ({ success: true });
    f.env.REPORTS.batch = async () => { throw new Error("private database details"); };
    const response = await worker.fetch(f.request(), f.env, f.context);
    assert.equal(response.status, 503);
    assert.equal((await response.text()).includes("private database details"), false);
  } finally { f.database.close(); }
});

test("the database capacity is enforced and old reports are reclaimed on the next upload", async () => {
  const f = fixture();
  try {
    const insert = f.database.prepare("INSERT INTO reports VALUES (?, ?, ?, 'disabled')");
    const now = Math.floor(Date.now() / 1000);
    for (let i = 0; i < 1000; i++) insert.run(String(i), now, "{}");
    assert.equal((await worker.fetch(f.request(), f.env, f.context)).status, 503);
    f.database.prepare("UPDATE reports SET received_at = 0 WHERE id = '0'").run();
    assert.equal((await worker.fetch(f.request(), f.env, f.context)).status, 202);
    assert.equal(f.database.prepare("SELECT COUNT(*) AS n FROM reports").get().n, 1000);
    assert.equal(f.database.prepare("SELECT id FROM reports WHERE id = '0'").get(), undefined);
  } finally { f.database.close(); }
});

test("Telegram delivery is server-side and a failed delivery keeps the private report", async () => {
  const f = fixture();
  const originalFetch = globalThis.fetch;
  try {
    f.env.TELEGRAM_BOT_TOKEN = "123456:TEST_ONLY_FAKE_TOKEN";
    f.env.TELEGRAM_CHAT_ID = "12345";
    globalThis.fetch = async (url, options) => {
      assert.equal(url, "https://api.telegram.org/bot123456:TEST_ONLY_FAKE_TOKEN/sendDocument");
      assert.equal(options.body.get("chat_id"), "12345");
      assert.equal(JSON.parse(await options.body.get("document").text()).app, "Kiri Files");
      return Response.json({ ok: true });
    };
    assert.equal((await worker.fetch(f.request(), f.env, f.context)).status, 202);
    await Promise.all(f.pending);
    assert.equal(f.database.prepare("SELECT telegram_status FROM reports").get().telegram_status, "sent");
    globalThis.fetch = async () => { throw new Error("offline"); };
    assert.equal((await worker.fetch(f.request(), f.env, f.context)).status, 202);
    await Promise.all(f.pending);
    assert.equal(f.database.prepare("SELECT COUNT(*) AS n FROM reports WHERE telegram_status = 'failed'").get().n, 1);
    assert.equal(f.database.prepare("SELECT COUNT(*) AS n FROM reports").get().n, 2);
  } finally { globalThis.fetch = originalFetch; f.database.close(); }
});
