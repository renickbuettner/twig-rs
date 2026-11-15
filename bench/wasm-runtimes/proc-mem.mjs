// Sums RSS and PSS (MB) over all processes visible in this PID namespace except `selfPid` (Linux).
import { readdirSync, readFileSync } from "node:fs";
export function procMem(selfPid) {
  let rss = 0, pss = 0, n = 0;
  for (const d of readdirSync("/proc")) {
    if (!/^\d+$/.test(d) || Number(d) === selfPid || Number(d) === 1) continue;
    try {
      const t = readFileSync(`/proc/${d}/smaps_rollup`, "utf8");
      const r = /^Rss:\s+(\d+)/m.exec(t), p = /^Pss:\s+(\d+)/m.exec(t);
      if (r) { rss += Number(r[1]); pss += p ? Number(p[1]) : 0; n++; }
    } catch { /* process exited or not readable */ }
  }
  return { rss_mb: rss / 1024, pss_mb: pss / 1024, processes: n };
}
