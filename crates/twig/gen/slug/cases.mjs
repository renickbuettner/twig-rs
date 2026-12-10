// Writes the oracle fixtures of the built-in slugger: crates/twig/tests/data/slug/*.tsv.
//
//   node crates/twig/gen/slug/cases.mjs            the checked-in fixtures
//   node crates/twig/gen/slug/cases.mjs --wide DIR  a wider sweep into DIR, for measuring
//   node crates/twig/gen/slug/cases.mjs --iconv     iconv.tsv, an input of translit.mjs
//
// Every row is a request to oracle.sh (PHP with intl and glibc iconv, Symfony's AsciiSlugger)
// followed by its answer. Text fields are JSON strings without the quotes.
//
//   slug  <locale>  <separator>  <text>  <expected>
//   icu   <transliterator id>    <text>  <expected>

import { spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const wide = process.argv[2] === "--wide" ? process.argv[3] : null;
const outDir = wide ?? join(here, "../../tests/data/slug");

const enc = (s) => JSON.stringify(s).slice(1, -1);
const files = new Map(); // name -> request lines
const add = (file, ...fields) => {
  if (!files.has(file)) files.set(file, new Set());
  files.get(file).add(fields.join("\t"));
};
const slug = (file, locale, text, separator = "-") => add(file, "slug", locale, enc(separator), enc(text));
const icu = (file, id, text) => add(file, "icu", id, enc(text));

const assigned = (cp) => !/\p{Cn}|\p{Cs}|\p{Co}/u.test(String.fromCodePoint(cp));
function* block(lo, hi) {
  for (let cp = lo; cp <= hi; cp++) if (assigned(cp)) yield String.fromCodePoint(cp);
}

const ALPHABETS = {
  ru: "абвгдеёжзийклмнопрстуфхцчшщъыьэюя",
  uk: "абвгґдеєжзиіїйклмнопрстуфхцчшщьюя'",
  be: "абвгдеёжзійклмнопрстуўфхцчшыьэюя'",
  bg: "абвгдежзийклмнопрстуфхцчшщъьюя",
  sr: "абвгдђежзијклљмнњопрстћуфхцчџш",
  mk: "абвгдѓежзѕијклљмнњопрстќуфхцчџш",
  kk: "аәбвгғдеёжзийкқлмнңоөпрстуұүфхһцчшщъыіьэюя",
  ky: "абвгдеёжзийклмнңоөпрстуүфхцчшщъыьэюя",
  mn: "абвгдеёжзийклмноөпрстуүфхцчшщъыьэюя",
  az: "абвгғдеәжзиыјкҝлмноөпрстуүфхһчҹш",
  tk: "абвгдеёжҗзийклмнңоөпрстуүфхцчшщъыьэәюя",
  uz: "абвгдеёжзийклмнопрстуфхцчшъьэюяўқғҳ",
  el: "αβγδεζηθικλμνξοπρσςτυφχψωάέήίόύώϊϋΐΰ",
};
const IDS = {
  ru: "Russian-Latin/BGN", uk: "Ukrainian-Latin/BGN", be: "Belarusian-Latin/BGN",
  bg: "Bulgarian-Latin/BGN", sr: "Serbian-Latin/BGN", mk: "Macedonian-Latin/BGN",
  kk: "Kazakh-Latin/BGN", ky: "Kirghiz-Latin/BGN", mn: "Mongolian-Latin/BGN",
  az: "Azerbaijani-Latin/BGN", tk: "Turkmen-Latin/BGN", uz: "Uzbek-Latin/BGN",
  el: "Greek-Latin/BGN",
};
const SENTENCES = {
  ru: ["Съешь же ещё этих мягких французских булок, да выпей чаю", "Широкая электрификация южных губерний даст мощный толчок подъёму сельского хозяйства", "Привет, мир! Объявление о съезде", "ЁЖИК В ТУМАНЕ", "Её Йошкар-Ола, район Ыйджу", "В чащах юга жил бы цитрус? Да, но фальшивый экземпляр!"],
  uk: ["Ґанок, їжі є!", "Чуєш їх, доцю, га? Кумедна ж ти, прощайся без ґольфів!", "Жебракують філософи при ґанку церкви в Гадячі, ще й шатро їхнє п'яне знаємо", "Київ і Запоріжжя", "ЗГУРІВКА згода Розгін"],
  be: ["У Іўі худы жвавы чорт у зялёнай камізэльцы пабег пад'есці фаршу з юшкай", "Мінск і Гродна", "Я жорстка заб'ю проста ў сэрца гэты расквечаны профіль, што ходзіць ля маёй хаты"],
  bg: ["Ах, чудна българска земьо, полюшвай цъфтящи жита", "Жълтата дюля беше щастлива, че пухът, който цъфна, замръзна като гьон", "София е столицата на България"],
  sr: ["Фијуче ветар у шибљу, леди пасаже и куће иза њих и гунђа у оџацима", "Љубазни фењерџија чађавог лица хоће да ми покаже штос", "Београд и Ниш"],
  mk: ["Ѕидарски пејзаж: шугав билмез со чудење џвака ќофте и кељ на туѓ цех", "Скопје и Охрид"],
  kk: ["Алматы қаласы, Қазақстан Республикасы", "Әуежай мен өзен жағасындағы үй", "Ұлттық һәм ңұсқа"],
  ky: ["Бишкек шаары, Кыргыз Республикасы", "Өзгөчө үй жана жаңы көл"],
  mn: ["Улаанбаатар хот, Монгол Улс", "Өвөрхангай аймгийн үзэсгэлэнт газар"],
  az: ["Бакы шәһәри, Азәрбајҹан Республикасы", "Ҝәнҹә вә Сумгајыт"],
  tk: ["Ашгабат шәхери, Түркменистан", "Җемгыетиң өсүши ве ңөкер"],
  uz: ["Тошкент шаҳри, Ўзбекистон Республикаси", "Қашқадарё ва Фарғона"],
  el: ["Ξεσκεπάζω την ψυχοφθόρα βδελυγμία", "Γαζέες καὶ μυρτιὲς δὲν θὰ βρῶ πιὰ στὸ χρυσαφὶ ξέφωτο", "Ταχίστη αλώπηξ βαφής ψημένη γη, δρασκελίζει υπέρ νωθρού κυνός", "Αθήνα και Θεσσαλονίκη, εύγε αυτός μπορεί ντομάτα γκρι άγγελος", "ΕΛΛΗΝΙΚΗ ΔΗΜΟΚΡΑΤΙΑ", "Ἐν ἀρχῇ ἦν ὁ λόγος, καὶ ὁ λόγος ἦν πρὸς τὸν θεόν", "Υιός, αυγό, ευχαριστώ, Εύα, ΑΥΓΟ, γγ γκ γξ γχ μπ ντ, άνθρωπος ΟΥ ου ούτε"],
};
const LATIN = ["Crème brûlée — Æsir & Straße!", "ÄÁÀÂÃÅ ÖÓÒÔÕØ ÜÚÙÛ ÉÈÊË ÍÌÎÏ Ñ Ç ÝŸ Ž Š Č Ł", "Ärger mit Öl und Übermut, ÄRGER ÖL ÜBEL, Äb ÖB Üß, ẞ STRAẞE", "Żółć gęślą jaźń, Příliš žluťoučký kůň", "Đà Nẵng, Việt Nam, İstanbul ığdır", "ﬁn ﬂow ½ ² № ™ © ® € £ ¥ µ × ÷ … – — „quote“ «x»", "ＡＢＣ ｆｕｌｌ １２３", "é ä́ ộ ñ Å"];
const MIXED = ["Hello Мир и Κόσμος 2026", "Crème brûlée по-русски", "iPhone 15 Про Max — цена", "Straße в Москве, οδός στην Αθήνα", "Ёлка-ёлочка & Co.", "a Ёж", "ab Ёж", "abc Ёж", "aЁж", "abЁж", "abcЁж", "Ёж", "1Ел", "x-Ел", "Елена и Ель", "аЕ оё ьЕ ъё", "мир, труд; май!", "(Ёж)", "«Ёж» — „еж“"];
const LOCALE_SPELLINGS = ["", "ru", "ru_RU", "ru-RU", "RU", "ru_Latn_RU", "sr", "sr_Cyrl", "sr_Cyrl_RS", "sr-Cyrl-RS", "sr_Latn", "de", "de_AT", "de-CH", "DE", "deu", "en", "en_US", "en-US", "en_US_POSIX", "EN", "fr", "el", "el_GR", "uk_UA", "he", "ar", "zh", "ko", "th", "ka", "hy", "am", "bn", "fa", "or", "ps", "zh_Hant"];
const SEPARATORS = ["-", "_", "", "--", " ", ".", "x", "ab", "..", "a..z", "é", "/", "+", "-_"];

const cap = (s) => s.charAt(0).toUpperCase() + s.slice(1);
const letters = (locale) => Array.from(ALPHABETS[locale]);
const vowelConsonant = (locale) => (locale === "el" ? ["α", "ν"] : ["а", "т"]);

// Letters of each alphabet alone and in four positions, in three case patterns.
function letterContexts(locale, emit) {
  const [v, c] = vowelConsonant(locale);
  for (const l of letters(locale)) {
    const forms = [l, l + c + v, v + l + c + v, c + l + c + v, c + v + l, `${l} ${l}${l}`];
    for (const form of forms) {
      emit(form);
      emit(cap(form));
      emit(form.toUpperCase());
    }
  }
}

// Every pair of letters, one row per first letter.
function pairs(locale, emit) {
  const all = letters(locale);
  for (const first of all) {
    const lower = all.map((second) => first + second);
    emit(lower.join(" "));
    emit(lower.map(cap).join(" "));
    emit(lower.join(" ").toUpperCase());
  }
}

const BLOCKS = {
  latin: [[0x80, 0x24f], [0x1e00, 0x1eff], [0x2c60, 0x2c7f], [0xa720, 0xa7ff], [0xab30, 0xab6f], [0xfb00, 0xfb06], [0xff00, 0xff5e]],
  marksAndSymbols: [[0x250, 0x36f], [0x2000, 0x218f], [0x2460, 0x24ff], [0x2070, 0x209f]],
  cyrillic: [[0x400, 0x52f], [0x1c80, 0x1c8f], [0x2de0, 0x2dff], [0xa640, 0xa69f]],
  greek: [[0x370, 0x3ff], [0x1f00, 0x1fff]],
};
function codePoints(names, emit) {
  for (const name of names) {
    for (const [lo, hi] of BLOCKS[name]) for (const ch of block(lo, hi)) emit(ch);
  }
}

// ---- the checked-in fixtures

const cyrillicLocales = Object.keys(ALPHABETS).filter((l) => l !== "el");

// symfony.tsv: the slug filter as a whole.
for (const [locale, sentences] of Object.entries(SENTENCES)) {
  for (const s of sentences) {
    for (const l of ["", locale]) slug("symfony", l, s);
    slug("symfony", locale, s.normalize("NFD"));
  }
  letterContexts(locale, (text) => {
    slug("symfony", "", text);
    slug("symfony", locale, text);
  });
}
for (const s of [...LATIN, ...MIXED]) {
  for (const l of LOCALE_SPELLINGS) slug("symfony", l, s);
}
for (const s of ["me@example.com & Co", "＠ ＆ fish&chips", "Ёж & ёж @ дом"]) {
  for (const l of LOCALE_SPELLINGS) slug("symfony", l, s);
}
for (const separator of SEPARATORS) {
  for (const s of ["  Hello, wörld & Ёж!  ", "xanax — axe", "a.b..c", "ébé a z", "--a--b--", ""]) {
    slug("symfony", "", s, separator);
    slug("symfony", "ru", s, separator);
  }
}
codePoints(["latin", "marksAndSymbols", "cyrillic", "greek"], (ch) => slug("symfony", "", `x${ch}y ${ch}`));
codePoints(["latin"], (ch) => slug("symfony", "de", `x${ch}y ${ch} ${ch}b ${ch}B`));
codePoints(["cyrillic"], (ch) => {
  for (const locale of cyrillicLocales) slug("symfony", locale, `x${ch}y ${ch}`);
});
codePoints(["greek"], (ch) => slug("symfony", "el", `x${ch}y ${ch}`));

// icu.tsv: each transliterator on its own, composed and decomposed input.
const anyLatin = ["Any-Latin", "Cyrillic-Latin", "Greek-Latin"];
for (const [locale, id] of Object.entries(IDS)) {
  const ids = [id, "Any-Latin", locale === "el" ? "Greek-Latin" : "Cyrillic-Latin"];
  const emit = (text) => {
    for (const each of ids) {
      icu("icu", each, text);
      icu("icu", each, text.normalize("NFD"));
    }
  };
  for (const s of SENTENCES[locale]) emit(s);
  letterContexts(locale, (text) => icu("icu", id, text));
  // Every pair of lowercase letters, one row per first letter.
  const all = letters(locale);
  for (const first of all) icu("icu", id, all.map((second) => first + second).join(" "));
}
for (const s of MIXED) for (const id of anyLatin) icu("icu", id, s);
codePoints(["cyrillic"], (ch) => icu("icu", "Cyrillic-Latin", `x${ch}y ${ch}`));
codePoints(["greek"], (ch) => {
  for (const id of ["Greek-Latin/BGN", "Greek-Latin"]) icu("icu", id, `α${ch}ν ${ch}ι ${ch}`);
});

// Random text over Latin, Cyrillic and Greek with marks, digits and punctuation, from a fixed
// seed: what no list of cases thinks of.
function random(file, count, seed) {
  let state = seed;
  const next = (n) => {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    return Math.floor((state / 2 ** 32) * n);
  };
  const pool = (ranges) => ranges.flatMap(([lo, hi]) => [...block(lo, hi)]);
  const pools = [
    Array.from("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"),
    Array.from("0123456789 -_.,;:!?'\"()@&/"),
    pool([[0xc0, 0x17f]]),
    pool([[0x410, 0x44f]]),
    pool([[0x400, 0x52f]]),
    pool([[0x386, 0x3ce]]),
    pool([[0x370, 0x3ff], [0x1f00, 0x1fff]]),
    pool([[0x300, 0x345]]),
    pool([[0xa0, 0xbf], [0x2010, 0x2044], [0x20a0, 0x20c0], [0x2100, 0x2188]]),
  ];
  const weights = [0, 0, 0, 1, 1, 2, 3, 3, 3, 3, 4, 5, 5, 5, 6, 7, 8];
  const ids = [...Object.values(IDS), "Any-Latin", "Cyrillic-Latin", "Greek-Latin"];
  for (let i = 0; i < count; i++) {
    let text = "";
    const length = 1 + next(14);
    // Mostly stay in one pool for a few characters, as real text does.
    let current = pools[weights[next(weights.length)]];
    for (let j = 0; j < length; j++) {
      if (next(3) === 0) current = pools[weights[next(weights.length)]];
      text += current[next(current.length)];
    }
    slug(file, LOCALE_SPELLINGS[next(LOCALE_SPELLINGS.length)], text, SEPARATORS[next(4) === 0 ? next(SEPARATORS.length) : 0]);
    slug(file, Object.keys(IDS)[next(13)], text);
    icu(file, ids[next(ids.length)], text);
  }
}
random("random", 1500, 20261210);

// scripts.tsv: Georgian, Armenian, Hebrew and Arabic, which came after the files above. Marks
// count as letters here: they take part in the pairs and the contexts.
const SCRIPTS = {
  ka: {
    id: "Georgian-Latin/BGN", script: "Georgian-Latin", frame: ["ა", "ნ"],
    alphabet: "აბგდევზთიკლმნოპჟრსტუფქღყშჩცძწჭხჯჰ",
    blocks: [[0x10a0, 0x10ff], [0x1c90, 0x1cbf], [0x2d00, 0x2d2f]],
    sentences: ["საქართველო, თბილისი და ქუთაისი", "ყველა ადამიანი იბადება თავისუფალი და თანასწორი თავისი ღირსებითა და უფლებებით", "ჭეშმარიტება ძვირფასია; წყალი ჯანმრთელობაა!"],
  },
  hy: {
    id: "Armenian-Latin/BGN", script: "Armenian-Latin", frame: ["ա", "ն"],
    alphabet: "աբգդեզէըթժիլխծկհձղճմյնշոչպջռսվտրցւփքօֆև",
    blocks: [[0x530, 0x58f], [0xfb13, 0xfb17]],
    sentences: ["Հայաստանի Հանրապետություն, Երևան", "Բոլոր մարդիկ ծնվում են ազատ ու հավասար իրենց արժանապատվությամբ և իրավունքներով", "ԵՐԵՎԱՆ ԵՒ ԳՅՈՒՄՐԻ", "Եվրոպա, եղբայր, Ոսկան ու որդի, ով է՞, այո՝ ոչ։ Ու ու ՈՒ Ու", "Եւ աեւ Եի եի աԵվ ևս տերև և"],
  },
  he: {
    id: "Hebrew-Latin/BGN", script: "Hebrew-Latin", frame: ["א", "נ"],
    alphabet: "אבגדהוזחטיךכלםמןנסעףפץצקרשת\u05b0\u05b1\u05b2\u05b3\u05b4\u05b5\u05b6\u05b7\u05b8\u05b9\u05bb\u05bc\u05c1\u05c2\u05bf",
    blocks: [[0x590, 0x5ff], [0xfb1d, 0xfb4f]],
    sentences: ["שלום עולם, ירושלים ותל אביב", "בְּרֵאשִׁית בָּרָא אֱלֹהִים אֵת הַשָּׁמַיִם וְאֵת הָאָרֶץ", "דג סקרן שט בים מאוכזב ולפתע מצא חברה", "ראש־העין, צה״ל, ג׳ירפה, ץ ך ם ן ף", "שָׁלוֹם שׂ שׁ בּ כּ פּ וּ וֹ"],
  },
  ar: {
    id: "Arabic-Latin/BGN", script: "Arabic-Latin", frame: ["ا", "ن"],
    alphabet: "ءآأؤإئابةتثجحخدذرزسشصضطظعغفقكلمنهوىي\u064b\u064c\u064d\u064e\u064f\u0650\u0651\u0652\u0670ـ",
    blocks: [[0x600, 0x6ff], [0x750, 0x77f], [0x8a0, 0x8ff], [0xfb50, 0xfdff], [0xfe70, 0xfeff]],
    sentences: ["مرحبا بالعالم، القاهرة والرياض", "يولد جميع الناس أحراراً متساوين في الكرامة والحقوق", "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ", "اللغة العربيّة؛ هل هذا صحيح؟ ١٢٣٤٥٦٧٨٩٠", "الشمس والقمر، مدرسة، مكة المكرمة، عبد الله", "ﻻ ﷲ ﷺ لا إله"],
  },
  fa: {
    id: "Persian-Latin/BGN", script: "Arabic-Latin", frame: ["ا", "ن"],
    alphabet: "ءآابپتثجچحخدذرزژسشصضطظعغفقکگلمنوهیكيئؤة\u064e\u064f\u0650\u0651\u0652\u200c",
    blocks: [[0x600, 0x6ff], [0xfb50, 0xfbff]],
    sentences: ["سلام دنیا، تهران و اصفهان", "همهٔ افراد بشر آزاد به دنیا می‌آیند و حیثیت و حقوقشان با هم برابر است", "خواهر، خویش، خانه‌ها، ۱۲۳۴۵۶۷۸۹۰", "پژوهش گچ چای کتاب‌خانه"],
  },
  ps: {
    id: "Pashto-Latin/BGN", script: "Arabic-Latin", frame: ["ا", "ن"],
    alphabet: "ءآابپتټثجچځڅحخدډذرړزژږسشښصضطظعغفقکګلمنڼوهیېۍئكيگ\u064e\u064f\u0650\u0651\u0652\u0654",
    blocks: [[0x600, 0x6ff]],
    sentences: ["پښتو ژبه، کابل او کندهار", "ټول انسانان ازاد زیږېدلي او په حیثیت او حقونو کې سره برابر دي", "ښوونځی، څلور، ځمکه، ډوډۍ، ړوند، ږیره، ڼ"],
  },
};
const SCRIPT_MIXED = ["Hello שלום مرحبا გამარჯობა Բարև Мир 2026", "aא", "abא", "אa", "ا1", "ა-b", "Բ.գ", "שלום, world & عالم @ დილა", "x‎א‏y", "אבג دهو", "Тбилиси თბილისი Ереван Երևան"];

function contexts(entry, emit) {
  const [v, c] = entry.frame;
  for (const l of Array.from(entry.alphabet)) {
    for (const form of [l, l + c + v, v + l + c + v, c + l + c + v, c + v + l, `${l} ${l}${l}`, `${c}${l} ${v}${l}`]) {
      emit(form);
      emit(cap(form));
      emit(form.toUpperCase());
    }
  }
}
function scriptPairs(entry, emit) {
  const all = Array.from(entry.alphabet);
  for (const first of all) {
    const row = all.map((second) => entry.frame[1] + first + second);
    emit(row.join(" "));
    emit(all.map((second) => first + second).join(" "));
    emit(row.map((each) => each.toUpperCase()).join(" "));
  }
}
function scriptRandom(file, count, seed) {
  let state = seed;
  const next = (n) => {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    return Math.floor((state / 2 ** 32) * n);
  };
  const pool = (ranges) => ranges.flatMap(([lo, hi]) => [...block(lo, hi)]);
  const pools = [
    Array.from("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"),
    Array.from("0123456789 -_.,;:!?'\"()@&/،؛؟־׳״՝՞։՚٠١٢٣٤٥٦٧٨٩۰۱۲۳۴۵۶۷۸۹ـ\u200c\u200d\u200e\u200f"),
    pool([[0x300, 0x345], [0x591, 0x5c7], [0x610, 0x61a], [0x64b, 0x65f], [0x670, 0x670], [0x6d6, 0x6ed]]),
    pool([[0x410, 0x44f], [0x391, 0x3c9], [0xc0, 0x17f]]),
    ...Object.values(SCRIPTS).flatMap((entry) => [Array.from(entry.alphabet), Array.from(entry.alphabet), pool(entry.blocks)]),
  ];
  const locales = [...Object.keys(SCRIPTS), ...Object.keys(SCRIPTS), ...LOCALE_SPELLINGS, "he_IL", "ar-EG", "fa_IR", "ps_AF", "hy_AM", "ka_GE"];
  const ids = [...Object.values(SCRIPTS).flatMap((entry) => [entry.id, entry.script]), "Any-Latin", "Any-Latin"];
  for (let i = 0; i < count; i++) {
    let text = "";
    const length = 1 + next(14);
    let current = pools[next(pools.length)];
    for (let j = 0; j < length; j++) {
      if (next(4) === 0) current = pools[next(pools.length)];
      text += current[next(current.length)];
    }
    slug(file, locales[next(locales.length)], text, SEPARATORS[next(4) === 0 ? next(SEPARATORS.length) : 0]);
    slug(file, "", text);
    icu(file, ids[next(ids.length)], text);
  }
}

for (const [locale, entry] of Object.entries(SCRIPTS)) {
  const ids = [entry.id, entry.script, "Any-Latin"];
  for (const s of entry.sentences) {
    for (const l of ["", locale]) slug("scripts", l, s);
    slug("scripts", locale, s.normalize("NFD"));
    for (const id of ids) {
      icu("scripts", id, s);
      icu("scripts", id, s.normalize("NFD"));
    }
  }
  contexts(entry, (text) => slug("scripts", locale, text));
  const all = Array.from(entry.alphabet);
  for (const first of all) {
    const row = all.map((second) => first + second).join(" ");
    slug("scripts", "", row);
    icu("scripts", entry.id, row);
    icu("scripts", entry.script, row);
  }
  for (const [lo, hi] of entry.blocks) {
    for (const ch of block(lo, hi)) {
      slug("scripts", locale, `x${ch}y ${ch}`);
      icu("scripts", entry.script, `${entry.frame[0]}${ch}${entry.frame[1]}`);
    }
  }
}
for (const s of SCRIPT_MIXED) {
  for (const l of ["", ...Object.keys(SCRIPTS), "ru", "en", "de"]) slug("scripts", l, s);
  for (const id of ["Any-Latin", ...Object.values(SCRIPTS).map((entry) => entry.script)]) icu("scripts", id, s);
}
scriptRandom("scripts", 1500, 20261211);

// ---- the wide sweep: every assigned code point of the BMP and the SMP, to see what is missing.
if (wide) {
  files.clear();
  random("random-wide", 150000, 7);
  for (const [locale, id] of Object.entries(IDS)) {
    pairs(locale, (text) => {
      slug("pairs", "", text);
      slug("pairs", locale, text);
      for (const each of [id, "Any-Latin"]) {
        icu("pairs", each, text);
        icu("pairs", each, text.normalize("NFD"));
      }
    });
  }
  scriptRandom("random-wide-scripts", 150000, 11);
  for (const [locale, entry] of Object.entries(SCRIPTS)) {
    scriptPairs(entry, (text) => {
      for (const l of ["", locale]) slug(`pairs-${locale}`, l, text);
      for (const id of [entry.id, entry.script, "Any-Latin"]) {
        icu(`pairs-${locale}`, id, text);
        icu(`pairs-${locale}`, id, text.normalize("NFD"));
      }
    });
    const all = Array.from(entry.alphabet);
    for (const a of all) {
      for (const b of all) {
        const row = all.map((c) => a + b + c).join(" ");
        slug(`triples-${locale}`, locale, row);
        slug(`triples-${locale}`, "", row);
        icu(`triples-${locale}`, entry.id, row);
      }
    }
  }
  for (const ch of block(0x80, 0x1ffff)) slug("all-code-points", "", `x${ch}y ${ch}`);
  for (const [locale, id] of Object.entries(IDS)) {
    const all = letters(locale);
    for (const a of all) {
      for (const b of all) {
        const row = all.map((c) => a + b + c);
        for (const text of [row.join(" "), row.map(cap).join(" "), row.join(" ").toUpperCase()]) {
          slug(`triples-${locale}`, locale, text);
          slug(`triples-${locale}`, "", text);
          icu(`triples-${locale}`, id, text);
        }
      }
    }
  }
}

// ---- ask the oracle and write

const oracle = join(here, "oracle.sh");
const run = (args, input) => {
  const result = spawnSync(oracle, args, { input, encoding: "utf8", maxBuffer: 1 << 30 });
  if (result.status !== 0) throw new Error(result.stderr || `oracle.sh ${args} failed`);
  return result.stdout;
};
const versions = run(["versions"], "").trim();

// iconv.tsv: what the last step of UnicodeString::ascii makes of a character that is still
// there. Only characters that are their own NFKD form can be, and only three kinds of answer
// matter: one with a letter or a digit in it, one with `@` or `&`, which the locale `en` spells
// out, and the empty one, which removes the character.
// Every other answer ends as a separator, like the `?` of a character iconv does not know.
if (process.argv[2] === "--iconv") {
  const chars = [...block(0x80, 0x2ffff)].filter((ch) => ch.normalize("NFKD") === ch);
  const answers = run([], chars.map((ch) => `iconv\t${enc(ch)}`).join("\n") + "\n").split("\n");
  const rows = [];
  chars.forEach((ch, i) => {
    const answer = JSON.parse(`"${answers[i]}"`);
    if (answer === "" || /[A-Za-z0-9@&]/.test(answer)) {
      rows.push(`${ch.codePointAt(0).toString(16).toUpperCase().padStart(4, "0")}\t${answer}`);
    }
  });
  const header =
    "# Generated by gen/slug/cases.mjs --iconv; do not edit.\n" +
    `# Answered by ${versions}.\n` +
    "# Code point and what iconv('UTF-8', 'ASCII//TRANSLIT') makes of it in the C locale, after\n" +
    "# UnicodeString::ascii() has stripped leading quote characters. Only answers that hold a\n" +
    "# letter, a digit, @ or &, or are empty.\n";
  writeFileSync(join(here, "iconv.tsv"), `${header}${rows.join("\n")}\n`);
  console.log(`iconv.tsv: ${rows.length} of ${chars.length} characters`);
  process.exit(0);
}
mkdirSync(outDir, { recursive: true });
for (const [name, set] of files) {
  const requests = [...set];
  const answers = run([], requests.join("\n") + "\n").split("\n");
  if (answers.length !== requests.length + 1) throw new Error(`${name}: ${answers.length - 1} answers for ${requests.length} requests`);
  const header = `# Generated by gen/slug/cases.mjs; do not edit.\n# Answered by ${versions}.\n`;
  const body = requests.map((request, i) => `${request}\t${answers[i]}`).join("\n");
  const file = join(outDir, `${name}.tsv`);
  writeFileSync(file, `${header}${body}\n`);
  console.log(`${file}: ${requests.length} rows, ${readFileSync(file).length} bytes`);
}
