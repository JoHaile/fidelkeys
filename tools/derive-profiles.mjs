// Derive FidelKeys mapping profiles from the upstream Keyman keyboard sources.
//
// Sources (both MIT licensed, snapshots kept under research/):
//   - research/gff_amharic/gff_amharic.kmn          (GFF Amharic / SERA)
//   - research/sil_power_g/sil_ethiopic_power_g.kmn (SIL Ethiopic Power-G 1.2.6)
//
// Output: crates/keyboard-core/profiles/*.tsv  (keys <TAB> output, UTF-8)
// The script also self-checks a small corpus before writing anything.
//
// Run: node tools/derive-profiles.mjs

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

const read = (p) => fs.readFileSync(path.join(ROOT, p), "utf8");

// ---------------------------------------------------------------------------
// Keyman store parser (only what we need: store(name) value value ...)
// ---------------------------------------------------------------------------
function parseStores(src) {
  const logical = [];
  let buf = null;
  for (const raw of src.split(/\r?\n/)) {
    const t = raw.trimEnd();
    const continued = /\\\s*$/.test(t);
    if (buf !== null) {
      buf += " " + t.replace(/\\\s*$/, "");
      if (!continued) {
        logical.push(buf);
        buf = null;
      }
      continue;
    }
    if (/^\s*store\s*\(/i.test(raw)) {
      if (continued) buf = t.replace(/\\\s*$/, "");
      else logical.push(raw);
    }
  }
  const stores = new Map();
  for (const l of logical) {
    const m = l.match(/^\s*store\s*\(\s*(.+?)\s*\)\s*(.*)$/);
    if (!m) continue;
    const name = m[1].replace(/^['"]|['"]$/g, "");
    const items = [];
    const re = /"([^"]*)"|'([^']*)'|(U\+[0-9A-Fa-f]{4,6})/g;
    let mm;
    while ((mm = re.exec(m[2])) !== null) {
      if (mm[1] !== undefined) for (const ch of mm[1]) items.push(ch);
      else if (mm[2] !== undefined) for (const ch of mm[2]) items.push(ch);
      else if (mm[3] !== undefined) items.push(String.fromCodePoint(parseInt(mm[3].slice(2), 16)));
    }
    stores.set(name, items);
  }
  return stores;
}

function makeRuleset() {
  const rules = new Map();
  const add = (key, value) => {
    if (!key) throw new Error("empty key");
    const prev = rules.get(key);
    if (prev !== undefined && prev !== value) {
      throw new Error(`rule conflict for ${JSON.stringify(key)}: ${prev} vs ${value}`);
    }
    rules.set(key, value);
  };
  return { rules, add };
}

// ---------------------------------------------------------------------------
// SERA / GFF Amharic  (phonetic: type as you hear, bare consonant = 6th order)
// ---------------------------------------------------------------------------
function buildSera(src) {
  const s = parseStores(src);
  const { rules, add } = makeRuleset();

  const order = {
    first: s.get("ግዕዝ"),
    second: s.get("ካዕብ"),
    third: s.get("ሣልስ"),
    fourth: s.get("ራብዕ"),
    fifth: s.get("ኃምስ"),
    sixth: s.get("ሳድስ"),
    seventh: s.get("ሳብዕ"),
  };
  const families = order.sixth?.length ?? 0;
  if (families < 30) throw new Error("SERA: syllabary stores not found");
  for (const [k, v] of Object.entries(order)) {
    if (!v || v.length !== families) throw new Error(`SERA: missing/odd store ${k}`);
  }

  // key -> sixth-order (bare) glyph
  const keyToSixth = new Map();
  const enKeys = s.get("enKeys");
  const enSixth = s.get("ሳድስKeys");
  for (let i = 0; i < enKeys.length; i++) keyToSixth.set(enKeys[i], enSixth[i]);
  const otherKeys = [...s.keys()].find((k) => k.startsWith("ሌሎች") && k.endsWith("keys"));
  const otherSixth = [...s.keys()].find((k) => k.startsWith("ሌሎች") && k !== otherKeys);
  const ok = s.get(otherKeys);
  const ov = s.get(otherSixth);
  for (let i = 0; i < ok.length; i++) keyToSixth.set(ok[i], ov[i]);

  // In the GFF keyboard the uppercase vowel keys work like the lowercase ones
  // ("sA" -> ሳ), while other capitals select different consonants (S -> ጽ).
  const orderSuffixes = {
    first: ["e", "E"],
    second: ["u", "U"],
    third: ["i", "I"],
    fourth: ["a", "A"],
    fifth: ["ie", "iE", "Ie", "IE"],
    seventh: ["o", "O"],
  };

  // consonant + vowel suffix
  for (const [key, sixthChar] of keyToSixth) {
    const idx = order.sixth.indexOf(sixthChar);
    if (idx < 0) throw new Error(`SERA: ${key} -> ${sixthChar} not in syllabary`);
    add(key, sixthChar);
    for (const [orderName, suffixes] of Object.entries(orderSuffixes)) {
      for (const suffix of suffixes) add(key + suffix, order[orderName][idx]);
    }
  }

  // lone vowels (alef family) - simplified from the GFF chains
  const lone = { a: "አ", A: "አ", u: "ኡ", U: "ኡ", i: "ኢ", I: "ኢ", e: "እ", E: "እ", o: "ኦ", O: "ኦ" };
  for (const [k, v] of Object.entries(lone)) add(k, v);
  // GFF rule: 'ኢ' + e -> ኤ (so "ie" is the standalone fifth-order alef vowel)
  for (const suffix of ["ie", "iE", "Ie", "IE"]) add(suffix, "ኤ");

  // labiovelars: second-order form + 'a' -> labialised fourth order
  const labSecond = s.get("ካዕብ፡መደበኛ");
  const labFourth = s.get("ዘመደ፡ራብዕ፡መደበኛ");
  if (!labSecond || !labFourth) throw new Error("SERA: missing labiovelar stores");
  // Every key sequence that produces a given syllable (some have aliases such as "lu" and "Lu").
  const producers = new Map();
  for (const [k, v] of rules) {
    if (!producers.has(v)) producers.set(v, []);
    producers.get(v).push(k);
  }
  for (let i = 0; i < labSecond.length; i++) {
    for (const seq of producers.get(labSecond[i]) ?? []) {
      add(seq + "a", labFourth[i]);
      add(seq + "A", labFourth[i]);
    }
  }
  // special labiovelars for h, kh, k, q, g: five orders, typed as the second
  // order (hu/Ku/ku/qu/gu) + e/u/i/a (+ e again on the third order for the 5th).
  const specialU = s.get("ካዕብ፡ልዩ");
  const specialOut = ["ዘመደ፡ግዕዝ", "ዘመደ፡ካዕብ", "ዘመደ፡ሣልስ", "ዘመደ፡ራብዕ", "ዘመደ፡ኃምስ"];
  const specialSuffix = [["e", "E"], ["u", "U"], ["i", "I"], ["a", "A"]];
  if (specialU) {
    for (let i = 0; i < specialU.length; i++) {
      const seqs = producers.get(specialU[i]) ?? [];
      for (const seq of seqs) {
        for (let j = 0; j < specialSuffix.length; j++) {
          const arr = s.get(specialOut[j]);
          if (!arr || !arr[i]) continue;
          for (const suffix of specialSuffix[j]) add(seq + suffix, arr[i]);
        }
        // fifth order: third order + e  (e.g. kui + e -> ኴ)
        const fifth = s.get(specialOut[4]);
        if (fifth && fifth[i]) {
          for (const suffix of ["ie", "iE", "Ie", "IE"]) add(seq + suffix, fifth[i]);
        }
      }
    }
  }

  // punctuation
  add(":", "፡");
  add("::", "።");
  add(",", "፣");
  add(",,", "፥");
  add(";", "፤");
  add(";;", ";");
  add("<", "‹");
  add("<<", "«");
  add(">", "›");
  add(">>", "»");
  add("_", "\u135F"); // gemination mark

  // Ethiopic numerals: #1 .. #9
  const ethDigits = "፩፪፫፬፭፮፯፰፱";
  for (let d = 1; d <= 9; d++) {
    const ch = ethDigits[d - 1];
    if (ch) add("#" + d, ch);
  }

  return rules;
}

// ---------------------------------------------------------------------------
// SIL Ethiopic Power-G  (original Power Ge'ez: bare key = 1st order)
// ---------------------------------------------------------------------------
function buildPowerGeez(src) {
  const s = parseStores(src);
  const { rules, add } = makeRuleset();

  const key = s.get("key");
  const first = s.get("first");
  if (!key || key.length !== 37) throw new Error(`Power-G: key store has ${key?.length} entries`);
  for (const n of ["second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "diph"]) {
    if (!s.get(n) || s.get(n).length < 37) throw new Error(`Power-G: odd store ${n}`);
  }

  const suffixByOrder = [
    ["second", "u"],
    ["third", "i"],
    ["fourth", "a"],
    ["fifth", "y"],
    ["sixth", "e"],
    ["seventh", "o"],
  ];
  for (let i = 0; i < key.length; i++) {
    const k = key[i];
    add(k, first[i]);
    for (const [store, suffix] of suffixByOrder) {
      const v = s.get(store)[i];
      if (v !== first[i]) add(k + suffix, v);
    }
    const eighth = s.get("eighth")[i];
    if (eighth !== first[i]) add(k + "O", eighth);
    add(k + "W", s.get("diph")[i]);
  }

  // lone vowels
  add("u", "ኡ");
  add("i", "ኢ");
  add("a", "ኣ");
  add("e", "እ");
  add("o", "ኦ");
  add("W", "ኧ");
  add("U", "ዑ");
  add("I", "ዒ");
  add("A", "ዓ");
  add("E", "ዔ");
  add("O", "ዖ");

  // diphthong groups
  const dgKeys = ["m", "r", "q", "Q", "b", "L", "k", "K", "g", "G", "f", "p"];
  const dg = {
    base: s.get("DGbase"),
    second: s.get("DGsecond"),
    third: s.get("DGthird"),
    fifth: s.get("DGfifth"),
    seventh: s.get("DGseventh"),
    special: s.get("DGspecial"),
  };
  for (const [n, v] of Object.entries(dg)) if (!v || v.length !== 12) throw new Error(`Power-G: odd store DG ${n}`);
  for (let i = 0; i < dgKeys.length; i++) {
    const stem = dgKeys[i] + "W";
    // consistency: the simple W form and the DG base must agree when both exist
    if (rules.get(stem) !== dg.base[i]) {
      console.warn(`note: ${stem} -> ${rules.get(stem)}, DGbase -> ${dg.base[i]}`);
    }
    add(stem + "a", dg.base[i]);
    add(stem + "u", dg.second[i]);
    add(stem + "i", dg.third[i]);
    add(stem + "y", dg.fifth[i]);
    add(stem + "o", dg.seventh[i]);
    add(stem + "I", dg.special[i]);
  }

  // bracket alternates from the source
  add("h[", "ኀ");
  add("H[", "ኸ");
  add("s[", "ሠ");
  add("t[", "ጸ");
  add("T[", "ፀ");

  // punctuation (exactly as in the source's Punctuation group)
  add(":", "፡");
  add("::", "፨");
  add(":::", "፡");
  add(".", "።");
  add("..", ".");
  add("./", "፠");
  add(",", "፥");
  add(",,", "፣");
  add(",,,", "፥");
  add(";", "፤");
  add(":-", "፦");
  add(":.", "፧");
  add("<<", "«");
  add('<"', "«");
  add("<'", "‹");
  add(">>", "»");
  add('>"', "»");
  add(">'", "›");

  // Ethiopic numerals: digit then *
  const ethDigits = "፩፪፫፬፭፮፯፰፱";
  for (let d = 1; d <= 9; d++) {
    const ch = ethDigits[d - 1];
    if (ch) add(d + "*", ch);
  }

  return rules;
}

// ---------------------------------------------------------------------------
// Tiny reference simulator (mirrors crates/keyboard-core/src/engine.rs)
// ---------------------------------------------------------------------------
function makeSim(rules) {
  const keys = [...rules.keys()];
  const hasLonger = (p) => keys.some((k) => k.length > p.length && k.startsWith(p));
  const value = (p) => (rules.has(p) ? rules.get(p) : undefined);
  let pending = "";
  const fallback = () => {
    for (let i = pending.length; i >= 1; i--) {
      const head = pending.slice(0, i);
      const v = value(head);
      if (v !== undefined) return v + pending.slice(i);
    }
    return pending;
  };
  return {
    feed(keysStr) {
      let out = "";
      for (const ch of keysStr) {
        if (ch === " ") {
          out += fallback() + " ";
          pending = "";
          continue;
        }
        let c = ch;
        for (;;) {
          const cand = pending + c;
          if (value(cand) !== undefined || hasLonger(cand)) {
            if (hasLonger(cand)) {
              pending = cand;
            } else {
              out += value(cand);
              pending = "";
            }
            break;
          }
          if (pending === "") {
            out += c;
            break;
          }
          out += fallback();
          pending = "";
        }
      }
      return out + fallback();
    },
  };
}

// ---------------------------------------------------------------------------
// Verification corpus
// ---------------------------------------------------------------------------
const SERA_CORPUS = [
  ["selam", "ሰላም"],
  ["amarNa", "አማርኛ"],
  ["kremt", "ክረምት"],
  ["Som", "ጾም"],
  ["ityoPya", "ኢትዮጵያ"],
  ["kua", "ኳ"],
  ["kuA", "ኳ"],
  ["kuie", "ኴ"],
  ["sA", "ሳ"],
  ["sE", "ሰ"],
  ["sIE", "ሴ"],
  ["xro", "ሽሮ"],
  ["gizie", "ጊዜ"],
  ["cernet", "ቸርነት"],
  ["TienaysTlN", "ጤናይስጥልኝ"],
  ["selam ", "ሰላም "],
  ["::", "።"],
  [",,", "፥"],
  ["#1#2", "፩፪"],
];

const PG_CORPUS = [
  ["slame", "ሰላም"],
  ["xmareNa", "አማርኛ"],
  ["kermete", "ክረምት"],
  ["Fome", "ጾም"],
  ["iteYoPeYa", "ኢትዮጵያ"],
  ["kW", "ኳ"],
  ["kWa", "ኳ"],
  ["Sero", "ሽሮ"],
  ["gizy", "ጊዜ"],
  ["crente", "ቸርነት"],
  ["TynaYeseTeleNe", "ጤናይስጥልኝ"],
  ["slame ", "ሰላም "],
  ["..", "."],
  [",,", "፣"],
  ["1*2*", "፩፪"],
];

function verify(name, rules, corpus) {
  let bad = 0;
  for (const [keysStr, expected] of corpus) {
    const got = makeSim(rules).feed(keysStr);
    if (got !== expected) {
      bad++;
      console.error(`FAIL ${name}: "${keysStr}" -> ${[...got].map((c) => c.codePointAt(0).toString(16)).join(" ")}  expected "${expected}"`);
    }
  }
  return bad;
}

// ---------------------------------------------------------------------------
// Main
// ---------------------------------------------------------------------------
function render(name, sourceNote, rules) {
  const sorted = [...rules.entries()].sort((a, b) => a[0].length - b[0].length || (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0));
  const lines = [
    `// FidelKeys profile: ${name}`,
    `// ${sourceNote}`,
    `// Generated by tools/derive-profiles.mjs - do not edit by hand.`,
    `// Format: keys <TAB> output    (lines starting with // are comments; keys are ASCII)`,
  ];
  for (const [k, v] of sorted) lines.push(`${k}\t${v}`);
  return lines.join("\n") + "\n";
}

const seraRules = buildSera(read("research/gff_amharic/gff_amharic.kmn"));
const pgRules = buildPowerGeez(read("research/sil_power_g/sil_ethiopic_power_g.kmn"));

let failures = verify("sera", seraRules, SERA_CORPUS) + verify("power_geez", pgRules, PG_CORPUS);
if (failures) {
  console.error(`${failures} corpus check(s) failed - nothing written.`);
  process.exit(1);
}

const outDir = path.join(ROOT, "crates", "keyboard-core", "profiles");
fs.mkdirSync(outDir, { recursive: true });
fs.writeFileSync(
  path.join(outDir, "sera_phonetic.tsv"),
  render("sera_phonetic", "Derived from GFF Amharic (SERA) v3.3, (c) Geez Frontier Foundation, MIT.", seraRules),
);
fs.writeFileSync(
  path.join(outDir, "power_geez.tsv"),
  render("power_geez", "Derived from SIL Ethiopic Power-G v1.2.6, (c) SIL Ethiopia, MIT.", pgRules),
);

console.log(`sera_phonetic: ${seraRules.size} rules`);
console.log(`power_geez:    ${pgRules.size} rules`);
console.log("corpus checks passed");
