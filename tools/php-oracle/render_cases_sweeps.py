"""Edge-case sweeps for conformance/golden/render-m5.golden: format/sprintf, round, json_encode,
number_format, title/capitalize, striptags, url_encode, slice/sort, cycle, dates, random and
charset conversion. Expected output comes from the PHP oracle only."""

CASES = []


def c(tpl, data=None, extra=None, config=None, setup=None):
    CASES.append({"tpl": tpl, "data": data or {}, "extra": extra or {}, "config": config or {}, "setup": setup or {}})


# --- format (sprintf) -------------------------------------------------------------------------
FORMATS = [
    "%s", "%d", "%5d|%-5d|%05d", "%+d|%+d", "%x|%X|%o|%b|%c", "%e|%E", "%f|%F|%.2f|%10.3f|%-10.1f|", "%g|%G", "%u",
    "%'*10s|%'010d", "%1$s %2$s %1$s", "%%", "%5.1s|", "%10s|%-10s|", "%s %s", "%.3e", "%5s", "%-5s|", "%05.1f", "%s%%",
    "%'.10d|%+05d", "%.0f", "%.10f", "%2$s", "%1$s", "%z",
]
ARGS = [["abc", 12], [3.14159, -42], [255, 1], [-7, 7], ["héllo", 5], [1e10, 0.000123], [True, None], [0, 0]]
for f in FORMATS:
    for a in ARGS[:4]:
        c("{{ f|format(a, b) }}", {"f": f, "a": a[0], "b": a[1]})
for a in ARGS[4:]:
    c("{{ '%s|%d|%5.2f|%x'|format(a, b, a, b) }}", {"a": a[0], "b": a[1]})
c("{{ '%s %s'|format('a') }}")
c("{{ '%d items'|format(3.99) }}|{{ '%d'|format('12abc') }}|{{ '%d'|format('abc') }}|{{ '%s'|format(null) }}|{{ '%s'|format(true) }}|{{ '%s'|format(false) }}")
c("{{ '%.2f'|format('1.005') }}|{{ '%5.1f'|format(-0.05) }}|{{ '%e'|format(0) }}|{{ '%s'|format(1.0) }}|{{ '%s'|format(0.1 + 0.2) }}")
c("{{ '%1$s %3$s'|format('a', 'b') }}")
c("{{ '%0$s'|format('a') }}")
c("{{ '%c%c'|format(228, 8364) }}|{{ '%5c|'|format(65) }}")
c("{{ '%s'|format(1e100) }}|{{ '%d'|format(1e100) }}|{{ '%d'|format(-1.5) }}|{{ '%u'|format(-1) }}|{{ '%b'|format(-1) }}")
c("{{ '%08.3f'|format(-3.14159) }}|{{ '%+.1f'|format(2.25) }}|{{ '%+.1f'|format(2.35) }}|{{ '%.1f'|format(0.05) }}|{{ '%.0f'|format(0.5) }}|{{ '%.0f'|format(1.5) }}|{{ '%.0f'|format(2.5) }}")

# --- round, number_format ---------------------------------------------------------------------
NUMS = [0, 1, -1, 1.5, 2.5, -1.5, -2.5, 3.14159, -3.14159, 1234.5678, -1234.5678, 0.5, 0.05, 0.005, 1.005, 2.675, 1e15, 1e-7,
        123456789.987654321, "12.5", "abc", None, True, 99.995, 0.285, 1.955, 5.055]
for n in NUMS:
    c("{{ n|round }}|{{ n|round(1) }}|{{ n|round(2) }}|{{ n|round(-1) }}|{{ n|round(0, 'ceil') }}|{{ n|round(1, 'floor') }}|{{ n|round(1, 'common') }}", {"n": n})
    c("{{ n|number_format }}|{{ n|number_format(2) }}|{{ n|number_format(1, ',', '.') }}|{{ n|number_format(3, '', '') }}|{{ n|number_format(0, '.', ' ') }}", {"n": n})
c("{{ 5|round(1, 'bad') }}")
c("{{ 5.55|round(1, method='ceil') }}|{{ 5.55|round(precision=1, method='floor') }}")
c("{{ 1234.5678|number_format(2, ',', '.') }}|{{ 1234.5678|number_format(decimal_point=',', thousand_sep=' ') }}|{{ 1234.5678|number_format(2, '', '') }}|{{ 1234.5678|number_format(2, 'dec', 'th') }}")
c("{{ n|number_format }}|{{ n|number_format(2) }}|{{ n|number_format(3, '#', '_') }}", {"n": 1234567.891}, setup={"number_format": [1, ",", "."]})
c("{{ n|number_format }}", {"n": -0.4}, setup={"number_format": [0, ".", ","]})
c("{{ n|number_format(-1) }}|{{ n|number_format(15) }}", {"n": 1234.5})
c("{{ n|number_format }}", {"n": [1]})
c("{{ n|round }}", {"n": [1]})
c("{{ n|number_format(2) }}|{{ n|round(1) }}", {"n": "1e3"})
c("{{ n|abs }}|{{ n|abs|round }}", {"n": -0.0})

# --- json_encode ------------------------------------------------------------------------------
JV = [None, True, 1, 1.5, 1.0, "é<>&'\"/", ["a", "b"], {"a": 1, "b": [1, 2, {"c": None}]}, [], {}, "  ", "日本語😀", [1, [2, [3]]], 0.1, -0.0, 1e100]
for v in JV:
    c("{{ v|json_encode }}|{{ v|json_encode(128) }}|{{ v|json_encode(64) }}|{{ v|json_encode(256) }}", {"v": v})
    c("{{ v|json_encode(15) }}|{{ v|json_encode(32) }}|{{ v|json_encode(1024) }}|{{ v|json_encode(2048) }}", {"v": v})
c("{{ 'a\\u00e9'|json_encode(unused) }}", {"unused": 0})
c("{{ v|json_encode(128 + 64 + 256) }}", {"v": {"u": "é/<", "list": [1, 2]}})
c("{{ v|json_encode(constant('JSON_PRETTY_PRINT')) }}|{{ v|json_encode(constant('JSON_UNESCAPED_UNICODE') b-or constant('JSON_UNESCAPED_SLASHES')) }}", {"v": {"u": "é/<", "list": [1, 2], "e": [], "o": {}}})
c("{{ v|json_encode(options=128) }}", {"v": "é"})
c("{{ [1, 2]|json_encode(depth=1) }}")

# --- title / capitalize / upper / lower (multilingual) ----------------------------------------
WORDS = ["hello world", "HELLO WORLD", "hELLO wORLD", "élan vital", "ÉLAN VITAL", "straße", "ǆemal ǅ", "o'neil mc-donald", "a1b c2d",
         "  spaced   out  ", "", "x", "ß", "ŉ", "ΑΣ ΟΔΟΣ", "ǉubav", "1st 2nd", "foo_bar baz-qux", "i̇stanbul İSTANBUL", "日本語 text", "😀 emoji", "a\tb\nc", "ﬁne ﬂow", "ǰ", "ΐ"]
for w in WORDS:
    c("{{ w|title }}|{{ w|capitalize }}|{{ w|upper }}|{{ w|lower }}|{{ w|length }}", {"w": w})
c("{{ 12|title }}|{{ 1.5|capitalize }}|{{ null|upper }}|{{ true|lower }}")
c("{{ w|title }}", {"w": ["a"]})

# --- striptags, url_encode, nl2br, spaceless, trim, replace, split, join, reverse -------------
for s in ["<b>bold</b> text", "<p>a</p><p>b</p>", "a < b > c", "<a href='x'>l</a>", "<!-- c -->x", "<?php echo 1; ?>y", "<br/>z", "a<b", "<script>x</script>t", "&lt;b&gt;", "<<b>>", "", "<b", "<style>s</style>", "<a title='>'>q</a>", "x<![CDATA[y]]>z"]:
    c("{{ s|striptags }}|{{ s|striptags('<b><i>') }}|{{ s|striptags('<p>')|length }}", {"s": s})
c("{{ s|striptags(['b', 'i']) }}", {"s": "<b>x</b><i>y</i><u>z</u>"})
c("{{ s|striptags(allowable_tags='<u>') }}", {"s": "<b>x</b><u>z</u>"})
for s in ["a b", "é€😀", "a+b&c=d/e?f#g", "~-._", "100%", "", "日本", "a b"]:
    c("{{ s|url_encode }}", {"s": s})
c("{{ {'a': 1, 'b c': 'd e', 'n': [1, 2], 'e': ''}|url_encode }}|{{ {}|url_encode }}|{{ {'a': null, 'b': true, 'c': false, 'f': 1.5}|url_encode }}")
c("{{ 5|url_encode }}|{{ null|url_encode }}|{{ true|url_encode }}")
c("{{ s|nl2br }}|{{ s|nl2br|raw }}", {"s": "a\nb\r\nc\rd<"})
c("{{ s|spaceless }}", {"s": "<div>  <b> x </b>\n\n <i>y</i>  </div>"})
c("{{ s|trim }}|{{ s|trim('x') }}|{{ s|trim('xy', 'left') }}|{{ s|trim('xy', 'right') }}|{{ s|trim(side='both') }}", {"s": "  xxhixx  "})
c("{{ s|trim('a-c') }}|{{ s|trim('..') }}", {"s": "abcHIcba"})
c("{{ s|trim('x', 'bad') }}", {"s": "x"})
c("{{ s|replace({'a': 'b', 'b': 'c', '': 'z'}) }}|{{ s|replace({'ab': 'X', 'a': 'Y'}) }}", {"s": "abab"})
c("{{ s|replace({}) }}|{{ s|replace(r) }}", {"s": "abc", "r": {"b": 1, "c": None}})
c("{{ s|split(',')|json_encode }}|{{ s|split(',', 2)|json_encode }}|{{ s|split(',', -1)|json_encode }}|{{ s|split('')|json_encode }}|{{ s|split('', 3)|json_encode }}|{{ ''|split(',')|json_encode }}|{{ ''|split('')|json_encode }}", {"s": "a,b,c,d"})
c("{{ 'éa日'|split('')|json_encode }}|{{ 'éa日'|split('', 2)|json_encode }}|{{ 'ab'|split('', 5)|json_encode }}|{{ 'ab'|split('', 0)|json_encode }}")
c("{{ a|join }}|{{ a|join(', ') }}|{{ a|join(', ', ' and ') }}|{{ [1]|join(',', ' and ') }}|{{ []|join(',', 'x') }}|{{ [1, 2]|join(',', 'and') }}", {"a": ["x", 1, 2.5, True, None, "é"]})
c("{{ {'a': 1, 'b': 2}|join('-') }}|{{ 'abc'|reverse }}|{{ 'éa日'|reverse }}|{{ [1, 2, 3]|reverse|join }}|{{ {'a': 1, 5: 2, 'c': 3}|reverse|json_encode }}|{{ {'a': 1, 5: 2}|reverse(true)|json_encode }}|{{ [1, 2]|reverse(true)|json_encode }}")
c("{{ 12|reverse }}|{{ 1.5|reverse }}")

# --- slice, sort, cycle, batch, column, merge, keys, first/last, length ------------------------
for spec in ["1", "1, 2", "-2", "-2, 1", "0, 0", "5", "1, -1", "-10, 2", "2, 10", "0, null", "-1, -1", "10, 1"]:
    c("{{ a|slice(%s)|json_encode }}|{{ s|slice(%s) }}|{{ a|slice(%s, preserve_keys=true)|json_encode }}" % (spec.replace("null", "null"), spec, spec.split(",")[0] + ", " + (spec.split(",")[1].strip() if "," in spec else "null")),
      {"a": ["a", "b", "c", "d"], "s": "héllo"})
c("{{ a|slice(1, 2)|json_encode }}|{{ a|slice(1, 2, true)|json_encode }}|{{ a[1:2]|json_encode }}|{{ a[:2]|json_encode }}|{{ a[-2:]|json_encode }}|{{ s[1:3] }}|{{ s[:-1] }}", {"a": {"x": 1, "y": 2, "3": 3, "z": 4}, "s": "héllo"})
c("{{ 12345|slice(1, 2) }}|{{ null|slice(1) }}|{{ 1.5|slice(0, 2) }}")
c("{{ a|sort|json_encode }}|{{ a|sort((x, y) => y <=> x)|json_encode }}|{{ m|sort|json_encode }}|{{ s|sort|json_encode }}",
  {"a": [3, 1, 2, 10, "9", "a", "B", 1.5, True], "m": {"b": 2, "a": 3, "c": 1}, "s": ["é", "e", "z", "Z", "10", "9"]})
c("{{ a|sort|json_encode }}", {"a": [[2, 1], [1, 2], [1, 1]]})
c("{{ a|sort|json_encode }}", {"a": ["b", None, "a", False, 0]})
c("{{ 5|sort }}")
c("{{ a|sort((x, y) => x.n <=> y.n)|json_encode }}", {"a": [{"n": 2}, {"n": 1}, {"n": 3}]})
c("{{ cycle(['a', 'b', 'c'], i) }}|{{ cycle(['a'], 5) }}", {"i": 7})
c("{{ cycle([], 1) }}")
c("{{ cycle('abc', 1) }}")
c("{% for i in 0..4 %}{{ cycle(['odd', 'even'], i) }} {% endfor %}")
c("{{ a|batch(2)|json_encode }}|{{ a|batch(2, 'x')|json_encode }}|{{ a|batch(10, 'x')|json_encode }}|{{ a|batch(2, 'x', true)|json_encode }}|{{ a|batch(3)|length }}|{{ []|batch(2)|json_encode }}", {"a": [1, 2, 3, 4, 5]})
c("{{ a|batch(0)|json_encode }}", {"a": [1, 2]})
c("{{ a|batch(-1)|json_encode }}", {"a": [1, 2]})
c("{{ a|column('x')|json_encode }}|{{ a|column('x', 'id')|json_encode }}|{{ a|column(null, 'id')|json_encode }}|{{ a|column('nope')|json_encode }}",
  {"a": [{"id": 1, "x": "a"}, {"id": 2, "x": "b"}, {"id": 3}]})
c("{{ a|merge(b)|json_encode }}|{{ b|merge(a)|json_encode }}|{{ a|merge([9])|json_encode }}|{{ {'k': 1}|merge({'k': 2, 3: 4})|json_encode }}", {"a": [1, 2], "b": {"x": 1, "5": 2}})
c("{{ 1|merge([1]) }}")
c("{{ a|keys|json_encode }}|{{ a|first }}|{{ a|last }}|{{ s|first }}|{{ s|last }}|{{ []|first|json_encode }}|{{ ''|last|json_encode }}|{{ 'é日'|first }}|{{ 'é日'|last }}", {"a": {"x": 1, "y": 2}, "s": "héllo"})
c("{{ 12345|first }}|{{ 12345|last }}|{{ 12345|length }}|{{ null|length }}|{{ 1.5|length }}|{{ 'é日'|length }}|{{ {'a': 1}|length }}")
c("{{ [1, 2, 3, 4]|filter(v => v > 2)|json_encode }}|{{ [1, 2]|map(v => v * 2)|json_encode }}|{{ [1, 2, 3]|reduce((c, v) => c + v, 10) }}|{{ [1, 2, 3]|find(v => v > 1) }}|{{ [1, 2]|map((v, k) => k ~ v)|json_encode }}")
c("{{ [3, 1]|min }}|{{ [3, 1]|max }}|{{ min(2, 1, 3) }}|{{ max([1, 5], 2) }}|{{ min('b', 'a') }}|{{ max([]) }}")
c("{{ min() }}")
c("{{ range(1, 10, 3)|json_encode }}|{{ range('a', 'e')|json_encode }}|{{ range(5, 1, 2)|json_encode }}|{{ range(0, 1, 0.5)|json_encode }}|{{ range(3, 1)|json_encode }}")
c("{{ range(1, 3, 0)|json_encode }}")
c("{{ range(1, 3, -1)|json_encode }}")
c("{{ ('a'..'c')|join }}")
c("{{ 'a-b_c d'|capitalize|title }}|{{ 'ABC'|lower|capitalize }}")
c("{{ 'x'|default('d') }}|{{ ''|default('d') }}|{{ 0|default('d') }}|{{ []|default('d') }}|{{ null|default }}|{{ false|default('d') }}|{{ '0'|default('d') }}")
c("{{ [1, 2]|data_uri }}")
c("{{ 'abc'|raw|length }}|{{ ['a', 'b']|length }}|{{ 'a'|plus }}")

# --- dates ------------------------------------------------------------------------------------
TS = [0, 1, 86400, 951782400, 1109635200, 1700000000, -1, -86400 * 365, 253402300799, 1709164800, 1711846800, 1730000000]
for t in TS:
    c("{{ t|date('Y-m-d H:i:s') }}|{{ t|date('D, d M Y') }}|{{ t|date('N jS z t L o W') }}|{{ t|date('l F n y a A g G h H') }}|{{ t|date('U e T P O p Z c r') }}", {"t": t})
    c("{{ t|date('Y-m-d H:i T', 'Europe/Paris') }}|{{ t|date('Y-m-d H:i T I', 'America/New_York') }}|{{ t|date('c', 'Asia/Kolkata') }}|{{ t|date('c', 'Australia/Lord_Howe') }}|{{ t|date('r', '+05:30') }}", {"t": t})
for s in ["2024-02-29", "2024-02-29 13:45:10", "2024-02-29T13:45:10+02:00", "2024-02-29 13:45:10 UTC", "2024-02-29 13:45 Europe/Berlin", "@86400", "@-1.5", "10/04/2010", "4 October 2010", "October 4, 2010 3pm",
          "2010-10-04 1pm", "20101004", "20101004T101010", "2010-W40-1", "2024-01-31 +1 month", "2024-03-31 -1 month", "2024-02-29 +1 year", "2024-01-01 last day of next month",
          "2024-01-01 first day of next month midnight", "2024-05-15 monday", "2024-05-15 next friday", "2024-05-15 last monday", "2024-05-15 this sunday", "2024-05-15 +2 weeks 3 days", "2024-05-15 3 days ago",
          "2024-05-15 12:00 +1 hour 30 minutes", "2024-05-15 saturday this week", "2024-03-10 02:30 America/New_York", "2024-11-03 01:30 America/New_York", "2024-03-31 02:30 Europe/Berlin", "2024-13-01", "garbage", "2024-02-30", "2024-00-10", "0000-00-00", "first monday of next month", "last day of february 2024", "2024-05-15 00:00:00.5",
          "Sat, 30 Jun 2012 12:00:00 +0200", "2012-06-30 12:00:00 EST", "12/25/99", "25.12.1999", "1999/12/25", "dec 25 1999", "2024-06-15 12:00 PDT", "2024-06-15 12:00 +0530"]:
    c("{{ s|date('Y-m-d H:i:s T e') }}|{{ s|date('c', 'Asia/Tokyo') }}", {"s": s})
    c("{{ s|date_modify('+1 day')|date('c') }}|{{ s|date_modify('last day of this month')|date('Y-m-d') }}", {"s": s})
c("{{ 'now'|date('Y') > 2000 ? 'ok' : 'bad' }}|{{ date()|date('Y') > 2000 ? 'ok' : 'bad' }}|{{ date('now')|date('Y') > 2000 ? 'ok' : 'bad' }}|{{ null|date('Y') > 2000 ? 'ok' : 'bad' }}")
c("{{ date(d)|date('c') }}|{{ date(d, 'Asia/Tokyo')|date('c') }}|{{ date(d, false)|date('c') }}|{{ date(d, 'UTC')|date('c', false) }}|{{ date(d, 'America/Chicago')|date('c', false) }}", {"d": "2024-06-15 12:00:00"})
c("{{ d|date('c') }}|{{ d|date('c', false) }}|{{ d|date('c', 'Asia/Tokyo') }}", {"d": "2024-06-15 12:00:00"}, setup={"timezone": "America/Los_Angeles"})
c("{{ d|date }}|{{ d|date('c') }}|{{ d|date(null, 'Asia/Tokyo') }}", {"d": "2024-06-15 12:00:00"}, setup={"date_format": ["d/m/Y H:i", "%d days"]})
c("{{ d|date }}|{{ d|date('c') }}", {"d": "2024-06-15 12:00:00"}, setup={"default_timezone": "Asia/Tokyo"})
c("{{ d|date('c') }}|{{ d|date('c', false) }}", {"d": "2024-06-15 12:00:00"}, setup={"default_timezone": "Asia/Tokyo", "timezone": "Europe/Paris"})
c("{{ d|date('Y-m-d', 'Nope/Zone') }}", {"d": 0})
c("{{ d|date('Y-m-d', 'EST') }}|{{ d|date('Y-m-d T e', 'CEST') }}|{{ d|date('e T P', '-03:30') }}|{{ d|date('e', 'utc') }}|{{ d|date('e', 'europe/paris') }}", {"d": 1700000000})
c("{{ d|date('Y') }}", {"d": [1]})
c("{{ d|date('Y') }}", {"d": True})
c("{{ d|date('Y-m-d') }}", {"d": "1700000000"})
c("{{ d|date('Y-m-d') }}", {"d": "1e3"})
c("{{ d|date('\\\\Y\\\\m\\\\d \\\\\\\\ Y \\\\') }}", {"d": 0})
c("{{ d|date('B u v S X x') }}", {"d": 1700000000})
c("{{ d|date('') }}|{{ d|date(' ') }}", {"d": 0})
c("{{ (d1|date('U') - d2|date('U'))|abs }}|{{ d1 < d2 ? 'lt' : 'ge' }}|{{ d1 == d2 ? 'eq' : 'ne' }}|{{ d1 > d2 ? 'gt' : 'le' }}", {"d1": "2024-01-01", "d2": "2024-01-02"})
c("{{ (date('2024-01-01') <=> date('2024-01-01')) }}|{{ date('2024-01-01') == date('2024-01-01 00:00 UTC') ? 'same' : 'diff' }}|{{ date('2024-01-01 Europe/Paris') == date('2023-12-31 23:00 UTC') ? 'same' : 'diff' }}")
c("{{ date('2024-01-01')|date('Y') + 1 }}|{{ date('2024-01-01').format('Y') }}|{{ date('2024-01-01').timestamp }}|{{ date('2024-01-01').timezone.name }}|{{ date('2024-01-01', 'Asia/Tokyo').timezone.name }}|{{ date('2024-01-01', 'Asia/Tokyo').offset }}")
c("{{ date('2024-01-01').getTimestamp() }}|{{ date('2024-01-01').getTimezone().getName() }}|{{ date('2024-01-01', '+02:00').getOffset() }}|{{ date('2024-01-01').format('D') }}")
c("{{ date('2024-01-01').modify('+1 day').format('Y-m-d') }}|{{ date('2024-01-01').setTimezone('Asia/Tokyo').format('c') }}")
c("{{ (date('2024-03-01').diff(date('2024-01-01'))).days }}|{{ date('2024-03-01').diff(date('2024-01-01')).format('%R%a days %m months %d d %h:%i:%s') }}|{{ date('2024-01-01').diff(date('2024-03-01')).invert }}")
c("{{ date('2024-01-31').diff(date('2025-03-01')).format('%y %m %d %a %R %%') }}|{{ date('2024-01-01 10:00').diff(date('2024-01-01 09:30')).format('%H:%I:%S %h %i %s %f %F') }}")
c("{{ i.days }}|{{ i.format('%a') }}", {"i": None})
c("{{ (date('2024-01-01')|date_modify('+0 day')) == date('2024-01-01') ? 'eq' : 'ne' }}")
c("{{ 'garbage'|date_modify('+1 day') }}")
c("{{ 0|date_modify('garbage') }}")
c("{{ 0|date_modify('+1 week')|date('Y-m-d') }}|{{ 0|date_modify('next month')|date('Y-m-d') }}|{{ 0|date_modify('-1 sec')|date('c') }}|{{ 0|date_modify('+90 min')|date('H:i') }}|{{ 0|date_modify('midnight +1 day')|date('c') }}")
c("{{ 0|date_modify('last day of february')|date('Y-m-d') }}|{{ 0|date_modify('first day of january next year')|date('Y-m-d') }}|{{ 0|date_modify('monday next week')|date('Y-m-d') }}")
c("{% set d = date('2024-05-15') %}{% for i in 0..2 %}{{ d|date_modify('+' ~ i ~ ' day')|date('D') }} {% endfor %}")

# --- random / shuffle (seeded through mt_srand) -----------------------------------------------
for seed in [0, 1, 42, 12345, 2147483647]:
    c("{{ random() }}|{{ random(10) }}|{{ random(100) }}|{{ random(1, 6) }}|{{ random(-5, 5) }}|{{ random('abcdef') }}|{{ random([1, 2, 3, 4, 5]) }}|{{ random({'a': 1, 'b': 2}) }}", setup={"mt_seed": seed})
    c("{{ [1, 2, 3, 4, 5, 6, 7, 8]|shuffle|json_encode }}|{{ 'abcdef'|shuffle }}|{{ {'a': 1, 'b': 2, 'c': 3}|shuffle|json_encode }}|{{ []|shuffle|json_encode }}|{{ [1]|shuffle|json_encode }}", setup={"mt_seed": seed})
    c("{{ random(0) }}|{{ random(1) }}|{{ random(2147483647) }}|{{ random(2147483648) }}|{{ random(9007199254740991) }}|{{ random(1, 1) }}|{{ random(3, 3.9) }}|{{ random('é日本語') }}", setup={"mt_seed": seed})
c("{{ random(max=5) }}|{{ random(values=[7]) }}", setup={"mt_seed": 3})
c("{{ random(null) }}|{{ random(false) }}|{{ random(true) }}|{{ random(2.5) }}|{{ random('5') }}|{{ random('') }}", setup={"mt_seed": 3})
c("{{ random([]) }}")
c("{{ random(5, 1) }}")
c("{{ random({}) }}")
c("{{ random('abc', 5) }}", setup={"mt_seed": 3})

# --- charset conversion -----------------------------------------------------------------------
for text in ["abc", "é€", "日本語", "中文", "한국어", "Привет", "😀", ""]:
    for cs in ["ISO-8859-1", "Windows-1252", "Shift_JIS", "EUC-JP", "GBK", "GB18030", "Big5", "EUC-KR", "ISO-8859-15", "Windows-1251", "UTF-16LE", "UTF-16BE", "ASCII"]:
        c("{{ t|convert_encoding('%s', 'UTF-8')|convert_encoding('UTF-8', '%s') }}" % (cs, cs), {"t": text})
c("{{ t|convert_encoding('ISO-8859-1', 'UTF-8')|length }}|{{ t|convert_encoding('GB18030', 'UTF-8')|length }}|{{ t|convert_encoding('UTF-16LE', 'UTF-8')|length }}|{{ t|convert_encoding('UTF-8', 'UTF-8')|length }}", {"t": "é日"})
c("{{ t|convert_encoding('nope', 'UTF-8') }}", {"t": "x"})
c("{{ t|convert_encoding('UTF-8', 'nope') }}", {"t": "x"})
c("{{ t|convert_encoding(to='UTF-8', from='ISO-8859-1') }}", {"t": "abc"})
c("{{ t|convert_encoding('UTF-8', 'ISO-8859-1') }}", {"t": "é"})
c("{{ t|convert_encoding('UTF-8', 'UTF-8') }}|{{ n|convert_encoding('UTF-8', 'UTF-8') }}|{{ 5|convert_encoding('UTF-8', 'UTF-8') }}", {"t": "é", "n": None})
c("{{ t|convert_encoding('ISO-8859-1', 'UTF-8')|e('url') }}|{{ t|convert_encoding('GBK', 'UTF-8')|e('url') }}|{{ t|convert_encoding('Big5', 'UTF-8')|e('url') }}|{{ t|convert_encoding('GB18030', 'UTF-8')|e('url') }}|{{ t|convert_encoding('Shift_JIS', 'UTF-8')|e('url') }}", {"t": "é中日😀"})
c("{{ t|convert_encoding('ISO-8859-1', 'UTF-8')|e('html') }}", {"t": "é"})
c("{{ t|e('html', 'ISO-8859-1') }}|{{ t|e('js', 'ISO-8859-1') }}|{{ t|e('url', 'ISO-8859-1') }}", {"t": "é"}, )
