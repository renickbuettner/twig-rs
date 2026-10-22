"""Sandbox cases: policies, objects, deprecations, `sandbox` tag, sandboxed include."""

FOO = {"__obj__": "FooObject"}
PLAIN = {"__obj__": "PlainObject"}


def sb(tags=(), filters=(), methods=None, properties=None, functions=(), tests=(), strict=False, glob=True):
    return {
        "tags": list(tags),
        "filters": list(filters),
        "methods": methods or {},
        "properties": properties or {},
        "functions": list(functions),
        "tests": list(tests),
        "strict": strict,
        "global": glob,
    }


def add(case):
    def c(tpl, **kw):
        kw.setdefault("config", {"autoescape": False})
        case(tpl, **kw)

    # --- tags
    c("{% if 1 %}x{% endif %}", sandbox=sb(tags=["if"]))
    c("{% if 1 %}x{% endif %}", sandbox=sb())
    c("{% for i in [1] %}{{ i }}{% endfor %}", sandbox=sb(tags=["for"]))
    c("{% for i in [1] %}{{ i }}{% endfor %}", sandbox=sb())
    c("{% set a = 1 %}{{ a }}", sandbox=sb())
    c("{% set a = 1 %}{{ a }}", sandbox=sb(tags=["set"]))
    c("{% extends 'base' %}", extra={"base": "B"}, sandbox=sb())
    c("{% extends 'base' %}", extra={"base": "B"}, sandbox=sb(strict=True))
    c("{% extends 'base' %}", extra={"base": "B"}, sandbox=sb(tags=["extends"], strict=True))
    c("{% use 'base' %}x", extra={"base": "{% block a %}A{% endblock %}"}, sandbox=sb())
    c("{% use 'base' %}x", extra={"base": "{% block a %}A{% endblock %}"}, sandbox=sb(strict=True))
    c("{% block a %}x{% endblock %}", sandbox=sb(tags=["block"]))
    c("{% block a %}x{% endblock %}", sandbox=sb())
    # --- filters / functions / tests
    c("{{ 'a'|upper }}", sandbox=sb(filters=["upper"]))
    c("{{ 'a'|upper }}", sandbox=sb())
    c("{{ 'a'|upper|lower }}", sandbox=sb(filters=["upper"]))
    c("{{ 'a'|e }}", sandbox=sb())
    c("{{ 'a'|escape }}", sandbox=sb(filters=["escape"]))
    c("{{ 'a'|raw }}", sandbox=sb())
    c("{{ 'a'|default('b') }}", sandbox=sb())
    c("{{ max(1, 2) }}", sandbox=sb(functions=["max"]))
    c("{{ max(1, 2) }}", sandbox=sb())
    c("{{ range(1, 2)|length }}", sandbox=sb(filters=["length"]))
    c("{{ (1..2)|length }}", sandbox=sb(filters=["length"]))
    c("{{ (1..2)|length }}", sandbox=sb(filters=["length"], functions=["range"]))
    c("{{ a is defined ? 'y' : 'n' }}", data={"a": 1}, sandbox=sb())
    c("{{ a is defined ? 'y' : 'n' }}", data={"a": 1}, sandbox=sb(strict=True))
    c("{{ a is defined ? 'y' : 'n' }}", data={"a": 1}, sandbox=sb(strict=True, tests=["defined"]))
    c("{{ 1 is odd ? 'y' : 'n' }}", sandbox=sb())
    c("{{ 1 is odd ? 'y' : 'n' }}", sandbox=sb(strict=True))
    c("{{ 1 is odd ? 'y' : 'n' }}", sandbox=sb(tests=["odd"], strict=True))
    c("{{ a ?? 'z' }}", sandbox=sb())
    c("{{ a ?? 'z' }}", sandbox=sb(strict=True))
    c("{{ a ?? 'z' }}", sandbox=sb(strict=True, tests=["defined"]))
    c("{% block a %}x{% endblock %}{{ block('a') }}", sandbox=sb(tags=["block"]))
    c("{% block a %}x{% endblock %}{{ block('a') }}", sandbox=sb(tags=["block"], strict=True))
    c("{% block a %}x{% endblock %}{{ block('a') }}", sandbox=sb(tags=["block"], strict=True, functions=["block"]))
    c("{% extends 'base' %}{% block a %}{{ parent() }}{% endblock %}", extra={"base": "{% block a %}A{% endblock %}"}, sandbox=sb(tags=["extends", "block"]))
    c("{% extends 'base' %}{% block a %}{{ parent() }}{% endblock %}", extra={"base": "{% block a %}A{% endblock %}"}, sandbox=sb(tags=["extends", "block"], strict=True, functions=["parent"]))
    c("{{ attribute(a, 'b') }}", data={"a": {"b": 1}}, sandbox=sb())
    c("{{ attribute(a, 'b') }}", data={"a": {"b": 1}}, sandbox=sb(functions=["attribute"], strict=True))
    # --- methods and properties
    c("{{ obj.foo }}", data={"obj": FOO}, sandbox=sb(methods={"FooObject": ["foo"]}))
    c("{{ obj.foo }}", data={"obj": FOO}, sandbox=sb())
    c("{{ obj.foo }}", data={"obj": FOO}, sandbox=sb(properties={"FooObject": ["foo"]}))
    c("{{ obj.bar }}", data={"obj": FOO}, sandbox=sb(properties={"FooObject": ["foo"]}))
    c("{{ obj.bar }}", data={"obj": FOO}, sandbox=sb(properties={"FooObject": ["foo"]}, methods={"FooObject": ["bar"]}))
    c("{{ obj.bar() }}", data={"obj": FOO}, sandbox=sb(properties={"FooObject": ["bar"]}))
    c("{{ obj.bar() }}", data={"obj": FOO}, sandbox=sb(methods={"FooObject": ["BAR"]}))
    c("{{ obj.fooBar }}", data={"obj": FOO}, sandbox=sb(methods={"FooObject": ["getfoobar"]}))
    c("{{ obj.fooBar }}", data={"obj": FOO}, sandbox=sb())
    c("{{ obj.nope }}", data={"obj": FOO}, sandbox=sb(methods={"FooObject": ["foo"]}))
    c("{{ obj.foo is defined ? 'y' : 'n' }}", data={"obj": FOO}, sandbox=sb(tests=["defined"]))
    c("{{ obj.foo is defined ? 'y' : 'n' }}", data={"obj": FOO}, sandbox=sb(tests=["defined"], methods={"FooObject": ["foo"]}))
    c("{{ obj['foo'] }}", data={"obj": FOO}, sandbox=sb(properties={"FooObject": ["foo"]}))
    c("{{ obj.name }}", data={"obj": PLAIN}, sandbox=sb(properties={"PlainObject": ["name"]}))
    c("{{ obj.name }}", data={"obj": PLAIN}, sandbox=sb(methods={"FooObject": ["name"]}))
    c("{{ a.b }}", data={"a": {"b": 1}}, sandbox=sb())
    # --- __toString
    c("{{ obj }}", data={"obj": FOO}, sandbox=sb())
    c("{{ obj }}", data={"obj": FOO}, sandbox=sb(methods={"FooObject": ["__toString"]}))
    c("{{ obj|upper }}", data={"obj": FOO}, sandbox=sb(filters=["upper"]))
    c("{{ obj|upper }}", data={"obj": FOO}, sandbox=sb(filters=["upper"], methods={"FooObject": ["__toString"]}))
    c("{{ 'a' ~ obj }}", data={"obj": FOO}, sandbox=sb())
    c("{{ obj ~ 'a' }}", data={"obj": FOO}, sandbox=sb(methods={"FooObject": ["__tostring"]}))
    c("{% set x = obj %}{{ x }}", data={"obj": FOO}, sandbox=sb(tags=["set"]))
    c("{{ [obj]|join(',') }}", data={"obj": FOO}, sandbox=sb(filters=["join"]))
    c("{{ [obj]|join(',') }}", data={"obj": FOO}, sandbox=sb(filters=["join"], methods={"FooObject": ["__toString"]}))
    c("{{ obj is same as(obj) ? 'y' : 'n' }}", data={"obj": FOO}, sandbox=sb(tests=["same as"]))
    # --- sandbox tag and non-global sandbox
    c("{% sandbox %}{% include 'f' %}{% endsandbox %}", extra={"f": "{{ 'a'|upper }}"}, sandbox=sb(tags=["sandbox", "include"], glob=False))
    c("{% sandbox %}{% include 'f' %}{% endsandbox %}", extra={"f": "{{ 'a'|upper }}"}, sandbox=sb(tags=["sandbox", "include"], filters=["upper"], glob=False))
    c("{% include 'f' %}", extra={"f": "{{ 'a'|upper }}"}, sandbox=sb(glob=False))
    c("{{ include('f', sandboxed=true) }}", extra={"f": "{{ 'a'|upper }}"}, sandbox=sb(functions=["include"], glob=False))
    c("{{ include('f', sandboxed=true) }}", extra={"f": "{{ 'a'|upper }}"}, sandbox=sb(functions=["include"], filters=["upper"], glob=False))
    c("{{ include('f', sandboxed=false) }}", extra={"f": "{{ 'a'|upper }}"}, sandbox=sb(functions=["include"], glob=False))
    c("{{ include('f') }}", extra={"f": "{{ 'a'|upper }}"}, sandbox=sb(functions=["include"], glob=False))
    c("{{ include('f', {}, true, false, true) }}", extra={"f": "{{ 'a'|upper }}"}, sandbox=sb(functions=["include"], glob=False))
    c("{{ 'a'|upper }}", sandbox=sb(glob=False))
    c("{{ obj.foo }}{% sandbox %}{% include 'f' %}{% endsandbox %}", data={"obj": FOO}, extra={"f": "{{ obj.foo }}"}, sandbox=sb(tags=["sandbox", "include"], glob=False))
    c("{% sandbox %}{% include 'f' %}{% endsandbox %}", extra={"f": "{{ obj.foo }}"}, data={"obj": FOO}, sandbox=sb(tags=["sandbox", "include"], glob=False))
    c("{% sandbox %}{% include 'f' %}{% endsandbox %}", extra={"f": "x"}, sandbox=sb(glob=False))
    # --- macros and embed under the sandbox
    c("{% macro m() %}{{ 'a'|upper }}{% endmacro %}{{ _self.m() }}", sandbox=sb(tags=["macro"], filters=["upper"]))
    c("{% macro m() %}{{ 'a'|upper }}{% endmacro %}{{ _self.m() }}", sandbox=sb(tags=["macro"]))
    c("{% import 'm' as h %}{{ h.m() }}", extra={"m": "{% macro m() %}{{ 'a'|upper }}{% endmacro %}"}, sandbox=sb(tags=["import"]))
    c("{% import 'm' as h %}{{ h.m() }}", extra={"m": "{% macro m() %}{{ 'a'|upper }}{% endmacro %}"}, sandbox=sb(tags=["import"], filters=["upper"]))
    c("{% embed 'e' %}{% block a %}x{% endblock %}{% endembed %}", extra={"e": "{% block a %}{{ 'a'|upper }}{% endblock %}"}, sandbox=sb(tags=["embed", "block"]))
    c("{% include 'f' %}", extra={"f": "{% if 1 %}x{% endif %}"}, sandbox=sb(tags=["include"]))
    c("{% include 'f' %}", extra={"f": "x"}, sandbox=sb(tags=["include"]))
    c("{{ source('f') }}", extra={"f": "x"}, sandbox=sb(functions=["source"]))
    c("{{ source('f') }}", extra={"f": "x"}, sandbox=sb())
    c("{% apply upper %}x{% endapply %}", sandbox=sb(tags=["apply"], filters=["upper"]))
    c("{% apply upper %}x{% endapply %}", sandbox=sb(tags=["apply"]))
    c("{% with {a: 1} %}{{ a }}{% endwith %}", sandbox=sb(tags=["with"]))
    c("{% do 1 %}", sandbox=sb())
    c("{% line 3 %}", sandbox=sb())
    c("{% autoescape false %}x{% endautoescape %}", sandbox=sb(tags=["autoescape"]))
    c("{% verbatim %}x{% endverbatim %}", sandbox=sb())
    c("x{# c #}", sandbox=sb())
    c("{% if 1 %}\n{% for i in [1] %}\n{{ i|upper }}\n{% endfor %}{% endif %}", sandbox=sb(tags=["if", "for"]))
    c("{% if 1 %}\n{% for i in [1] %}\n{{ i|upper }}\n{% endfor %}{% endif %}", sandbox=sb(tags=["if", "for"], filters=["upper"]))

    # --- the implicit escape filter of autoescape
    case("{{ 'a' }}", sandbox=sb())
    case("{{ 'a' }}", sandbox=sb(filters=["escape"]))
    case("{{ 'a'|raw }}", sandbox=sb(filters=["raw"]))
    case("{{ 'a'|upper }}", sandbox=sb(filters=["upper", "escape"]))

    # --- which built-in tests need a policy entry in strict mode
    for t in ["empty", "iterable", "null", "none", "even", "odd", "same as(1)", "divisible by(1)", "defined", "constant('PHP_INT_SIZE')"]:
        c("{{ 1 is %s ? 'y' : 'n' }}" % t, sandbox=sb(strict=True))
        c("{{ 1 is %s ? 'y' : 'n' }}" % t, sandbox=sb(strict=False))
