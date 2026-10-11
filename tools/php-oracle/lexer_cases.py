"""Inputs for the lexer differential test (see gen_lexer_golden.py).

Each case is (code, options) where options is a dict passed to Twig\\Lexer
(tag_comment/tag_block/tag_variable as [open, close] lists, ...).
Cases with an "operators" key register extra prefix operators first.
"""

N = {}


def c(code, **opts):
    return (code, opts)


CASES = [
    # --- data and tag starts
    c(""), c("plain text"), c("a\nb\r\nc\rd"), c("{{"), c("{%"), c("{{ "), c("{% "), c("{{-"), c("{%~"),
    c("a {{ b }} c"), c("{{ a }}{{ b }}"), c("{{a}}"), c("{%a%}"), c("{{{ a }}}"),
    c("a {{- b -}} c"), c("a  \n {{~ b ~}} \n c"), c("x \t {%- if a -%} \n y {%~ endif ~%}  \n z"),
    c("a\n\n  {{- b }}"), c("a\n\n  {{~ b }}"), c("{{ a -}}\n\n  b"), c("{{ a ~}}\n\n  b"), c("{{ a ~}} \t\n b"),
    c("{% if a %}\nb\n{% endif %}\n"), c("{% if a %}\r\nb{% endif %}\r\n"), c("{% if a %}\rb"),
    c("{% if a -%}\n\n b"), c("{% if a ~%} \t\n b"), c("{{ a }}\nb"), c("{{ a }}\r\nb"),
    c("a\0 {{~ b"), c("a\x0b {{~ b }}"), c("a\f {{- b }}"),
    # --- comments
    c("{# c #}"), c("a{# c #}b"), c("{# c #}\nb"), c("{# c #}\r\nb"), c("{# c #}\rb"), c("{#- c -#}\n\n b"),
    c("a \n {#~ c ~#} \n b"), c("{# unclosed"), c("{##}"), c("{####}"), c("{## doc ##}x{{ y }}"), c("{## doc #}x{{ y }}"),
    c("{## doc ##}\n\n  {{ y }}"), c("{##- doc -##}{{ y }}"), c("{##~ doc ~##} {{ y }}"), c("{## doc"), c("{## a ##}{## b ##}{{ y }}"),
    c("{## a ##}  \n{{ y }}"), c("{## a ##}text{{ y }}"), c("{{ x\n## inline doc\n}}"), c("{{ x ## doc\n}}{{ y }}"),
    c("{# {{ nested }} #}{{ a }}"), c("{# #} #}"), c("{#\n\n#}{{ a }}"), c("{# a #}{# b #}"),
    c("{{ a # inline\n }}"), c("{{ a # inline }}"), c("{% if a # inline\n %}x{% endif %}"), c("{{ # c\r\n a }}"),
    c("{{ a ## doc\n}}"), c("{{ a ##\n}}"),
    # --- verbatim and line
    c("{% verbatim %}{{ a }}{% endverbatim %}"), c("a{% verbatim %}  b  {% endverbatim %}c"),
    c("{% verbatim -%}  b  {%- endverbatim %}"), c("{% verbatim ~%} \t b \t {%~ endverbatim ~%} \t c"),
    c("{%- verbatim %}x{% endverbatim %}"), c("{% verbatim %}\nx\r\ny\n{% endverbatim %}\nz"),
    c("{% verbatim %}x"), c("{% verbatim %}{% endverbatim"), c("{% verbatim %}{% endverbatim foo %}"),
    c("{%verbatim%}x{%endverbatim%}"), c("{% verbatimx %}"), c("{% verbatim %}{%- endverbatim -%}  y"),
    c("{% verbatim %}a{% endverbatim %}{% verbatim %}b{% endverbatim %}"), c("{% verbatim %}{% endverbatim %}"),
    c("{% line 10 %}{{ a }}"), c("a\nb\n{% line 10 %}\n{{\na\n}}\n"), c("{% line  5  %}x"), c("{% line 1 %}"),
    c("{% line x %}{{ a }}"), c("{% line 5 %}\n\n{{ a }}"), c("{% line 99999999999999999999 %}{{ a }}"),
    c("{% line 3 -%}  x"), c("{%\nline 3\n%}x"), c("{% lines 3 %}"), c("{% line %}"),
    c("a\r\n{% line 7 %}\r\n{{ b }}"),
    # --- names, numbers, operators
    c("{{ foo }}"), c("{{ _foo1 }}"), c("{{ § }}"), c("{% § %}"), c("{{ §() }}"), c("{{ é.ü }}"), c("{{ 1foo }}"),
    c("{{ 1 }}"), c("{{ 1.5 }}"), c("{{ 1_000 }}"), c("{{ 1_000.5_5 }}"), c("{{ 1e3 }}"), c("{{ 1E-3 }}"), c("{{ 1.5e+3 }}"),
    c("{{ 1_0e1_0 }}"), c("{{ 1__0 }}"), c("{{ 1_ }}"), c("{{ 1. }}"), c("{{ 1.e3 }}"), c("{{ .5 }}"), c("{{ 1.5.5 }}"),
    c("{{ 007 }}"), c("{{ 9223372036854775807 }}"), c("{{ 9223372036854775808 }}"), c("{{ 922337203685477580700 }}"),
    c("{{ 1e400 }}"), c("{{ 0.1 }}"), c("{{ 100000000000000.0 }}"), c("{{ 123456789012345.0 }}"), c("{{ 0.00001 }}"), c("{{ 1.0 }}"),
    c("{{ 1..2 }}"), c("{{ 1...2 }}"), c("{{ 1e }}"), c("{{ 1e+ }}"), c("{{ 12abc }}"), c("{{ 1_2_3 }}"), c("{{ 5e0 }}"), c("{{ 1.25e2 }}"),
    c("{{ a + b - c * d / e // f % g ** h ~ i }}"), c("{{ a == b != c <=> d < e > f >= g <= h === i !== j }}"),
    c("{{ a and b or c xor d }}"), c("{{ a b-and b b-or c b-xor d }}"), c("{{ not a }}"), c("{{ a not in b }}"), c("{{ a in b }}"),
    c("{{ a not   in b }}"), c("{{ a not\nin b }}"), c("{{ a starts with b }}"), c("{{ a ends\twith b }}"), c("{{ a has some b }}"),
    c("{{ a has every b }}"), c("{{ a matches b }}"), c("{{ a is defined }}"), c("{{ a is not defined }}"), c("{{ a is  not  defined }}"),
    c("{{ a ?: b }}"), c("{{ a ? : b }}"), c("{{ a ?  : b }}"), c("{{ a ?? b }}"), c("{{ a ? b : c }}"), c("{{ a?b:c }}"),
    c("{{ a..b }}"), c("{{ [...a] }}"), c("{{ f(...a) }}"), c("{{ a => b }}"), c("{{ (a, b) => a + b }}"), c("{{ a ?. b }}"), c("{{ a?.b }}"),
    c("{{ a|b }}"), c("{{ a | b(1) }}"), c("{{ a.b.c }}"), c("{{ a[b] }}"), c("{{ a[1:2] }}"), c("{% set a = 1 %}"), c("{% set a, b = 1, 2 %}"),
    c("{{ 'foo'|and }}"), c("{{ 'bar' | and }}"), c("{{ foo.and }}"), c("{{ bar . and }}"), c("{{ foo and bar }}"), c("{{ foo.not }}"),
    c("{{ foo|not }}"), c("{{ foo.\nand }}"), c("{{ foo.\tor }}"), c("{{ a|\nin }}"), c("{{ a.is }}"), c("{{ a|is }}"),
    c("{{ andy }}"), c("{{ android }}"), c("{{ ina }}"), c("{{ in(a) }}"), c("{{ in[a] }}"), c("{{ in{a} }}"), c("{{ in }}"),
    c("{{ 1 and\n0}}"), c("{{ 1 and"), c("{{ a and"), c("{{ a is"), c("{{ a not in"), c("{{ a not"), c("{{ and"),
    c("{{ not(a) }}"), c("{{ not[a] }}"), c("{{ not{a} }}"), c("{{ not\na }}"), c("{{ a b-and }}"),
    c("{{ - a }}"), c("{{ -a }}"), c("{{ + a }}"), c("{{ a - -b }}"), c("{{ a -1 }}"),
    c("{{ literal }}"), c("{{ true }}{{ null }}{{ none }}"), c("{{ ( a ) }}"), c("{{ a, b }}"), c("{{ {a: 1} }}"),
    c("{{ {\"a\":{\"b\":\"c\"}} }}"), c("{{ [1, 2, [3]] }}"), c("{{ ={ }}"), c("{{ =", ), c("{{ ..", ), c("{{ @ }}"), c("{{ ` }}"),
    c("{{ $a }}"), c("{{ a; }}"), c("{{ a ! b }}"), c("{{ ! }}"), c("{{ a & b }}"), c("{{ \\ }}"), c("{{ a ^ b }}"), c("{{ a \\ b }}"),
    # --- brackets
    c("{{ (1 + 3 }}"), c("{{ obj[\"a\" }}"), c("{{ ({ a: 1) }}"), c("{{ (([1]) + 3 }}"), c("{{ 1 + 3) }}"), c("{{ obj] }}"),
    c("{{ { a: 1 }}"), c("{{ ([1] + 3)) }}"), c("{{ ( }}"), c("{{ [ }}"), c("{{ { }}"), c("{{ } }}"), c("{{ ) }}"), c("{{ ] }}"),
    c("{{ (\n1\n+ 3 }}"), c("a\n{{ (\n}}"), c("{% if (a %}"), c("{% if a) %}"), c("{{ [a, (b] }}"), c("{{ {a: [1} }}"),
    c("{{ a }} ) {{ b }}"), c("{{ \"a #{ ( } b\" }}"), c("{{ \"a #{ b ) }\" }}"), c("{{ \"a #{ [b } }\" }}"), c("{{ \"a #{ {b: 1} } c\" }}"),
    c("{{ {a: 1 }}"), c("{{ a(} }}"), c("{{ a(b[c) }}"),
    # --- strings
    c("{{ 'a' }}"), c("{{ \"a\" }}"), c("{{ '' }}"), c("{{ \"\" }}"), c("{{ 'a\"b' }}"), c("{{ \"a'b\" }}"), c("{{ 'a#b' }}"),
    c("{{ 'a#{b}' }}"), c("{{ \"a#b\" }}"), c("{{ \"a#\" }}"), c("{{ \"#\" }}"), c("{{ \"##\" }}"), c("{{ \"a # b\" }}"),
    c("{{ 'a\nb' }}"), c("{{ 'a\r\nb' }}"), c("{{ 'a\rb' }}"), c("{{ \"a\r\nb#{c}d\re\" }}"),
    c("{{ 'a"), c("{{ \"a"), c("{{ 'a\\"), c("{{ \"a\\"), c("{{ \"a\\' }}"), c("{{ \"a\\\" }}"), c("{{ 'a\\' }}"),
    c("{{ 'a' 'b' }}"), c("{{ 'a''b' }}"), c("{{ \"a\"\"b\" }}"), c("{{ 'a'~'b' }}"),
    c("{{ '\\x6' }}"), c("{{ '\\065\\x64' }}"), c("{{ '\\777' }}"), c("{{ '\\400' }}"), c("{{ 'App\\\\Test' }}"), c("{{ \"App\\#{var}\" }}"),
    c("{{ 'foo \\' bar' }}"), c("{{ \"foo \\\" bar\" }}"), c("{{ '\\f\\n\\r\\t\\v' }}"), c("{{ '\\\\f\\\\n' }}"), c("{{ 'Ymd\\\\THis' }}"),
    c("{{ 'App\\Test' }}"), c("{{ \"foo \\' bar\" }}"), c("{{ 'foo \\\" bar' }}"), c("{{ '\\x' }}"), c("{{ '\\xg' }}"), c("{{ '\\xA' }}"),
    c("{{ '\\x41' }}"), c("{{ '\\x414' }}"), c("{{ '\\0' }}"), c("{{ '\\08' }}"), c("{{ '\\18' }}"), c("{{ '\\8' }}"), c("{{ '\\9' }}"),
    c("{{ '\\1234' }}"), c("{{ '\\#' }}"), c("{{ '\\#{' }}"), c("{{ '\\#a' }}"), c("{{ '\\a\\b\\e' }}"), c("{{ 'a\\' }}"),
    c("{{ '\\xc3\\xa9' }}"), c("{{ '\\xff' }}"), c("{{ 'é\\\\' }}"), c("{{ '日本語' }}"), c("{{ \"日本語#{a}日\" }}"),
    c("{{ 'a\\\nb' }}"), c("{{ \"a\\\nb\" }}"), c("{{ 'a\\\r\nb' }}"),
    c("{{ \"a\\\\#{b}\" }}"), c("{{ \"a\\\\\\#{b}\" }}"), c("{{ \"\\q#{a}\\w\" }}"),
    # --- interpolation
    c("{{ \"bar #{ baz + 1 }\" }}"), c("{{ \"bar #{baz}\" }}"), c("{{ \"#{a}\" }}"), c("{{ \"#{a}#{b}\" }}"), c("{{ \"#{}\" }}"), c("{{ \"#{ }\" }}"),
    c("{{ \"bar \\#{baz+1}\" }}"), c("{{ \"bar #{x\" }}"), c("{{ \"bar #{ \"foo#{bar}\" }\" }}"),
    c("{% foo \"bar #{ \"foo#{bar}\" }\" %}"), c("{{ \"a #{ b }\" ~ \"c\" }}"), c("{{ \"a #{ b } c #{ d } e\" }}"),
    c("{{ \"a #{ b\n}\" }}"), c("{{ \"a #{\nb\n} c\" }}"), c("{{ \"a #{ b } }}"), c("{{ \"#{ 'a' ~ \"b\" }\" }}"), c("{{ \"#{ a }}\" }}"),
    c("{{ \"#{ a }\" }}\n{{ \"#{ b\" }}"), c("{{ \"#{a}\" # c\n }}"), c("{{ \"#{ a # c\n }\" }}"),
    c("{{ \"#{ -}\" }}"), c("{{ \"#{ a -}}\" }}"),
    # --- unclosed
    c("\n\n{{\n\nbar\n\n\n"), c("\n\n{%\n\nbar\n\n\n"), c("{{ a"), c("{% a"), c("{{ a }"), c("{{ a %}"), c("{% a }}"), c("{{ a }}{{"), c("{{ a }}{{ "),
    c("{{ a\n"), c("a {{ b\n\nc"), c("{{ a -"), c("{{ a -}"), c("{{ a ~"), c("{{ a ~}"), c("{{ 'a' "), c("{{ \"a\" "),
    # --- offsets, lines, columns
    c("Hello {{ name }}!"), c("Hello {{ name|upper ~ '!' }}"), c("Hello\r\n{{ name }}"), c("{% set x = 1 %}"), c("x\r\n{{ 1__2 }}"),
    c("{{ 1 + 3) }}\n{{ ok }}"), c("{% from 'forms.twig'\n  %}"), c("é{{ a }}é{{ b }}"), c("日本{{ ) }}"), c("\n\n  {{ a }}\n  {{ ) }}"),
    c("{{ a\n}}"), c("{{ a\r\n}}"), c("{{ a\r}}"), c("{{ a \f }}"), c("{{ a\f}}b"), c("{{ a \0 }}"), c("{{\ta\t}}"), c("{{\va\v}}"),
    c("{% if a %}\n  {{ b }}\n{% endif %}"), c("{% for x in y %}{{ x }}{% else %}z{% endfor %}"),
    c("a\n{% if x %}\nb\n{% else %}\nc\n{% endif %}\nd"),
    # --- custom delimiters
    c("[# comment #]{# variable #}/# if true #/true/# endif #/", tag_comment=["[#", "#]"], tag_block=["/#", "#/"], tag_variable=["{#", "#}"]),
    c("<% if a %>b<%= c %><# d #>", tag_comment=["<#", "#>"], tag_block=["<%", "%>"], tag_variable=["<%=", "%>"]),
    c("{{ a }}[[ b ]]<< c >>", tag_variable=["[[", "]]"]),
    c("(( a ))(( 'b' ))", tag_variable=["((", "))"]),
    c("{{ a }} <!-- c --> {{ b }}", tag_comment=["<!--", "-->"]),
    c("{{ a }} <!--- c ---> {{ b }}", tag_comment=["<!--", "-->"]),
    c("%% a %%", tag_variable=["%%", "%%"]),
    c("{{ \"a ${b} c\" }}", interpolation=["${", "}"]),
    c("{{ \"a #[b] c\" }}", interpolation=["#[", "]"]),
    c("{{ a @}}x", whitespace_trim="@"),
    c("x {{@ a @}} y", whitespace_trim="@"),
    c("x   {{& a &}}   y", whitespace_line_trim="&"),
    c("{{ a ~}} \t x", whitespace_line_chars=" "),
    c("{{ a ~}} \t x", whitespace_line_chars="\t"),
    c("{{ a }}{# b #}", tag_comment=["{#", "}"]),
    c("{#- x -#}{##}{#}", tag_comment=["{#", "#}"]),
    c("{# a ##}{{ b }}", tag_comment=["{#", "##}"]),
    c("{# a #}{{ b }}", tag_comment=["{#", "#"]),
    c("{## a #}{{ b }}", tag_comment=["{#", "#"]),
    c("{# a --}x", tag_comment=["{#", "--}"]),
    # --- long inputs
    c("{# " + "*" * 20000 + " #}"), c("{% verbatim %}" + "*" * 20000 + "{% endverbatim %}"),
    c("{{ " + "x" * 20000 + " }}"), c("{% " + "x" * 20000 + " %}"),
    # --- extra operators
    ("{{ custom not 1 }}{{ custom 1 }}{{ shared 1 }}{{ not false }}{{ 1 not in [2] }}", {"operators": ["custom", "custom not"]}),
]


# --- deterministic random templates built from lexically interesting fragments
import os
import random

FRAGMENTS = [
    "{{", "}}", "{%", "%}", "{#", "#}", "{##", "##}", "{{-", "-}}", "{{~", "~}}", "{%-", "-%}", "{%~", "~%}", "{#-", "-#}", "{#~", "~#}",
    " ", "  ", "\n", "\r\n", "\r", "\t", "\f", "\0", "a", "b1", "_x", "é", "1", "12", "1_0", "1.5", "1e3", ".", "..", "...", ",", ":", "?", "?:", "??",
    "(", ")", "[", "]", "{", "}", "|", "~", "-", "+", "*", "/", "//", "%", "**", "=", "==", "!=", "<=>", "<", ">", "=>", "and", "or", "not", "in",
    "not in", "is", "is not", "starts with", "matches", "b-and", "'", '"', "'s'", '"d"', "\\", "\\'", '\\"', "#{", "#", "##", "# c\n", "verbatim",
    "endverbatim", "line 5", "x", "text ", "{% verbatim %}", "{% endverbatim %}", "{% line 3 %}", "if", "endif", "\\x41", "\\101", "\\#{",
]
for _i in range(int(os.environ.get("FUZZ_N", "700"))):
    _rng = random.Random(1000 + _i)
    CASES.append(c("".join(_rng.choice(FRAGMENTS) for _ in range(_rng.randint(1, 14)))))

# the same fragments with non-default delimiters / trim markers
OPTION_SETS = [
    {"tag_comment": ["[#", "#]"], "tag_block": ["/#", "#/"], "tag_variable": ["{#", "#}"]},
    {"tag_variable": ["((", "))"], "whitespace_trim": "@", "whitespace_line_trim": "&", "whitespace_line_chars": " "},
    {"tag_comment": ["{#", "}"], "interpolation": ["${", "}"]},
]
FRAGMENTS += ["[#", "#]", "/#", "#/", "((", "))", "@", "&", "${", "@}}", "&}}", "((@", "((&", "[#-", "-#]", "{#-", "-#}"]
for _i in range(int(os.environ.get("FUZZ_N", "700")) // 2):
    _rng = random.Random(900000 + _i)
    _opts = _rng.choice(OPTION_SETS)
    CASES.append(c("".join(_rng.choice(FRAGMENTS) for _ in range(_rng.randint(1, 14))), **_opts))
