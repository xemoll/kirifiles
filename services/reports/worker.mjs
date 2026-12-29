const MAX_BYTES = 192 * 1024;
const RETENTION_SECONDS = 30 * 24 * 60 * 60;

function reply(status, body) {
  return Response.json(body, {
    status,
    headers: {
      "Cache-Control": "no-store",
      "X-Content-Type-Options": "nosniff",
      "Referrer-Policy": "no-referrer",
    },
  });
}

async function readReport(request) {
  const reader = request.body?.getReader();
  if (!reader) throw new Error("empty");
  const parts = [];
  let length = 0;
  try {
    for (;;) {
      const { done, value } = await reader.read();
      if (done) break;
      length += value.byteLength;
      if (length > MAX_BYTES) {
        await reader.cancel();
        throw new RangeError("size");
      }
      parts.push(value);
    }
  } finally {
    reader.releaseLock();
  }
  const bytes = new Uint8Array(length);
  let offset = 0;
  for (const part of parts) {
    bytes.set(part, offset);
    offset += part.byteLength;
  }
  return JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
}

function validReport(report) {
  if (!report || Array.isArray(report) || typeof report !== "object") return false;
  const keys = ["schema", "app", "version", "platform", "arch", "created_at", "crash_id", "logs"];
  if (Object.keys(report).length !== keys.length || !keys.every((key) => Object.hasOwn(report, key))) return false;
  return report.schema === 1 && report.app === "Kiri Files"
    && typeof report.version === "string" && /^[0-9]+\.[0-9]+\.[0-9]+(?:[-+][A-Za-z0-9.+-]+)?$/.test(report.version) && report.version.length <= 64
    && ["linux", "windows"].includes(report.platform)
    && typeof report.arch === "string" && /^[a-zA-Z0-9_]{1,32}$/.test(report.arch)
    && typeof report.created_at === "string" && report.created_at.length <= 64 && Number.isFinite(Date.parse(report.created_at))
    && (report.crash_id === null || (typeof report.crash_id === "string" && /^[0-9]{1,64}$/.test(report.crash_id)))
    && typeof report.logs === "string";
}

async function notifyTelegram(env, id, payload, report) {
  let sent = false;
  try {
    if (/^[0-9]+:[A-Za-z0-9_-]+$/.test(env.TELEGRAM_BOT_TOKEN) && /^-?[0-9]{1,20}$/.test(env.TELEGRAM_CHAT_ID)) {
      const form = new FormData();
      form.set("chat_id", env.TELEGRAM_CHAT_ID);
      form.set("caption", `Kiri Files ${report.version} · ${report.platform} ${report.arch}\n${id}`);
      form.set("document", new Blob([payload], { type: "application/json" }), `KiriFiles-${id}.json`);
      const response = await fetch(`https://api.telegram.org/bot${env.TELEGRAM_BOT_TOKEN}/sendDocument`, {
        method: "POST",
        body: form,
        redirect: "error",
        signal: AbortSignal.timeout(10000),
      });
      const body = await response.text();
      sent = response.ok && body.length <= 65536 && JSON.parse(body).ok === true;
    }
  } catch {}
  try {
    await env.REPORTS.prepare("UPDATE reports SET telegram_status = ? WHERE id = ?").bind(sent ? "sent" : "failed", id).run();
  } catch {}
}

export default {
  async fetch(request, env, context) {
    const url = new URL(request.url);
    if (url.pathname === "/health" && request.method === "GET") return reply(200, { status: "ok" });
    if (url.pathname !== "/reports") return reply(404, { error: "not_found" });
    if (request.method !== "POST") return reply(405, { error: "method_not_allowed" });
    if (request.headers.get("Content-Type")?.split(";", 1)[0].trim().toLowerCase() !== "application/json") return reply(415, { error: "json_required" });
    if (request.headers.has("Content-Encoding") && request.headers.get("Content-Encoding") !== "identity") return reply(415, { error: "encoding_not_supported" });
    const declared = request.headers.get("Content-Length");
    if (declared !== null && (!/^[0-9]+$/.test(declared) || Number(declared) > MAX_BYTES)) return reply(413, { error: "too_large" });
    try {
      const ip = request.headers.get("CF-Connecting-IP") || "unknown";
      if (!(await env.PER_IP.limit({ key: ip })).success || !(await env.GLOBAL.limit({ key: "all" })).success) return reply(429, { error: "rate_limited" });
      let report;
      try {
        report = await readReport(request);
      } catch (error) {
        return reply(error instanceof RangeError ? 413 : 400, { error: error instanceof RangeError ? "too_large" : "invalid_json" });
      }
      if (!validReport(report)) return reply(400, { error: "invalid_report" });
      const payload = JSON.stringify(report);
      if (new TextEncoder().encode(payload).byteLength > MAX_BYTES) return reply(413, { error: "too_large" });
      const id = crypto.randomUUID();
      const now = Math.floor(Date.now() / 1000);
      const telegram = Boolean(env.TELEGRAM_BOT_TOKEN && env.TELEGRAM_CHAT_ID);
      const results = await env.REPORTS.batch([
        env.REPORTS.prepare("DELETE FROM reports WHERE received_at < ?").bind(now - RETENTION_SECONDS),
        env.REPORTS.prepare("INSERT INTO reports (id, received_at, payload, telegram_status) SELECT ?, ?, ?, ? WHERE (SELECT COUNT(*) FROM reports) < 1000")
          .bind(id, now, payload, telegram ? "pending" : "disabled"),
      ]);
      if (results[1]?.meta?.changes !== 1) return reply(503, { error: "capacity_reached" });
      if (telegram) context.waitUntil(notifyTelegram(env, id, payload, report));
      return reply(202, { id });
    } catch {
      return reply(503, { error: "temporarily_unavailable" });
    }
  },
};
