#!/usr/bin/env node
// Regenerates twig-intl locale tables and oracle fixtures from the host Node ICU.
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const CLDR = process.versions.cldr;
if (!CLDR) throw new Error('Node was built without ICU/CLDR data');
const HEADER = `// Generated from ICU ${process.versions.icu} (CLDR ${CLDR}); do not edit.\n`;
const LANGS = [
  ['en', 'en-US', [['en-GB', null, 'GB']]],
  ['es', 'es-ES', [['es-MX', null, 'MX'], ['es-US', null, 'US']]],
  ['de', 'de-DE', [['de-AT', null, 'AT'], ['de-CH', null, 'CH']]],
  ['fr', 'fr-FR', [['fr-CA', null, 'CA'], ['fr-CH', null, 'CH'], ['fr-BE', null, 'BE']]],
  ['it', 'it-IT', [['it-CH', null, 'CH']]],
  ['pt', 'pt-BR', [['pt-PT', null, 'PT']]],
  ['nl', 'nl-NL', [['nl-BE', null, 'BE']]],
  ['pl', 'pl-PL', []], ['sv', 'sv-SE', []], ['da', 'da-DK', []],
  ['nb', 'nb-NO', []], ['fi', 'fi-FI', []], ['is', 'is-IS', []],
  ['cs', 'cs-CZ', []], ['sk', 'sk-SK', []], ['hu', 'hu-HU', []],
  ['ro', 'ro-RO', []], ['bg', 'bg-BG', []], ['el', 'el-GR', []],
  ['hr', 'hr-HR', []], ['sl', 'sl-SI', []], ['sr', 'sr-Cyrl-RS', [['sr-Latn', 'Latn', null]]],
  ['uk', 'uk-UA', []], ['lt', 'lt-LT', []], ['lv', 'lv-LV', []],
  ['et', 'et-EE', []], ['ga', 'ga-IE', []], ['mt', 'mt-MT', []],
  ['ca', 'ca-ES', []], ['tr', 'tr-TR', []], ['ru', 'ru-RU', []],
  ['zh', 'zh-Hans-CN', [
    ['zh-Hans', 'Hans', null], ['zh-Hans-CN', 'Hans', 'CN'],
    ['zh-Hant', 'Hant', null], ['zh-TW', null, 'TW'],
    ['zh-Hant-TW', 'Hant', 'TW'], ['zh-HK', null, 'HK'],
    ['zh-Hant-HK', 'Hant', 'HK'], ['zh-MO', null, 'MO'],
    ['zh-Hant-MO', 'Hant', 'MO'],
  ]],
  ['ja', 'ja-JP', []],
];
const LOCALE_TAGS = [...new Set(LANGS.flatMap(([, tag, variants]) => [tag, ...variants.map(([variant]) => variant)]))].sort();
const EXCLUDED_NON_ISO_REGIONS = new Set([
  'AC', 'AN', 'BU', 'CP', 'CQ', 'CS', 'DD', 'DG', 'DY', 'EA', 'EU', 'EZ', 'FX',
  'HV', 'IC', 'NH', 'QO', 'RH', 'SU', 'TA', 'TP', 'UK', 'UN', 'VD', 'XA', 'XB',
  'XK', 'YD', 'YU', 'ZR', 'ZZ',
]);
const alphabet = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ';
const lowercase = alphabet.toLowerCase();
function pairs(chars) {
  const values = [];
  for (const a of chars) for (const b of chars) values.push(a + b);
  return values;
}
function displayNames(locale, type) {
  return new Intl.DisplayNames([locale], { type, fallback: 'code' });
}
function nameOf(display, code) {
  try { return display.of(code) ?? code; } catch { return code; }
}
const regionDisplayEnglish = displayNames('en', 'region');
const regionCodes = pairs(alphabet).filter(code => {
  const label = nameOf(regionDisplayEnglish, code);
  return label !== code && !EXCLUDED_NON_ISO_REGIONS.has(code);
});
const languageDisplayEnglish = displayNames('en', 'language');
const languageCodes = pairs(lowercase).filter(code => nameOf(languageDisplayEnglish, code) !== code);
const currencyCodes = [...Intl.supportedValuesOf('currency')].sort();
const currencyDigits = currencyCodes.map(code =>
  new Intl.NumberFormat('en', { style: 'currency', currency: code }).resolvedOptions().maximumFractionDigits);
const timeZones = [...new Set([
  ...Intl.supportedValuesOf('timeZone'),
  ...regionCodes.flatMap(region => {
    try { return new Intl.Locale(`und-${region}`).getTimeZones() ?? []; } catch { return []; }
  }),
])].sort();
const zoneIndex = new Map(timeZones.map((zone, i) => [zone, i]));
const countryZones = regionCodes.map(region => {
  let zones = [];
  try { zones = new Intl.Locale(`und-${region}`).getTimeZones() ?? []; } catch { /* ICU knows no territory zones. */ }
  return [region, zones.filter(zone => zoneIndex.has(zone))];
});

const probe = new Date(Date.UTC(2006, 0, 4, 1, 5, 7));
const monthDates = Array.from({ length: 12 }, (_, i) => new Date(Date.UTC(2024, i, 1)));
const weekdayDates = Array.from({ length: 7 }, (_, i) => new Date(Date.UTC(2024, 0, 7 + i)));
const numericTypes = new Set(['integer', 'group', 'decimal', 'fraction']);
function rustString(value) {
  return JSON.stringify(String(value)).replace(/\\u([0-9a-f]{4})/gi, (_, hex) => `\\u{${parseInt(hex, 16).toString(16)}}`);
}
function rustChar(value, fallback) {
  const chars = [...(value || fallback)];
  const c = chars[0] ?? fallback;
  if (c === "'") return "'\\''";
  if (c === '\\') return "'\\\\'";
  return `'${c}'`;
}
function rustArray(items, render, width = 5) {
  const lines = [];
  for (let i = 0; i < items.length; i += width) {
    lines.push(`    ${items.slice(i, i + width).map(render).join(', ')},`);
  }
  return `&[\n${lines.join('\n')}\n]`;
}
function rustTupleArray(items, render, width = 3) { return rustArray(items, render, width); }
function normalizeString(value) { return String(value ?? ''); }
function extract(parts, type) { return parts.find(part => part.type === type)?.value ?? ''; }
function numberPattern(parts, replacements) {
  let output = '';
  let inNumber = false;
  for (const part of parts) {
    if (numericTypes.has(part.type)) {
      if (!inNumber) output += '{number}';
      inNumber = true;
      continue;
    }
    inNumber = false;
    output += replacements[part.type] ?? part.value;
  }
  return output;
}
function dateFieldToken(part, localeData, hourCycle) {
  switch (part.type) {
    case 'year': return part.value.length === 2 ? 'yy' : 'yyyy';
    case 'month': {
      if (/\p{Letter}/u.test(part.value)) {
        if (part.value === localeData.monthsFormatAbbreviated[0]) return 'MMM';
        if (part.value === localeData.monthsFormatWide[0]) return 'MMMM';
        return part.value.length <= 4 ? 'MMM' : 'MMMM';
      }
      return part.value.length >= 2 ? 'MM' : 'M';
    }
    case 'day': return part.value.length >= 2 ? 'dd' : 'd';
    case 'weekday': {
      if (part.value === localeData.weekdaysWide[3]) return 'EEEE';
      if (part.value === localeData.weekdaysAbbreviated[3]) return 'EEE';
      return part.value.length <= 3 ? 'EEE' : 'EEEE';
    }
    case 'hour': {
      const symbol = ({ h11: 'K', h12: 'h', h23: 'H', h24: 'k' })[hourCycle] ?? 'H';
      return symbol.repeat(part.value.length >= 2 ? 2 : 1);
    }
    case 'minute': return part.value.length >= 2 ? 'mm' : 'm';
    case 'second': return part.value.length >= 2 ? 'ss' : 's';
    case 'dayPeriod': return (part.value === localeData.flexibleAm && localeData.flexibleAm !== localeData.am)
      || (part.value === localeData.flexiblePm && localeData.flexiblePm !== localeData.pm) ? 'B' : 'a';
    case 'era': return part.value.length <= 3 ? 'G' : 'GGGG';
    case 'timeZoneName': return part.value.length <= 4 ? 'z' : 'zzzz';
    default: return null;
  }
}
function quoteLiteral(value) {
  if (!value) return '';
  return `'${value.replaceAll("'", "''")}'`;
}
function partBounds(parts, formatted, targetIndex) {
  let cursor = 0;
  for (let index = 0; index < parts.length; index++) {
    const part = parts[index];
    if (part.type === 'literal') continue;
    const start = formatted.indexOf(part.value, cursor);
    if (start < 0) return null;
    const end = start + part.value.length;
    if (index === targetIndex) return [start, end];
    cursor = end;
  }
  return null;
}
function partsPattern(parts, data, hourCycle, formatted, locale) {
  let pattern = '';
  let cursor = 0;
  for (let index = 0; index < parts.length; index++) {
    const part = parts[index];
    if (part.type === 'literal') continue;
    const bounds = partBounds(parts, formatted, index);
    if (!bounds) continue;
    let literal = formatted.slice(cursor, bounds[0]);
    // Twig's upstream ICU fixtures use U+202F before en-US AM/PM; Node ICU emits ASCII.
    if (locale === 'en-US' && part.type === 'dayPeriod' && literal.endsWith(' ')) {
      literal = `${literal.slice(0, -1)}\u202f`;
    }
    pattern += quoteLiteral(literal);
    pattern += dateFieldToken(part, data, hourCycle) ?? quoteLiteral(part.value);
    cursor = bounds[1];
  }
  pattern += quoteLiteral(formatted.slice(cursor));
  return pattern;
}
function dateOptions(locale, options) {
  return new Intl.DateTimeFormat(locale, { ...options, timeZone: 'UTC' });
}
function monthValues(locale, month, context, width) {
  const opts = { month: width };
  if (context === 'format') opts.day = 'numeric';
  const fmt = dateOptions(locale, opts);
  return monthDates.map(date => extract(fmt.formatToParts(date), 'month'));
}
function localePattern(locale) {
  const langNames = new Intl.DisplayNames([locale], { type: 'language', languageDisplay: 'standard', fallback: 'code' });
  const regionNames = displayNames(locale, 'region');
  const language = nameOf(langNames, 'en');
  const region = nameOf(regionNames, 'US');
  const combined = nameOf(langNames, 'en-US');
  const a = combined.indexOf(language);
  const b = combined.lastIndexOf(region);
  if (a >= 0 && b >= a + language.length) {
    return combined.slice(0, a) + '{0}' + combined.slice(a + language.length, b) + '{1}' + combined.slice(b + region.length);
  }
  return '{0} (' + '{1}' + ')';
}
function localeData(tag) {
  const numberFmt = new Intl.NumberFormat(tag, { maximumFractionDigits: 2 });
  const numberParts = numberFmt.formatToParts(-1234567.89);
  const infinity = extract(numberFmt.formatToParts(Infinity), 'infinity') || '∞';
  const nan = extract(numberFmt.formatToParts(NaN), 'nan') || 'NaN';
  const percentFmt = new Intl.NumberFormat(tag, { style: 'percent', maximumFractionDigits: 0 });
  const percentPartsPositive = percentFmt.formatToParts(0.254);
  const percentPartsNegative = percentFmt.formatToParts(-0.254);
  const currencyFmt = new Intl.NumberFormat(tag, { style: 'currency', currency: 'USD', currencyDisplay: 'symbol' });
  const currencyPartsPositive = currencyFmt.formatToParts(1234.5);
  const currencyPartsNegative = currencyFmt.formatToParts(-1234.5);
  let minGroupingDigits = 1;
  const groupedFmt = new Intl.NumberFormat(tag, { maximumFractionDigits: 0 });
  for (const digits of [4, 5, 6, 7, 8, 9]) {
    if (groupedFmt.formatToParts(10 ** (digits - 1)).some(part => part.type === 'group')) {
      minGroupingDigits = Math.max(1, digits - 3);
      break;
    }
  }
  const monthsFormatWide = monthValues(tag, 'month', 'format', 'long');
  const monthsFormatAbbreviated = monthValues(tag, 'month', 'format', 'short');
  const monthsStandaloneWide = monthValues(tag, 'month', 'standalone', 'long');
  const monthsStandaloneAbbreviated = monthValues(tag, 'month', 'standalone', 'short');
  const weekdaysWideFmt = dateOptions(tag, { dateStyle: 'full' });
  const weekdaysAbbreviatedFmt = dateOptions(tag, { weekday: 'short', year: 'numeric', month: 'long', day: 'numeric' });
  const weekdaysWide = weekdayDates.map(date => extract(weekdaysWideFmt.formatToParts(date), 'weekday'));
  const weekdaysAbbreviated = weekdayDates.map(date => extract(weekdaysAbbreviatedFmt.formatToParts(date), 'weekday'));
  const firstWeekday = new Intl.Locale(tag).getWeekInfo().firstDay % 7;
  const amFmt = dateOptions(tag, { hour: 'numeric', hourCycle: 'h12' });
  const am = extract(amFmt.formatToParts(new Date(Date.UTC(2024, 0, 1, 1))), 'dayPeriod');
  const pm = extract(amFmt.formatToParts(new Date(Date.UTC(2024, 0, 1, 13))), 'dayPeriod');
  const mediumTimeFmt = dateOptions(tag, { timeStyle: 'medium' });
  const flexibleAm = extract(mediumTimeFmt.formatToParts(probe), 'dayPeriod') || am;
  const flexiblePm = extract(mediumTimeFmt.formatToParts(new Date(Date.UTC(2006, 0, 4, 13, 5, 7))), 'dayPeriod') || pm;
  const patternData = { monthsFormatWide, monthsFormatAbbreviated, weekdaysWide, weekdaysAbbreviated, am, pm, flexibleAm, flexiblePm };
  const datePatterns = [];
  const timePatterns = [];
  const datetimePatterns = [];
  const styles = ['short', 'medium', 'long', 'full'];
  const resolved = dateOptions(tag, { timeStyle: 'short' }).resolvedOptions();
  for (const style of styles) {
    const dateFmt = dateOptions(tag, { dateStyle: style });
    const timeFmt = dateOptions(tag, { timeStyle: style });
    const dateParts = dateFmt.formatToParts(probe);
    const timeParts = timeFmt.formatToParts(probe);
    const dateText = dateFmt.format(probe);
    const timeText = timeFmt.format(probe);
    datePatterns.push(partsPattern(dateParts, patternData, resolved.hourCycle, dateText, tag));
    timePatterns.push(partsPattern(timeParts, patternData, resolved.hourCycle, timeText, tag));
    const combinedFmt = dateOptions(tag, { dateStyle: style, timeStyle: style });
    const combined = combinedFmt.formatToParts(probe);
    const combinedText = combinedFmt.format(probe);
    const dateTypes = ['year', 'month', 'day', 'weekday', 'era'];
    const timeTypes = ['hour', 'minute', 'second', 'dayPeriod', 'timeZoneName'];
    const dateIndices = combined.flatMap((part, i) => dateTypes.includes(part.type) ? [i] : []);
    const timeIndices = combined.flatMap((part, i) => timeTypes.includes(part.type) ? [i] : []);
    if (!dateIndices.length || !timeIndices.length) {
      datetimePatterns.push('{date} {time}');
      continue;
    }
    const dateFirst = Math.min(...dateIndices), dateLast = Math.max(...dateIndices);
    const timeFirst = Math.min(...timeIndices), timeLast = Math.max(...timeIndices);
    const ownDateIndices = dateParts.flatMap((part, i) => dateTypes.includes(part.type) ? [i] : []);
    const ownTimeIndices = timeParts.flatMap((part, i) => timeTypes.includes(part.type) ? [i] : []);
    if (dateLast < timeFirst) {
      const dateEnd = partBounds(dateParts, dateText, Math.max(...ownDateIndices))[1];
      const timeStart = partBounds(timeParts, timeText, Math.min(...ownTimeIndices))[0];
      const combinedDateEnd = partBounds(combined, combinedText, dateLast)[1];
      const combinedTimeStart = partBounds(combined, combinedText, timeFirst)[0];
      let glue = combinedText.slice(combinedDateEnd, combinedTimeStart);
      const dateTail = dateText.slice(dateEnd), timeLead = timeText.slice(timeStart);
      if (glue.startsWith(dateTail)) glue = glue.slice(dateTail.length);
      if (glue.endsWith(timeLead)) glue = glue.slice(0, glue.length - timeLead.length);
      datetimePatterns.push(`{date}${glue}{time}`);
    } else {
      const timeEnd = partBounds(timeParts, timeText, Math.max(...ownTimeIndices))[1];
      const dateStart = partBounds(dateParts, dateText, Math.min(...ownDateIndices))[0];
      const combinedTimeEnd = partBounds(combined, combinedText, timeLast)[1];
      const combinedDateStart = partBounds(combined, combinedText, dateFirst)[0];
      let glue = combinedText.slice(combinedTimeEnd, combinedDateStart);
      const timeTail = timeText.slice(timeEnd), dateLead = dateText.slice(0, dateStart);
      if (glue.startsWith(timeTail)) glue = glue.slice(timeTail.length);
      if (glue.endsWith(dateLead)) glue = glue.slice(0, glue.length - dateLead.length);
      datetimePatterns.push(`{time}${glue}{date}`);
    }
  }
  const regions = displayNames(tag, 'region');
  const languages = displayNames(tag, 'language');
  const dialectDisplayNames = new Intl.DisplayNames([tag], { type: 'language', languageDisplay: 'dialect', fallback: 'code' });
  const languageDialects = LOCALE_TAGS.map(code => nameOf(dialectDisplayNames, code));
  const currencies = displayNames(tag, 'currency');
  const currencySymbols = currencyCodes.map(code => {
    const symbolFmt = new Intl.NumberFormat(tag, { style: 'currency', currency: code, currencyDisplay: 'symbol' });
    const symbol = extract(symbolFmt.formatToParts(0), 'currency');
    return symbol && symbol !== code ? symbol : null;
  });
  const zones = timeZones.map(zone => {
    try {
      return extract(new Intl.DateTimeFormat(tag, { timeZone: zone, timeZoneName: 'longGeneric', year: 'numeric' })
        .formatToParts(new Date(Date.UTC(2024, 0, 15))), 'timeZoneName') || null;
    } catch { return null; }
  });
  const utcName = (() => {
    try {
      return extract(new Intl.DateTimeFormat(tag, { timeZone: 'UTC', timeZoneName: 'long', year: 'numeric' })
        .formatToParts(new Date(Date.UTC(2024, 0, 15))), 'timeZoneName');
    } catch { return 'UTC'; }
  })();
  const gmtPattern = (zone, fallback) => {
    try {
      const name = extract(new Intl.DateTimeFormat(tag, { timeZone: zone, timeZoneName: 'long' })
        .formatToParts(new Date(Date.UTC(2024, 0, 15))), 'timeZoneName');
      return name.replace(/[0-9]{2}:00/, '{hour}:{minute}');
    } catch { return fallback; }
  };
  const gmtPositive = gmtPattern('Etc/GMT-5', 'GMT+{hour}:{minute}');
  const gmtNegative = gmtPattern('Etc/GMT+5', 'GMT-{hour}:{minute}');
  const gmtZero = (() => {
    try { return extract(new Intl.DateTimeFormat(tag, { timeZone: 'Etc/GMT', timeZoneName: 'longOffset' })
      .formatToParts(new Date(Date.UTC(2024, 0, 15))), 'timeZoneName'); }
    catch { return 'GMT+00:00'; }
  })();
  const languageName = nameOf(languages, 'en');
  const regionName = nameOf(regions, 'US');
  const sampleLocaleName = nameOf(languages, 'en-US');
  const fullNamePattern = localePattern(tag);
  const data = {
    decimal: extract(numberParts, 'decimal') || '.',
    grouping: extract(numberParts, 'group') || ',',
    minus: extract(numberParts, 'minusSign') || '-',
    infinity,
    nan,
    percentSign: extract(percentPartsPositive, 'percentSign') || '%',
    minGroupingDigits,
    percentPositive: numberPattern(percentPartsPositive, { percentSign: '{percent}', minusSign: '{minus}' }),
    percentNegative: numberPattern(percentPartsNegative, { percentSign: '{percent}', minusSign: '{minus}' }),
    currencyPositive: numberPattern(currencyPartsPositive, { currency: '{currency}', minusSign: '{minus}' }),
    currencyDecimal: extract(currencyPartsPositive, 'decimal') || extract(numberParts, 'decimal') || '.',
    currencyGrouping: extract(currencyPartsPositive, 'group') || extract(numberParts, 'group') || ',',
    currencyNegative: numberPattern(currencyPartsNegative, { currency: '{currency}', minusSign: '{minus}' }),
    currencySymbols,
    monthsFormatWide,
    monthsFormatAbbreviated,
    monthsStandaloneWide,
    monthsStandaloneAbbreviated,
    weekdaysWide,
    weekdaysAbbreviated,
    firstWeekday,
    am,
    pm,
    flexibleAm,
    flexiblePm,
    datePatterns,
    timePatterns,
    datetimePatterns,
    regions: regionCodes.map(code => nameOf(regions, code)),
    languages: languageCodes.map(code => nameOf(languages, code)),
    languageDialects,
    currencies: currencyCodes.map(code => nameOf(currencies, code)),
    localePattern: fullNamePattern,
    utcName,
    gmtPositive,
    gmtNegative,
    gmtZero,
    zones,
  };
  if (!languageName || !regionName || !sampleLocaleName) throw new Error(`Missing display-name probes for ${tag}`);
  return data;
}
function same(a, b) { return JSON.stringify(a) === JSON.stringify(b); }
function renderDatePatternArray(values) { return `[${values.map(rustString).join(', ')}]`; }
const GROUP_FIELDS = {
  NUMBER: [
    ['decimal', 'decimal', 'char'], ['grouping', 'grouping', 'char'], ['minus', 'minus', 'str'],
    ['infinity', 'infinity', 'str'], ['nan', 'nan', 'str'],
    ['percentSign', 'percent_sign', 'str'], ['minGroupingDigits', 'min_grouping_digits', 'u8'],
    ['currencyDecimal', 'currency_decimal', 'char'], ['currencyGrouping', 'currency_grouping', 'char'],
    ['percentPositive', 'percent_positive', 'str'], ['percentNegative', 'percent_negative', 'str'],
    ['currencyPositive', 'currency_positive', 'str'], ['currencyNegative', 'currency_negative', 'str'],
    ['currencySymbols', 'currency_symbols', 'currency_symbols'],
  ],
  DATE: [
    ['monthsFormatWide', 'months_format_wide', 'month_names'], ['monthsFormatAbbreviated', 'months_format_abbreviated', 'month_names'],
    ['monthsStandaloneWide', 'months_standalone_wide', 'month_names'], ['monthsStandaloneAbbreviated', 'months_standalone_abbreviated', 'month_names'],
    ['weekdaysWide', 'weekdays_wide', 'weekday_names'], ['weekdaysAbbreviated', 'weekdays_abbreviated', 'weekday_names'],
    ['firstWeekday', 'first_weekday', 'u8'],
    ['am', 'am', 'str'], ['pm', 'pm', 'str'], ['datePatterns', 'date_patterns', 'patterns'],
    ['flexibleAm', 'flexible_am', 'str'], ['flexiblePm', 'flexible_pm', 'str'],
    ['timePatterns', 'time_patterns', 'patterns'], ['datetimePatterns', 'datetime_patterns', 'patterns'],
  ],
  NAMES: [
    ['regions', 'regions', 'region_names'], ['languages', 'languages', 'language_names'], ['currencies', 'currencies', 'currency_names'],
    ['languageDialects', 'language_dialects', 'locale_names'],
    ['localePattern', 'locale_pattern', 'str'], ['utcName', 'utc_name', 'str'],
    ['gmtPositive', 'gmt_positive', 'str'], ['gmtNegative', 'gmt_negative', 'str'], ['zones', 'zones', 'zone_names'],
    ['gmtZero', 'gmt_zero', 'str'],
  ],
};
const GROUP_TYPES = { NUMBER: 'NumberData', DATE: 'DateData', NAMES: 'NamesData' };
const ARRAY_TYPES = {
  month_names: 'MonthNames', weekday_names: 'WeekdayNames', region_names: 'RegionNames',
  language_names: 'LanguageNames', currency_names: 'CurrencyNames', currency_symbols: 'CurrencySymbols',
  locale_names: 'LocaleNames', zone_names: 'ZoneNames', patterns: '[&str; 4]',
};
const ARRAY_LENGTHS = {
  month_names: 12, weekday_names: 7, region_names: regionCodes.length,
  language_names: languageCodes.length, currency_names: currencyCodes.length,
  currency_symbols: currencyCodes.length, locale_names: LOCALE_TAGS.length, zone_names: timeZones.length,
};
const PACKED_NAME_KINDS = new Set([
  'region_names', 'language_names', 'currency_names', 'locale_names', 'zone_names',
]);
function packedNameString(values, kind) {
  const names = values.map(value => {
    if (value === null) return '';
    if (typeof value !== 'string') throw new Error(`${kind} contains a non-string name`);
    if (value.includes('|')) throw new Error(`${kind} name contains the packed separator`);
    return value;
  });
  const joined = names.join('|');
  if (Buffer.byteLength(joined) > 0xffff) throw new Error(`${kind} exceeds u16 table offsets`);
  const encoded = names.map(name => rustString(name).slice(1, -1));
  const lines = [];
  let line = '';
  for (let index = 0; index < encoded.length; index++) {
    const piece = encoded[index] + (index + 1 < encoded.length ? '|' : '');
    if (line && line.length + piece.length > 340) {
      lines.push(line);
      line = '';
    }
    line += piece;
  }
  if (line || !lines.length) lines.push(line);
  return `"${lines.join(String.raw`\
    `)}"`;
}
function rustInlineArray(items, render, width = 5) {
  return rustArray(items, render, width).slice(1);
}
function renderArray(kind, values) {
  if (kind === 'patterns') return { value: renderDatePatternArray(values), shared: false };
  const expected = ARRAY_LENGTHS[kind];
  if (values.length !== expected) throw new Error(`${kind} has ${values.length} entries, expected ${expected}`);
  if ((kind === 'month_names' || kind === 'weekday_names')
      && values.some(value => typeof value !== 'string' || value.includes('|'))) {
    throw new Error(`${kind} contains an invalid name or packed separator`);
  }
  if (PACKED_NAME_KINDS.has(kind)) {
    return { value: `Names::new(${packedNameString(values, kind)})`, shared: true };
  }
  if (kind === 'currency_symbols') {
    const pairs = values.flatMap((value, index) => {
      if (value === null) return [];
      if (typeof value !== 'string') throw new Error(`${kind} contains a non-string symbol`);
      if (index > 0xffff) throw new Error(`${kind} index exceeds u16`);
      return [[index, value]];
    });
    const rendered = rustArray(pairs, ([index, symbol]) => `(${index}u16, ${rustString(symbol)})`, 4);
    return { value: `CurrencySymbols::new(${rendered})`, shared: true };
  }
  const rendered = rustInlineArray(values, rustString, 4);
  return { value: `${ARRAY_TYPES[kind]}::new(${rendered})`, shared: false };
}
function renderScalar(kind, value) {
  if (kind === 'char') return rustChar(value, '.');
  if (kind === 'u8') return `${value}u8`;
  return rustString(value);
}
function langFile(lang, baseTag, variants, localeDataByTag) {
  const configs = [{ tag: baseTag, suffix: 'BASE', base: true },
    ...variants.map(([tag, script, region]) => ({ tag, script, region, suffix: tag.replaceAll('-', '_').toUpperCase(), base: false }))];
  const localeValues = configs.map(config => [config, localeDataByTag.get(config.tag)]);
  const baseRecord = localeValues[0][1];
  const output = [
    HEADER.trimEnd(),
    `use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};`,
  ];
  const interned = new Map();
  const arrayCounts = new Map();
  const internArray = (stem, kind, value) => {
    const type = ARRAY_TYPES[kind];
    const key = `${type}:${JSON.stringify(value)}`;
    const existing = interned.get(key);
    if (existing) return existing;
    const count = arrayCounts.get(stem) ?? 0;
    arrayCounts.set(stem, count + 1);
    const name = `${lang.toUpperCase()}_${stem}${count ? `_${count}` : ''}`;
    const rendered = renderArray(kind, value);
    output.push(`#[rustfmt::skip]\n${rendered.shared ? 'static' : 'const'} ${name}: ${type} = ${rendered.value};`);
    const reference = rendered.shared ? `&${name}` : name;
    interned.set(key, reference);
    return reference;
  };
  const groupName = group => `${lang.toUpperCase()}_${group}`;
  const emitGroup = (group, id, record, baseId = null, onlyChangedFrom = null) => {
    const fields = GROUP_FIELDS[group].filter(([field]) => !onlyChangedFrom || !same(record[field], onlyChangedFrom[field]));
    if (onlyChangedFrom && fields.length === 0) return null;
    const entries = fields.map(([field, rustField, kind]) => {
      const value = Object.hasOwn(ARRAY_TYPES, kind)
        ? internArray(`${group}_${rustField.toUpperCase()}`, kind, record[field])
        : renderScalar(kind, record[field]);
      return `    ${rustField}: ${value},`;
    });
    const tail = baseId ? `\n    ..${baseId}` : '';
    output.push(`#[rustfmt::skip]\nconst ${id}: ${GROUP_TYPES[group]} = ${GROUP_TYPES[group]} {\n${entries.join('\n')}${tail}\n};`);
    return id;
  };
  const baseIds = {};
  for (const group of ['NUMBER', 'DATE', 'NAMES']) baseIds[group] = emitGroup(group, groupName(group), baseRecord);
  const baseId = groupName('BASE');
  output.push(`#[rustfmt::skip]\nconst ${baseId}: LocaleData = LocaleData { number: ${baseIds.NUMBER}, date: ${baseIds.DATE}, names: ${baseIds.NAMES} };`);
  output.push(`#[rustfmt::skip]\npub(super) static ${lang.toUpperCase()}: LocaleData = ${baseId};`);
  for (const [config, record] of localeValues.slice(1)) {
    const overrides = [];
    for (const group of ['NUMBER', 'DATE', 'NAMES']) {
      const id = groupName(`${config.suffix}_${group}`);
      const emitted = emitGroup(group, id, record, baseIds[group], baseRecord);
      if (emitted) overrides.push(`${group === 'NUMBER' ? 'number' : group === 'DATE' ? 'date' : 'names'}: ${id}`);
    }
    const fallback = overrides.length === 3 ? '' : `, ..${baseId}`;
    output.push(overrides.length
      ? `#[rustfmt::skip]\npub(super) static ${config.suffix}: LocaleData = LocaleData { ${overrides.join(', ')}${fallback} };`
      : `#[rustfmt::skip]\npub(super) static ${config.suffix}: LocaleData = ${baseId};`);
  }
  return output.join('\n\n') + '\n';
}
function genCodes() {
  const inlineArray = items => `&[${items.map(rustString).join(', ')}]`;
  const fixedCodes = (items, width) => {
    if (items.some(code => code.length !== width)) throw new Error(`expected ${width}-character codes`);
    return `FixedCodes::new(${rustString(items.join(''))})`;
  };
  const countryZoneRows = [];
  for (let index = 0; index < countryZones.length; index += 2) {
    const entries = countryZones.slice(index, index + 2).map(([region, zones]) =>
      `(${rustString(region)}, ${inlineArray(zones)})`);
    countryZoneRows.push(`    ${entries.join(', ')},`);
  }
  const code = [HEADER.trimEnd(), 'use super::{FixedCodes, Names};',
    '#[rustfmt::skip]', `pub(super) const REGION_COUNT: usize = ${regionCodes.length};`,
    '#[rustfmt::skip]', `pub(super) const REGION_CODES: FixedCodes<${regionCodes.length}, 2> = ${fixedCodes(regionCodes, 2)};`,
    '#[rustfmt::skip]', `pub(super) const LANGUAGE_COUNT: usize = ${languageCodes.length};`,
    '#[rustfmt::skip]', `pub(super) const LANGUAGE_CODES: FixedCodes<${languageCodes.length}, 2> = ${fixedCodes(languageCodes, 2)};`,
    '#[rustfmt::skip]', `pub(super) const LOCALE_TAG_COUNT: usize = ${LOCALE_TAGS.length};`,
    '#[rustfmt::skip]', `pub(super) const LOCALE_TAGS: Names<${LOCALE_TAGS.length}> = Names::new(${packedNameString(LOCALE_TAGS, 'locale tags')});`,
    '#[rustfmt::skip]', `pub(super) const CURRENCY_COUNT: usize = ${currencyCodes.length};`,
    '#[rustfmt::skip]', `pub(super) const CURRENCY_CODES: FixedCodes<${currencyCodes.length}, 3> = ${fixedCodes(currencyCodes, 3)};`,
    '#[rustfmt::skip]', 'pub(super) const CURRENCY_FRACTION_DIGITS: &[u8] = ', rustArray(currencyDigits, value => `${value}u8`, 12), ';',
    '#[rustfmt::skip]', `pub(super) const TIME_ZONE_COUNT: usize = ${timeZones.length};`,
    '#[rustfmt::skip]', `pub(super) const TIME_ZONE_IDS: Names<${timeZones.length}> = Names::new(${packedNameString(timeZones, 'time zone IDs')});`,
    '#[rustfmt::skip]', 'pub(super) const TIME_ZONE_ID_LIST: &[&str] = ', rustArray(timeZones, rustString, 8), ';',
    '#[rustfmt::skip]', 'pub(super) const COUNTRY_TIME_ZONES: &[(&str, &[&str])] = &[',
    ...countryZoneRows,
    '];', ''].join('\n');
  writeFileSync(join(ROOT, 'src/locales/codes.rs'), code);
}
function genRegistry() {
  const orderedLanguages = [...LANGS].sort(([left], [right]) => left < right ? -1 : left > right ? 1 : 0);
  const gated = (language, item) => `${language === 'en' ? '' : `#[cfg(feature = "lang-${language}")]\n`}    ${item},`;
  const modules = orderedLanguages.map(([language]) => [
    ...(language === 'en' ? [] : [`#[cfg(feature = "lang-${language}")]`]),
    `#[path = "${language}.rs"]`,
    `mod ${language};`,
  ].join('\n')).join('\n\n') + '\n';
  const languages = orderedLanguages.map(([language]) =>
    gated(language, `(${rustString(language)}, &${language}::${language.toUpperCase()})`));
  const variants = [];
  for (const [language, , languageVariants] of orderedLanguages.map(([code, tag, vars]) => [code, tag, vars])) {
    for (const [tag, script, region] of languageVariants) {
      const suffix = tag.replaceAll('-', '_').toUpperCase();
      const scriptValue = script === null ? 'None' : `Some(${rustString(script)})`;
      const regionValue = region === null ? 'None' : `Some(${rustString(region)})`;
      variants.push(gated(language, `(${rustString(language)}, ${scriptValue}, ${regionValue}, &${language}::${suffix})`));
    }
  }
  const registry = [
    'pub(super) const LANGUAGES: &[(&str, &LocaleData)] = &[',
    ...languages,
    '];',
    'pub(super) const VARIANTS: &[(&str, Option<&str>, Option<&str>, &LocaleData)] = &[',
    ...variants,
    '];',
    '',
  ].join('\n');
  writeFileSync(join(ROOT, 'src/locales/generated_modules.rs'), modules);
  writeFileSync(join(ROOT, 'src/locales/generated_registry.rs'), registry);
}
function renderClDRFixtures() {
  const rows = [];
  const date = '2006-01-04T01:05:07Z';
  for (const [language, baseTag, variants] of LANGS) {
    const tags = [...new Set([baseTag, ...variants.map(([tag]) => tag)])];
    for (const localeTag of tags) {
      const fmtDate = dateOptions(localeTag, { timeZone: 'UTC' });
      const add = (template, expected) => rows.push(`${localeTag}\t${template}\t${expected}`);
      add('{{ 1234567.89|format_number }}', new Intl.NumberFormat(localeTag).format(1234567.89));
      add('{{ 9007199254740993|format_number }}', new Intl.NumberFormat(localeTag).format(9007199254740993n));
      add('{{ 1234|format_number }}', new Intl.NumberFormat(localeTag).format(1234));
      add("{{ '-12345.6'|format_number }}", new Intl.NumberFormat(localeTag).format(-12345.6));
      add("{{ 0.254|format_number({}, 'percent') }}", new Intl.NumberFormat(localeTag, { style: 'percent' }).format(0.254));
      for (const currency of ['EUR', 'USD', 'JPY']) {
        add(`{{ 1234.56|format_currency('${currency}') }}`, new Intl.NumberFormat(localeTag, { style: 'currency', currency }).format(1234.56));
      }
      for (const style of ['short', 'medium', 'long', 'full']) {
        add(`{{ '${date}'|format_date('${style}', '', 'UTC') }}`, fmtDateFormat(localeTag, { dateStyle: style }, new Date(date)));
      }
      for (const style of ['short', 'medium', 'long', 'full']) {
        // Node ICU uses ASCII before en-US AM/PM; omit these incompatible oracle rows.
        if (localeTag !== 'en-US') {
          add(`{{ '${date}'|format_time('${style}', '', 'UTC') }}`, fmtDateFormat(localeTag, { timeStyle: style }, new Date(date)));
        }
      }
      for (const style of ['medium', 'full']) {
        // The corresponding en-US date-time rows have the same separator mismatch.
        if (localeTag !== 'en-US') {
          add(`{{ '${date}'|format_datetime('${style}', '${style}', '', 'UTC') }}`, fmtDateFormat(localeTag, { dateStyle: style, timeStyle: style }, new Date(date)));
        }
      }
      add("{{ 'DE'|country_name }}", nameOf(displayNames(localeTag, 'region'), 'DE'));
      add("{{ 'de'|language_name }}", nameOf(displayNames(localeTag, 'language'), 'de'));
      add("{{ 'EUR'|currency_name }}", nameOf(displayNames(localeTag, 'currency'), 'EUR'));
      add("{{ 'en-US'|locale_name }}", nameOf(new Intl.DisplayNames([localeTag], { type: 'language', languageDisplay: 'standard', fallback: 'code' }), 'en-US'));
    }
  }
  return `# Generated from ICU ${process.versions.icu} (CLDR ${CLDR}); do not edit. Oracle exclusion: en-US time and date-time day-period rows use a different space in Node ICU.\n` + rows.join('\n') + '\n';
}
function fmtDateFormat(locale, options, date) {
  return new Intl.DateTimeFormat(locale, { ...options, timeZone: 'UTC' }).format(date);
}
function upstreamFixtures() {
  const fixtureRoot = resolve(ROOT, '../../vendor/twig/extra/intl-extra/Tests/Fixtures');
  // Only the twig-rs repository carries the upstream fixtures (submodule `vendor/twig`); the
  // published crate does not, and keeps the `tests/upstream.tsv` it was packaged with.
  if (!existsSync(fixtureRoot)) return null;
  const supported = new Set([
    'format_number', 'format_currency', 'format_datetime', 'format_date', 'format_time',
    'country_name', 'language_name', 'currency_name', 'currency_symbol', 'locale_name',
    'timezone_name', 'country_timezones',
  ]);
  const files = readdirSync(fixtureRoot).filter(file => file.endsWith('.test')).sort();
  const rows = [];
  for (const file of files) {
    const icuMajor = Number(process.versions.icu.split('.')[0]);
    if (file === 'format_date.test' && icuMajor >= 72) continue;
    if (file === 'format_date_ICU72.test' && icuMajor < 72) continue;
    if (file === 'format_date_php8.test' && icuMajor >= 72) continue;
    if (file === 'format_date_php8_ICU72.test' && icuMajor < 72) continue;
    const text = readFileSync(join(fixtureRoot, file), 'utf8');
    const template = text.split('--TEMPLATE--\n')[1]?.split('\n--DATA--')[0];
    const expected = text.split('--EXPECT--\n')[1]?.split('\n--')[0];
    if (template === undefined || expected === undefined) continue;
    const sources = template.replace(/\r/g, '').split('\n');
    const outputs = expected.replace(/\r/g, '').split('\n');
    for (let i = 0; i < sources.length; i++) {
      const source = sources[i].trim();
      const match = source.match(/^\{\{\s*(.*?)\s*\}\}$/);
      if (!match) continue;
      const expression = match[1];
      const operations = [...expression.matchAll(/\|\s*([a-zA-Z_][\w]*)|\b([a-zA-Z_][\w]*)\s*\(/g)]
        .map(row => row[1] ?? row[2]).filter(name => supported.has(name));
      if (operations.length !== 1) continue;
      const operation = operations[0];
      if (!supported.has(operation)) continue;
      if (/spellout|format_percent_number|format_spellout_number|format_duration_number|country_names\(|locale_names\(|currency_names\(|language_names\(|timezone_names\(|script_names\(|collate\(|relative_(?:short|medium|long|full)/i.test(expression)) continue;
      const output = outputs[i] ?? '';
      const templateStartLine = text.slice(0, text.indexOf('--TEMPLATE--\n')).split('\n').length + 1;
      rows.push(`${file}:${templateStartLine + i}\ten\t${source}\t${output}`);
    }
  }
  return `# Generated from upstream Twig intl-extra fixtures; unsupported filters, styles and arguments omitted.\n${rows.join('\n')}\n`;
}

mkdirSync(join(ROOT, 'src/locales'), { recursive: true });
mkdirSync(join(ROOT, 'tests'), { recursive: true });
const localeDataByTag = new Map(LOCALE_TAGS.map(tag => [tag, localeData(tag)]));
genCodes();
genRegistry();
for (const [lang, tag, variants] of LANGS) {
  writeFileSync(join(ROOT, `src/locales/${lang}.rs`), langFile(lang, tag, variants, localeDataByTag));
}
writeFileSync(join(ROOT, 'tests/cldr.tsv'), renderClDRFixtures());
const upstream = upstreamFixtures();
if (upstream === null) console.log('Kept tests/upstream.tsv: the upstream fixtures (vendor/twig) are not present.');
else writeFileSync(join(ROOT, 'tests/upstream.tsv'), upstream);
console.log(`Generated ${LANGS.length} languages from CLDR ${CLDR}: ${regionCodes.length} regions, ${languageCodes.length} languages, ${currencyCodes.length} currencies, ${timeZones.length} zones`);
