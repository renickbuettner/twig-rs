// Timezone data for the default and minimal-date builds (no bundled IANA database).
// Pack `dist/tzdata.bin` (from `tools/wasm-build.sh tzdata`): "TZP1" | u32 count | count x { u8 nameLen, name, u32 offset, u32 len } | data (LE).
// Only the index is parsed up front; each zone's TZif bytes are sliced out on first use.
import { readFileUrl, isNode } from "./load.js";

const decoder = new TextDecoder();

/** A provider `(name) => Uint8Array | null` over a pack. Names match case-insensitively. */
export function tzdataProvider(pack) {
  const bytes = pack instanceof Uint8Array
    ? pack
    : ArrayBuffer.isView(pack)
      ? new Uint8Array(pack.buffer, pack.byteOffset, pack.byteLength)
      : new Uint8Array(pack);
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  if (bytes.byteLength < 8 || decoder.decode(bytes.subarray(0, 4)) !== "TZP1") {
    throw new TypeError("twig-wasm: `tzdata` is not a TZP1 timezone pack");
  }
  const count = view.getUint32(4, true);
  const index = new Map();
  let at = 8;
  for (let i = 0; i < count; i++) {
    const nameLen = bytes[at++];
    const name = decoder.decode(bytes.subarray(at, at + nameLen));
    at += nameLen;
    index.set(name.toLowerCase(), [view.getUint32(at, true), view.getUint32(at + 4, true)]);
    at += 8;
  }
  const data = at;
  return (name) => {
    const hit = index.get(String(name).toLowerCase());
    return hit ? bytes.subarray(data + hit[0], data + hit[0] + hit[1]) : null;
  };
}

/** Fetches (or reads, in Node/Bun) the pack that ships with this package and returns its provider. */
export async function loadTzdata(url = new URL("../dist/tzdata.bin", import.meta.url)) {
  if (isNode() && url.protocol === "file:") return tzdataProvider(await readFileUrl(url));
  const response = await fetch(url);
  if (!response.ok) throw new Error(`twig-wasm: cannot load timezone data from ${url} (${response.status})`);
  return tzdataProvider(new Uint8Array(await response.arrayBuffer()));
}

/** Turns the `tzdata` option into a provider function (or `undefined`). `true` loads the shipped pack. */
export async function resolveTzdata(option) {
  if (option === undefined || option === false || option === null) return undefined;
  if (option === true) return loadTzdata();
  if (typeof option === "function") return option;
  return tzdataProvider(option);
}

/** Synchronous variant of [`resolveTzdata`]: `true` is not possible without I/O. */
export function resolveTzdataSync(option) {
  if (option === undefined || option === false || option === null) return undefined;
  if (option === true) throw new TypeError("createTwigSync: `tzdata: true` needs I/O; pass the pack bytes or a provider function");
  if (typeof option === "function") return option;
  return tzdataProvider(option);
}
