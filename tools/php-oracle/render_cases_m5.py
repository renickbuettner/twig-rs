"""Render cases for conformance/golden/render-m5.golden (see gen_render_m5_golden.py).

Escaper strategies, date handling, charset/encoding and the remaining core filters and
functions. The expected output or error comes from the PHP oracle, never from this file.
"""

CASES = []


def c(tpl, data=None, extra=None, config=None, setup=None):
    CASES.append({"tpl": tpl, "data": data or {}, "extra": extra or {}, "config": config or {}, "setup": setup or {}})


# --- escaper: strategies (EscaperTest / EscaperRuntimeTest tables) ---------------------------
JS_INPUTS = [
    "", "abc", "a b", "\\", "/", "\x08\x0c\n\r\t", "\x00\x01\x1f\x7f", "<script>alert('x')</script>",
    "\"'`&<>", "é€", "\U0001F600", "\U00010000\U0010FFFF", "日本語", "a,b._c", "  ", "\x80\x9f",
]
for i, s in enumerate(JS_INPUTS):
    c("{{ s|escape('js') }}|{{ s|e('css') }}|{{ s|e('html_attr') }}|{{ s|e('html_attr_relaxed') }}|{{ s|e('url') }}|{{ s|e }}", {"s": s})
c("{{ a|escape('js') }}|{{ b|escape('js') }}|{{ n|e('css') }}|{{ t|e('url') }}|{{ f|e('html_attr') }}|{{ z|e('html') }}", {"a": 1234, "b": 1.5, "n": None, "t": True, "f": False, "z": 0})
c("{{ a|e('js')|length }}", {"a": [1, 2]})
c("{{ a|e('nope') }}", {"a": "x"})
c("{{ ''|e('nope') }}")
c("{{ 5|e('nope') }}")
c("{{ a|e('') }}", {"a": "x"})
c("{{ a|e(strategy) }}", {"a": "<'>", "strategy": "js"})
c("{{ a|e('html', 'UTF-8') }}|{{ a|e('js', 'UTF-8') }}|{{ a|e('html', 'ISO-8859-1') }}", {"a": "<é>"})
c("{{ a|e('html', 'ISO-8859-15') }}|{{ a|e('html', 'windows-1252') }}|{{ a|e('html', 'utf-8') }}", {"a": "<é>"})
c("{{ a|e(strategy=\"url\") }}|{{ a|e(charset='UTF-8') }}", {"a": "é <b>"})

# --- escaper: autoescape strategies, Markup safety, blocks, file-extension strategy -----------
for strat in ["html", "js", "css", "url", "html_attr", "html_attr_relaxed"]:
    c("{{ a }}|{{ a|raw }}|{{ a|e }}|{{ a|e('%s') }}|{{ a|upper }}" % strat, {"a": "<a b='c'>é&"}, config={"autoescape": strat})
    c("{% autoescape '" + strat + "' %}{{ a }}|{{ 'lit<>' }}|{{ a ~ 'x' }}{% endautoescape %}", {"a": "<a b='c'>é&"})
c("{{ a }}|{{ a|e('js') }}|{{ a|e('js')|e('js') }}", {"a": "x<y"}, config={"autoescape": "js"})
c("{{ a|escape('js') }}|{{ a|e|e('js') }}|{{ a|e('html_attr')|e('html') }}", {"a": "<&'\""})
c("{{ a|e('html_attr') }}", {"a": "<&'\"a b:c@d[e]"})
c("{{ a|e('html_attr_relaxed') }}", {"a": "<&'\"a b:c@d[e]"})
c("{{ (a|e('html_attr'))|e('html') }}|{{ (a|e('html_attr_relaxed'))|e('html_attr') }}", {"a": "x y"}, config={"autoescape": "html"})
c("{{ a }}", {"a": "<b>"}, config={"autoescape": "name"})
extra_name = {"x.js.twig": "{{ a }}", "x.css.twig": "{{ a }}", "x.json": "{{ a }}", "x.txt.twig": "{{ a }}", "x.html.twig": "{{ a }}", "x.xml": "{{ a }}", "x": "{{ a }}", "d/y.js": "{{ a }}"}
c("{% include 'x.js.twig' %}|{% include 'x.css.twig' %}|{% include 'x.json' %}|{% include 'x.txt.twig' %}|{% include 'x.html.twig' %}|{% include 'x.xml' %}|{% include 'x' %}|{% include 'd/y.js' %}", {"a": "<'&é\"/>"}, extra=extra_name, config={"autoescape": "name"})
c("{% extends 'base.js.twig' %}{% block b %}{{ a }}{% endblock %}", {"a": "<'/>"}, extra={"base.js.twig": "[{% block b %}{% endblock %}] {{ a }}"}, config={"autoescape": "name"})
c("{% set x %}<b>'{% endset %}{{ x }}|{{ x|e('js') }}|{{ x|upper }}|{{ x|raw }}", config={"autoescape": "js"})
c("{{ ('a<'|e('js')) ~ '<' }}|{{ ('a<'|e('js'))|upper }}|{{ ('a<'|e('js'))|lower|e('js') }}", config={"autoescape": "html"})
c("{{ ('a<'|e('js'))|nl2br }}|{{ ('a<'|e('html'))|nl2br }}|{{ x|nl2br }}", {"x": "a\n<b>"})
c("{{ ('x<'|e('html_attr')) }}|{{ ('x<'|e('html_attr_relaxed')) }}|{{ ('x<'|e('css')) }}|{{ ('x<'|e('url')) }}|{{ ('x<'|e('js')) }}")
c("{{ (c ? ('a<'|e('js')) : 'b') }}|{{ (c ? 'a<' : ('b<'|e('js'))) }}|{{ c ?: 'z<' }}|{{ n ?? 'q<' }}", {"c": "<c>", "n": None}, config={"autoescape": "js"})
c("{{ a ? b : c }}|{{ a ?: b }}|{{ n ?? b }}|{{ (a ? b : c)|upper }}", {"a": "<a>", "b": "<b>", "c": "<c>", "n": None})
c("{{ (a ? b|raw : c)|raw }}|{{ a ? b|raw : c }}|{{ a ? b|e('js') : c }}", {"a": "<a>", "b": "<b>", "c": "<c>"})
c("{% autoescape 'js' %}{% autoescape 'css' %}{{ a }}{% endautoescape %}{{ a }}{% endautoescape %}{{ a }}", {"a": "<x y>"})
c("{% autoescape false %}{{ a }}{% autoescape 'js' %}{{ a }}{% endautoescape %}{{ a }}{% endautoescape %}", {"a": "<x y>"})
c("{% autoescape 'nope' %}{{ a }}{% endautoescape %}", {"a": "x"})
c("{% autoescape true %}{{ a }}{% endautoescape %}", {"a": "<x>"}, config={"autoescape": False})
c("{% autoescape 'html' %}{% block b %}{{ a }}{% endblock %}{% endautoescape %}", {"a": "<x>"}, config={"autoescape": "js"})
c("{% block b %}{{ a }}{% endblock %}{% autoescape 'js' %}{{ block('b') }}{% endautoescape %}", {"a": "<x>"})
c("{{ block('b') }}{% block b %}{{ a }}{% endblock %}", {"a": "<x'>"}, config={"autoescape": "js"})
c("{{ a|join(',') }}|{{ a|join('<')|e('js') }}|{{ a|first }}|{{ a|slice(0, 1)|first }}", {"a": ["<a>", "'b'"]}, config={"autoescape": "js"})
c("{{ a|default('<d>') }}|{{ n|default('<d>') }}|{{ n|default('<d>')|e('js') }}", {"a": "<a>", "n": None}, config={"autoescape": "js"})
c("{{ include('i.twig') }}|{{ include(template_from_string('<{{ a }}>')) }}|{{ source('i.twig') }}", {"a": "<a>"}, extra={"i.twig": "<i>{{ a }}"}, config={"autoescape": "js"})
c("{{ constant('PHP_EOL')|e('js') }}|{{ range(1, 3)|join('<') }}|{{ max(1, 2) }}|{{ cycle(['<', '>'], 1) }}", config={"autoescape": "js"})
c("{{ a|merge(['<']) |join }}|{{ a|keys|join('<') }}|{{ a|reverse|first }}", {"a": ["<a>"]}, config={"autoescape": "js"})
c("{{ ' <b> '|trim }}|{{ '<b>'|title }}|{{ '<b>'|capitalize }}|{{ '<b>'|striptags }}|{{ '<b>'|url_encode }}|{{ '<b>'|escape('html')|striptags }}", config={"autoescape": "js"})

# --- escaper: custom escapers (EscaperRuntime::setEscaper) -------------------------------------
c("{{ a|e('rot13') }}|{{ a|escape('rot13') }}", {"a": "<Hello>"}, setup={"escaper_rot13": True})
c("{{ a|e('charset') }}|{{ a|e('charset', 'ISO-8859-1') }}", {"a": "<x>"}, setup={"escaper_charset": True})
c("{{ a }}", {"a": "<x>"}, config={"autoescape": "rot13"}, setup={"escaper_rot13": True})
c("{{ a|e('rot13') }}|{{ n|e('rot13') }}|{{ ''|e('rot13') }}", {"a": "ab", "n": 5}, setup={"escaper_rot13": True})
c("{{ a|e('nope') }}", {"a": "x"}, setup={"escaper_rot13": True})
c("{{ a|e('html') }}", {"a": "<>"}, setup={"escaper_rot13": True})
