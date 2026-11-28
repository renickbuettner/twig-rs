/** A provider of TZif data by zone name (case-insensitive), `null` for unknown zones. */
export type TzProvider = (zoneName: string) => Uint8Array | null;
/** Builds a provider from the bytes of a `tzdata.bin` pack. */
export function tzdataProvider(pack: BufferSource): TzProvider;
/** Fetches (or reads, in Node and Bun) the pack shipped with this package. */
export function loadTzdata(url?: URL | string): Promise<TzProvider>;
