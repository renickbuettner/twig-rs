// Generates crates/twig/src/ext/string/translit/data.bin, the tables behind the built-in
// slugger: ICU's transliteration rules for Cyrillic and Greek, Unicode normalization data,
// Symfony's Latin table and the answers of glibc's iconv for what is left over.
//
//   node crates/twig/gen/slug/translit.mjs
//
// Inputs:
//   icu/*.txt       rule files from ICU 78.1 (icu4c/source/data/translit), checked in
//   symfony.json    AbstractUnicodeString::TRANSLIT of symfony/string 8.2.1, checked in
//   iconv.tsv       code point and iconv //TRANSLIT answer, from oracle.sh, checked in
//   cache/*.txt     Unicode Character Database 16.0.0, downloaded on first run
//
// A rule or a set this script does not understand stops it; nothing is skipped silently.

import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const UCD = "16.0.0";
const MAX = 0x10ffff;
const OUT = join(here, "../../src/ext/string/translit/data.bin");

// Transliterators by the name the Rust side asks for.
const TRANSFORMS = [
  ["Cyrillic-Latin", "Cyrl_Latn"],
  ["Greek-Latin", "Grek_Latn"],
  ["Greek-Latin/BGN", "el_el_Latn_BGN"],
  ["Russian-Latin/BGN", "ru_ru_Latn_BGN"],
  ["Ukrainian-Latin/BGN", "uk_uk_Latn_BGN"],
  ["Belarusian-Latin/BGN", "be_be_Latn_BGN"],
  ["Bulgarian-Latin/BGN", "bg_bg_Latn_BGN"],
  ["Serbian-Latin/BGN", "sr_sr_Latn_BGN"],
  ["Macedonian-Latin/BGN", "mk_mk_Latn_BGN"],
  ["Kazakh-Latin/BGN", "kk_kk_Latn_BGN"],
  ["Kirghiz-Latin/BGN", "ky_ky_Latn_BGN"],
  ["Mongolian-Latin/BGN", "mn_mn_Latn_BGN"],
  ["Azerbaijani-Latin/BGN", "az_Cyrl_az_BGN"],
  ["Turkmen-Latin/BGN", "tk_Cyrl_tk_BGN"],
  ["Uzbek-Latin/BGN", "uz_Cyrl_uz_BGN"],
];

// ---------------------------------------------------------------- Unicode data

async function ucd(name) {
  const dir = join(here, "cache");
  const file = join(dir, name);
  if (!existsSync(file)) {
    mkdirSync(dir, { recursive: true });
    const url = `https://www.unicode.org/Public/${UCD}/ucd/${name}`;
    const response = await fetch(url);
    if (!response.ok) throw new Error(`${url}: ${response.status}`);
    writeFileSync(file, await response.text());
  }
  return readFileSync(file, "utf8").split("\n");
}

// Inversion-free sets: sorted, disjoint, non-adjacent [lo, hi] pairs.
function normalizeRanges(ranges) {
  const sorted = ranges.filter(([lo, hi]) => lo <= hi).sort((a, b) => a[0] - b[0]);
  const out = [];
  for (const [lo, hi] of sorted) {
    const last = out[out.length - 1];
    if (last && lo <= last[1] + 1) last[1] = Math.max(last[1], hi);
    else out.push([lo, hi]);
  }
  return out;
}
const union = (a, b) => normalizeRanges([...a, ...b].map(([lo, hi]) => [lo, hi]));
function complement(a) {
  const out = [];
  let next = 0;
  for (const [lo, hi] of a) {
    if (lo > next) out.push([next, lo - 1]);
    next = hi + 1;
  }
  if (next <= MAX) out.push([next, MAX]);
  return out;
}
function intersect(a, b) {
  const out = [];
  let i = 0;
  let j = 0;
  while (i < a.length && j < b.length) {
    const lo = Math.max(a[i][0], b[j][0]);
    const hi = Math.min(a[i][1], b[j][1]);
    if (lo <= hi) out.push([lo, hi]);
    if (a[i][1] < b[j][1]) i++;
    else j++;
  }
  return out;
}
const difference = (a, b) => intersect(a, complement(b));

const gc = new Map(); // "Lu" -> ranges
const scripts = new Map(); // "latin" -> ranges
const binary = new Map(); // "uppercase" -> ranges
const ccc = []; // [cp, class]
const canonical = new Map(); // cp -> [cps], one level
const compat = new Map(); // cp -> [cps], one level, compatibility only
const excluded = new Set();

async function loadUnicode() {
  const push = (map, key, lo, hi) => {
    if (!map.has(key)) map.set(key, []);
    map.get(key).push([lo, hi]);
  };
  let first = null;
  const assigned = [];
  for (const line of await ucd("UnicodeData.txt")) {
    if (!line) continue;
    const f = line.split(";");
    const cp = parseInt(f[0], 16);
    if (f[1].endsWith(", First>")) {
      first = cp;
      continue;
    }
    const lo = f[1].endsWith(", Last>") ? first : cp;
    push(gc, f[2], lo, cp);
    assigned.push([lo, cp]);
    if (f[3] !== "0") ccc.push([cp, Number(f[3])]);
    if (f[5]) {
      const parts = f[5].split(" ");
      if (parts[0].startsWith("<")) compat.set(cp, parts.slice(1).map((p) => parseInt(p, 16)));
      else canonical.set(cp, parts.map((p) => parseInt(p, 16)));
    }
  }
  gc.set("Cn", complement(normalizeRanges(assigned)));
  for (const [key, ranges] of gc) gc.set(key, normalizeRanges(ranges));
  for (const major of "LMNPSZC") {
    const parts = [...gc].filter(([key]) => key.length === 2 && key[0] === major).flatMap(([, r]) => r);
    gc.set(major, normalizeRanges(parts));
  }
  const table = async (file, map, lower) => {
    for (const raw of await ucd(file)) {
      const line = raw.split("#")[0].trim();
      if (!line) continue;
      const f = line.split(";").map((s) => s.trim());
      const [lo, hi = lo] = f[0].split("..").map((s) => parseInt(s, 16));
      push(map, lower ? loose(f[1]) : f[1], lo, hi);
    }
    for (const [key, ranges] of map) map.set(key, normalizeRanges(ranges));
  };
  await table("Scripts.txt", scripts, true);
  await table("DerivedCoreProperties.txt", binary, true);
  const normalization = new Map();
  await table("DerivedNormalizationProps.txt", normalization, false);
  for (const [lo, hi] of normalization.get("Full_Composition_Exclusion")) {
    for (let cp = lo; cp <= hi; cp++) excluded.add(cp);
  }
}

const loose = (name) => name.toLowerCase().replace(/[\s_-]/g, "");
const GC_LONG = {
  letter: "L", mark: "M", number: "N", uppercaseletter: "Lu", lowercaseletter: "Ll",
  nonspacingmark: "Mn", enclosingmark: "Me", spacingmark: "Mc", titlecaseletter: "Lt",
  modifierletter: "Lm", otherletter: "Lo",
};

function property(name) {
  let negated = false;
  if (name.startsWith("^")) {
    negated = true;
    name = name.slice(1);
  }
  let [key, value] = name.split("=").map(loose);
  if (value !== undefined) {
    if (key !== "script" && key !== "sc" && key !== "gc" && key !== "generalcategory") {
      throw new Error(`property ${name}`);
    }
    key = value;
  }
  let ranges;
  const short = [...gc.keys()].find((k) => k.toLowerCase() === key);
  if (short) ranges = gc.get(short);
  else if (GC_LONG[key]) ranges = gc.get(GC_LONG[key]);
  else if (scripts.has(key)) ranges = scripts.get(key);
  else if (binary.has(key)) ranges = binary.get(key);
  else throw new Error(`unknown property [:${name}:]`);
  return negated ? complement(ranges) : ranges;
}

// ---------------------------------------------------------------- rule parser

const sets = []; // range lists, shared by every transform
const setIndex = new Map();
function internSet(ranges) {
  const key = ranges.map(([lo, hi]) => `${lo.toString(36)}-${hi.toString(36)}`).join(",");
  if (!setIndex.has(key)) {
    setIndex.set(key, sets.length);
    sets.push(ranges);
  }
  return setIndex.get(key);
}

const lit = (c) => ({ t: "lit", c });
const isSpace = (c) => /\s/u.test(c) || c === "‎" || c === "‏";
const isIdStart = (c) => /[\p{ID_Start}_]/u.test(c);
const isIdPart = (c) => /[\p{ID_Continue}]/u.test(c);

class Parser {
  constructor(text, file) {
    this.s = Array.from(text.replace(/^﻿/, ""));
    this.i = 0;
    this.file = file;
    this.vars = new Map();
  }
  fail(message) {
    const line = this.s.slice(0, this.i).filter((c) => c === "\n").length + 1;
    const near = this.s.slice(Math.max(0, this.i - 40), this.i + 20).join("");
    throw new Error(`${this.file}:${line}: ${message} near «${near}»`);
  }
  peek(offset = 0) {
    return this.s[this.i + offset];
  }
  skipSpace() {
    for (;;) {
      const c = this.peek();
      if (c === "#") while (this.i < this.s.length && this.peek() !== "\n") this.i++;
      else if (c !== undefined && isSpace(c)) this.i++;
      else return;
    }
  }
  escape() {
    // after the backslash
    const c = this.s[this.i++];
    const hex = (n) => {
      const digits = this.s.slice(this.i, this.i + n).join("");
      if (!/^[0-9A-Fa-f]+$/.test(digits) || digits.length !== n) this.fail("bad escape");
      this.i += n;
      return String.fromCodePoint(parseInt(digits, 16));
    };
    if (c === "u") return hex(4);
    if (c === "U") return hex(8);
    if (c === "x") {
      if (this.peek() === "{") {
        const end = this.s.indexOf("}", this.i);
        const cp = parseInt(this.s.slice(this.i + 1, end).join(""), 16);
        this.i = end + 1;
        return String.fromCodePoint(cp);
      }
      return hex(2);
    }
    if (/[A-Za-z0-9]/.test(c)) this.fail(`escape \\${c}`);
    return c;
  }
  identifier() {
    let name = "";
    if (this.peek() !== undefined && isIdStart(this.peek())) {
      while (this.peek() !== undefined && isIdPart(this.peek())) name += this.s[this.i++];
    }
    return name;
  }
  resemblesSet() {
    const c = this.peek();
    return c === "[" || (c === "\\" && /[pPN]/.test(this.peek(1) ?? ""));
  }

  // UnicodeSet::applyPattern: `-` and `&` act on everything collected so far.
  parseSet() {
    if (this.peek() === "\\") this.fail("\\p set");
    this.i++; // [
    if (this.peek() === ":") {
      const end = this.s.indexOf(":", this.i + 1);
      if (this.s[end + 1] !== "]") this.fail("property set");
      const name = this.s.slice(this.i + 1, end).join("");
      this.i = end + 2;
      return property(name);
    }
    let negated = false;
    if (this.peek() === "^") {
      negated = true;
      this.i++;
    }
    let acc = [];
    let last = 0; // 0 nothing, 1 a character, 2 a set
    let lastChar = 0;
    let op = "";
    const addChar = (cp) => {
      acc = union(acc, [[cp, cp]]);
    };
    const takeChar = (ch) => {
      const cp = ch.codePointAt(0);
      if (last === 1 && op === "-") {
        if (lastChar >= cp) this.fail("range");
        acc = union(acc, [[lastChar, cp]]);
        last = 0;
        op = "";
      } else {
        if (last === 1) addChar(lastChar);
        else if (last === 2 && op) this.fail("operator before a character");
        lastChar = cp;
        last = 1;
      }
    };
    const takeSet = (ranges) => {
      if (last === 1) {
        if (op) this.fail("operator between a character and a set");
        addChar(lastChar);
      }
      if (op === "-") acc = difference(acc, ranges);
      else if (op === "&") acc = intersect(acc, ranges);
      else acc = union(acc, ranges);
      op = "";
      last = 2;
    };
    for (;;) {
      const c = this.peek();
      if (c === undefined) this.fail("unterminated set");
      if (isSpace(c)) {
        this.i++;
        continue;
      }
      if (c === "]") {
        this.i++;
        break;
      }
      if (c === "[") {
        takeSet(this.parseSet());
      } else if (c === "\\") {
        this.i++;
        takeChar(this.escape());
      } else if (c === "$") {
        this.i++;
        const name = this.identifier();
        if (!name) this.fail("anchor inside a set");
        const value = this.vars.get(name);
        if (!value) this.fail(`undefined variable $${name}`);
        if (value.length === 1 && value[0].t === "set") takeSet(sets[value[0].id]);
        else if (value.every((e) => e.t === "lit")) for (const e of value) takeChar(e.c);
        else this.fail(`variable $${name} inside a set`);
      } else if (c === "-") {
        this.i++;
        if (op || last === 0) this.fail("misplaced -");
        op = "-";
      } else if (c === "&") {
        this.i++;
        if (op || last !== 2) this.fail("misplaced &");
        op = "&";
      } else if (c === "{" || c === "^") {
        this.fail(`set syntax ${c}`);
      } else {
        this.i++;
        takeChar(c);
      }
    }
    if (op) this.fail("dangling operator");
    if (last === 1) addChar(lastChar);
    return negated ? complement(acc) : acc;
  }

  // RuleHalf::parseSection. Returns the elements and where contexts and the cursor sit.
  parseHalf(state, isSegment = false) {
    const buf = [];
    const half = { buf, ante: -1, post: -1, cursor: -1, anchorStart: false, anchorEnd: false };
    let quote = [-1, -1];
    let variable = [-1, -1];
    for (;;) {
      this.skipSpace();
      const c = this.peek();
      if (c === undefined) this.fail("unterminated rule");
      if ("=><←→↔;".includes(c)) {
        if (isSegment) this.fail("unclosed segment");
        break;
      }
      if (half.anchorEnd) this.fail("text after the end anchor");
      if (this.resemblesSet()) {
        buf.push({ t: "set", id: internSet(this.parseSet()) });
        continue;
      }
      this.i++;
      if (c === "\\") {
        buf.push(lit(this.escape()));
        continue;
      }
      if (c === "'") {
        if (this.peek() === "'") {
          this.i++;
          buf.push(lit("'"));
          continue;
        }
        quote = [buf.length, 0];
        for (;;) {
          const end = this.s.indexOf("'", this.i);
          if (end < 0) this.fail("unterminated quote");
          for (const q of this.s.slice(this.i, end)) buf.push(lit(q));
          this.i = end + 1;
          if (this.peek() === "'") {
            buf.push(lit("'"));
            this.i++;
          } else break;
        }
        quote[1] = buf.length;
        continue;
      }
      switch (c) {
        case "^":
          if (buf.length === 0 && !half.anchorStart) half.anchorStart = true;
          else this.fail("misplaced ^");
          break;
        case "(": {
          const number = ++state.segments;
          const inner = this.parseHalf(state, true);
          if (inner.ante >= 0 || inner.post >= 0 || inner.cursor >= 0) this.fail("context inside a segment");
          buf.push({ t: "grp", items: inner.buf, min: 1, max: 1, seg: number });
          break;
        }
        case ")":
          if (!isSegment) this.fail("unbalanced )");
          return half;
        case "&":
        case "∆":
        case "@":
        case ".":
          this.fail(`unsupported ${c}`);
          break;
        case "$": {
          const digit = this.peek();
          if (digit !== undefined && /[1-9]/.test(digit)) {
            let number = "";
            while (/[0-9]/.test(this.peek() ?? "")) number += this.s[this.i++];
            buf.push({ t: "ref", n: Number(number) });
            break;
          }
          const name = this.identifier();
          if (!name) {
            half.anchorEnd = true;
            break;
          }
          if (!this.vars.has(name)) {
            state.undefined = name;
            break;
          }
          variable = [buf.length, 0];
          buf.push(...this.vars.get(name));
          variable[1] = buf.length;
          break;
        }
        case "*":
        case "+":
        case "?": {
          if (buf.length === 0) this.fail("misplaced quantifier");
          let from = buf.length - 1;
          if (buf.length === quote[1]) from = quote[0];
          else if (buf.length === variable[1]) from = variable[0];
          const items = buf.splice(from);
          buf.push({ t: "grp", items, min: c === "+" ? 1 : 0, max: c === "?" ? 1 : 0, seg: 0 });
          break;
        }
        case "{":
          if (half.ante >= 0) this.fail("two ante contexts");
          half.ante = buf.length;
          break;
        case "}":
          if (half.post >= 0) this.fail("two post contexts");
          half.post = buf.length;
          break;
        case "|":
          if (half.cursor >= 0) this.fail("two cursors");
          half.cursor = buf.length;
          break;
        default:
          if (c >= "!" && c <= "~" && !/[0-9A-Za-z]/.test(c)) this.fail(`unquoted ${c}`);
          buf.push(lit(c));
      }
    }
    return half;
  }

  // One transform: a filter and passes of rules or normalizations.
  parse() {
    const passes = [];
    let rules = [];
    let filter = null;
    const flush = () => {
      if (rules.length) passes.push({ kind: "rules", rules });
      rules = [];
    };
    for (;;) {
      this.skipSpace();
      if (this.i >= this.s.length) break;
      if (this.peek() === ":" && this.peek(1) === ":") {
        this.i += 2;
        this.skipSpace();
        if (this.peek() === "[") {
          if (filter !== null || passes.length || rules.length) this.fail("filter after rules");
          filter = internSet(this.parseSet());
          this.skipSpace();
        } else {
          let id = "";
          while (this.peek() !== ";" && this.peek() !== "(") id += this.s[this.i++];
          id = id.trim().toLowerCase();
          if (this.peek() === "(") {
            // The reverse form; it may hold a set with any character in it.
            this.i++;
            this.skipSpace();
            if (this.peek() === "[") this.parseSet();
            while (this.peek() !== ")") this.i++;
            this.i++;
            this.skipSpace();
          }
          if (id === "nfd" || id === "nfc") {
            flush();
            passes.push({ kind: id });
          } else if (id === "null") flush();
          else if (id !== "") this.fail(`unsupported ::${id}`);
        }
        if (this.peek() !== ";") this.fail("expected ; after ::");
        this.i++;
        continue;
      }
      const rule = this.parseRule();
      if (rule) rules.push(rule);
    }
    flush();
    return { filter, passes };
  }

  parseRule() {
    const state = { segments: 0, undefined: null };
    const left = this.parseHalf(state);
    let op = this.s[this.i++];
    if (op === "<" && this.peek() === ">") {
      this.i++;
      op = "↔";
    }
    op = { ">": "→", "<": "←" }[op] ?? op;
    const right = this.parseHalf(state);
    if (this.s[this.i++] !== ";") this.fail("expected ;");
    if (op === "=") {
      if (!state.undefined || left.buf.length) this.fail("bad variable definition");
      this.vars.set(state.undefined, right.buf);
      return null;
    }
    if (state.undefined) this.fail(`undefined variable $${state.undefined}`);
    if (op === "←") return null;
    if (op !== "→" && op !== "↔") this.fail(`operator ${op}`);
    let out = right.buf;
    let cursor = right.cursor;
    if (op === "↔") {
      const from = right.ante >= 0 ? right.ante : 0;
      const to = right.post >= 0 ? right.post : out.length;
      out = out.slice(from, to);
      if (cursor >= 0) cursor = Math.min(Math.max(cursor - from, 0), out.length);
      left.cursor = -1;
    } else if (right.ante >= 0 || right.post >= 0 || right.anchorStart || right.anchorEnd) {
      this.fail("context on the output side");
    }
    if (left.cursor >= 0) this.fail("cursor on the input side");
    const ante = left.ante < 0 ? 0 : left.ante;
    const post = left.post < 0 ? left.buf.length : left.post;
    if (ante > post) this.fail("ante after post");
    for (const e of out) if (e.t !== "lit" && e.t !== "ref") this.fail(`output element ${e.t}`);
    const refs = (items) => items.some((e) => e.t === "ref" || (e.t === "grp" && refs(e.items)));
    if (refs(left.buf)) this.fail("segment reference on the input side");
    return {
      ante: left.buf.slice(0, ante),
      key: left.buf.slice(ante, post),
      post: left.buf.slice(post),
      out,
      cursor: cursor < 0 ? out.length : cursor,
      anchorStart: left.anchorStart,
      anchorEnd: left.anchorEnd,
    };
  }
}

// ---------------------------------------------------------------- output

class Writer {
  constructor() {
    this.bytes = [];
  }
  v(n) {
    if (!Number.isInteger(n) || n < 0) throw new Error(`varint ${n}`);
    while (n >= 0x80) {
      this.bytes.push((n & 0x7f) | 0x80);
      n = Math.floor(n / 128);
    }
    this.bytes.push(n);
  }
  str(s) {
    const cps = Array.from(s, (c) => c.codePointAt(0));
    this.v(cps.length);
    for (const cp of cps) this.v(cp);
  }
  ranges(ranges) {
    this.v(ranges.length);
    let previous = 0;
    for (const [lo, hi] of ranges) {
      this.v(lo - previous);
      this.v(hi - lo);
      previous = hi;
    }
  }
  pattern(items) {
    this.v(items.length);
    for (const e of items) {
      if (e.t === "lit") {
        this.v(0);
        this.v(e.c.codePointAt(0));
      } else if (e.t === "set") {
        this.v(1);
        this.v(e.id);
      } else if (e.t === "grp") {
        this.v(2);
        this.v(e.min);
        this.v(e.max); // 0: no upper bound
        this.v(e.seg);
        this.pattern(e.items);
      } else throw new Error(`pattern element ${e.t}`);
    }
  }
  // (code point, replacement) pairs sorted by code point
  map(entries) {
    entries.sort((a, b) => a[0] - b[0]);
    this.v(entries.length);
    let previous = 0;
    for (const [cp, value] of entries) {
      this.v(cp - previous);
      previous = cp;
      this.str(value);
    }
  }
}

function fullDecomposition(cp, withCompat) {
  const parts = canonical.get(cp) ?? (withCompat ? compat.get(cp) : undefined);
  if (!parts) return [cp];
  return parts.flatMap((p) => fullDecomposition(p, withCompat));
}

await loadUnicode();

const transforms = TRANSFORMS.map(([name, file]) => {
  const parser = new Parser(readFileSync(join(here, "icu", `${file}.txt`), "utf8"), file);
  return { name, ...parser.parse() };
});

const named = {
  mn: internSet(gc.get("Mn")),
  ll: internSet(gc.get("Ll")),
  latin: internSet(scripts.get("latin")),
  cyrillic: internSet(scripts.get("cyrillic")),
  greek: internSet(scripts.get("greek")),
  shared: internSet(union(scripts.get("common"), scripts.get("inherited"))),
};

const w = new Writer();
for (const byte of Buffer.from("TWSL1")) w.bytes.push(byte);
w.v(sets.length);
for (const ranges of sets) w.ranges(ranges);
for (const key of ["mn", "ll", "latin", "cyrillic", "greek", "shared"]) w.v(named[key]);

w.v(transforms.length);
let ruleCount = 0;
for (const t of transforms) {
  w.str(t.name);
  w.v(t.filter === null ? 0 : t.filter + 1);
  w.v(t.passes.length);
  for (const pass of t.passes) {
    if (pass.kind === "nfd") w.v(1);
    else if (pass.kind === "nfc") w.v(2);
    else {
      w.v(0);
      w.v(pass.rules.length);
      ruleCount += pass.rules.length;
      for (const rule of pass.rules) {
        w.v((rule.anchorStart ? 1 : 0) | (rule.anchorEnd ? 2 : 0));
        w.pattern(rule.ante);
        w.pattern(rule.key);
        w.pattern(rule.post);
        w.v(rule.out.length);
        for (const e of rule.out) w.v(e.t === "lit" ? e.c.codePointAt(0) * 2 : e.n * 2 + 1);
        w.v(rule.cursor);
      }
    }
  }
}

// Normalization. Hangul syllables are composed and decomposed by arithmetic in Unicode and
// are left out: the slugger has no rules for Hangul.
const toText = (cps) => String.fromCodePoint(...cps);
const nfd = [];
const nfkd = [];
for (let cp = 0; cp <= MAX; cp++) {
  if (!canonical.has(cp) && !compat.has(cp)) continue;
  const d = fullDecomposition(cp, false);
  const kd = fullDecomposition(cp, true);
  if (d.length !== 1 || d[0] !== cp) nfd.push([cp, toText(d)]);
  if (kd.join() !== d.join()) nfkd.push([cp, toText(kd)]);
}
w.map(nfd);
w.map(nfkd);
w.v(ccc.length);
let previous = 0;
for (const [cp, cls] of ccc) {
  w.v(cp - previous);
  previous = cp;
  w.v(cls);
}
const pairs = [];
for (const [cp, parts] of canonical) {
  if (parts.length === 2 && !excluded.has(cp)) pairs.push([parts[0], parts[1], cp]);
}
pairs.sort((a, b) => a[0] - b[0] || a[1] - b[1]);
w.v(pairs.length);
for (const [a, b, c] of pairs) {
  w.v(a);
  w.v(b);
  w.v(c);
}

const symfony = Object.entries(JSON.parse(readFileSync(join(here, "symfony.json"), "utf8")));
w.map(symfony.map(([from, to]) => [from.codePointAt(0), to]));

// iconv: only what can still be there after compatibility decomposition, and only answers
// with a letter, a digit, `@` or `&` in them or empty ones. The rest ends as a separator.
const iconv = [];
for (const line of readFileSync(join(here, "iconv.tsv"), "utf8").split("\n")) {
  if (!line || line.startsWith("#")) continue;
  const [hex, answer = ""] = line.split("\t");
  iconv.push([parseInt(hex, 16), answer]);
}
w.map(iconv);

mkdirSync(dirname(OUT), { recursive: true });
writeFileSync(OUT, Buffer.from(w.bytes));
console.log(
  `${OUT}: ${w.bytes.length} bytes; ${transforms.length} transforms, ${ruleCount} rules, ` +
    `${sets.length} sets, ${nfd.length}+${nfkd.length} decompositions, ${pairs.length} compositions, ` +
    `${symfony.length} Latin entries, ${iconv.length} iconv entries (UCD ${UCD})`,
);
