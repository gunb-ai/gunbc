#!/usr/bin/env python3
"""Move `compile_dag_rust_emit_check` claims onto the fixture-row runner route.

WHAT THIS TOOL IS. The mechanical half of
gunbc.plans.interpreter_back_doors / emit-check-fixtures-are-compiled-by-the-test-runner: a claim
that called the seed compiler from `.dag` becomes a `test data <name>: CompileFixtureRow` row that
`gunbc test` compiles. It is committed so the move is reproducible and auditable rather than a 144-
file hand edit, and because a generated artifact that was hand-written is how the corpus accumulates
a second authority over one fact.

WHAT IT DOES TO A CLAIM. For every `test`-marked declaration whose body reaches
`compile_dag_rust_emit_check` -- directly, or through a file-local witness helper that exactly one
such claim calls -- it emits, under the SAME declaration name (the claim's identity):

    test data <name>: CompileFixtureRow =
      compile_fixture_row(checks: [
        compile_fixture_check(
          fixture: single_module_fixture(inline_fixture_module(<source>)),
          expectation: emitted_text_expected(<path>, <includes>, <excludes>)
        ), ...
      ])

`!compile_dag_rust_emit_check(source, path, [], [])` becomes `row_refused(<fixture>, <path>)` -- the
path stays, because the deleted builtin passed it INTO the compile (`compile_fixture_rendering_only_
what_is_read` renders only what is read), so it is part of which compile ran. A source that is a
file-local reader of a literal path becomes `tree_file_fixture_module("<path>")`, keeping the path
rather than copying the bytes. An UNCALLED, UNMARKED `fn ... -> Bool` is left unenrolled: it becomes
an unmarked `fn ... -> CompileFixtureRow` builder, never a `test data` claim, because the corpus
unenrolled some of these deliberately. A helper left with no caller is deleted; one still referenced stays.

WHAT IT REFUSES. Anything whose body is not a boolean combination of emit checks: a residual
predicate (those are census assertions -- `compile_dag_diagnostic_census`, layer 2's subject, or an
ordinary predicate) is reported and the file is left ALONE. It never edits a declaration it cannot
fully express, so a partial conversion cannot be mistaken for the whole move.

USAGE:
  convert.py --report FILE...        classify, change nothing
  convert.py --apply FILE...         rewrite in place what it can fully express
"""
import re
import sys
import json
import collections

CALL = "compile_dag_rust_emit_check"
ROW_MODULE = "gunbc.instruments.multi_module_compile_fixture"
HEADER = re.compile(r'^(?:test[ \t]+)?(data|fn|type|import|module)\b')
NAME = re.compile(r'^(?:test[ \t]+)?(?:data|fn)[ \t]+([a-z_0-9]+)')


# ── one scanner over the text: which characters are code, which are string, which are comment ──
def mask(text):
    """Return a list parallel to `text` of 'c' (code), 's' (string interior), 'm' (line comment)."""
    out = []
    i, n = 0, len(text)
    state = 'c'
    while i < n:
        ch = text[i]
        if state == 'c':
            if ch == '"':
                state = 's'; out.append('s'); i += 1; continue
            if ch == '/' and text[i:i + 2] == '//':
                state = 'm'; out.append('m'); i += 1; continue
            out.append('c'); i += 1; continue
        if state == 's':
            if ch == '\\':
                out.append('s'); out.append('s'); i += 2; continue
            if ch == '"':
                state = 'c'; out.append('s'); i += 1; continue
            # A string literal MAY span lines: the corpus authors a multi-line fixture as one
            # literal with real newlines, and a scanner that ended the string at the newline would
            # read the fixture's own `//` and `"` as code.
            out.append('s'); i += 1; continue
        if ch == '\n':
            state = 'c'
        out.append('m'); i += 1
    return out


def call_spans(text, mk, from_pos=0):
    """(start, end) of every `compile_dag_rust_emit_check(` call, string/comment aware."""
    out = []
    i = from_pos
    n = len(text)
    while i < n:
        if mk[i] == 'c' and text.startswith(CALL, i) and not (
            (i > 0 and (text[i - 1].isalnum() or text[i - 1] == '_'))
        ):
            j = i + len(CALL)
            while j < n and text[j] in ' \t\n':
                j += 1
            if j < n and text[j] == '(' and mk[j] == 'c':
                depth = 0
                k = j
                while k < n:
                    if mk[k] == 'c':
                        if text[k] == '(':
                            depth += 1
                        elif text[k] == ')':
                            depth -= 1
                            if depth == 0:
                                break
                    k += 1
                out.append((i, k + 1))
                i = k + 1
                continue
        i += 1
    return out


def split_args(text, mk, a, b):
    """Split `text[a:b]` (an argument list WITHOUT the outer parens) on top-level commas."""
    parts, cur, depth = [], [], 0
    for i in range(a, b):
        ch = text[i]
        if mk[i] == 'c':
            if ch in '([':
                depth += 1
            elif ch in ')]':
                depth -= 1
            elif ch == ',' and depth == 0:
                parts.append(''.join(cur)); cur = []; continue
        cur.append(ch)
    if ''.join(cur).strip():
        parts.append(''.join(cur))
    return [p.strip() for p in parts]


def code_only(text, mk, a, b):
    """The text of a region with comments blanked out."""
    return ''.join(' ' if mk[i] == 'm' else text[i] for i in range(a, b))


def string_literal(text):
    t = text.strip()
    return t if re.fullmatch(r'"(?:[^"\\\n]|\\.)*"', t) else None


def list_elements(text):
    """Elements of a `[ "a", "b" ]` literal of plain string literals, or None."""
    t = text.strip()
    if not (t.startswith('[') and t.endswith(']')):
        return None
    mk = mask(t)
    inner = split_args(t, mk, 1, len(t) - 1)
    if not inner:
        return []
    # An element may be any expression: the corpus builds include-lists from file-local `data`
    # markers and from `concat(...)`. Only the brackets and the top-level commas are structural.
    return inner


def strip_line(text):
    return text.strip()


def decl_regions(text):
    """[(start, header_line_start, header_line_end, kind, marked, name, body_a, body_b, block_end)].

    `body_a/b` is the expression region (for `fn`, between the braces; for `data`, after `=`).
    `block_end` is where the next declaration's preamble begins -- i.e. back over the comment and
    blank lines that introduce it, so a rewrite never eats a neighbour's doc comment.
    """
    heads = []
    pos = 0
    for line_start in [0] + [m.start() + 1 for m in re.finditer('\n', text)]:
        line_end = text.find('\n', line_start)
        if line_end < 0:
            line_end = len(text)
        line = text[line_start:line_end]
        m = HEADER.match(line)
        if m:
            heads.append((line_start, line_end, m.group(1), bool(m.group(0).startswith('test'))))
    mk = mask(text)
    regions = []
    for idx, (line_start, line_end, kind, marked) in enumerate(heads):
        # the declaration's own header may span lines only for `fn name(...)`; the body starts at the
        # first code `{` (fn) or `=` (data) after the header line, at paren depth 0.
        body_a = body_b = None
        if kind == 'fn':
            i = line_start
            depth = 0
            while i < len(text):
                if mk[i] == 'c':
                    if text[i] == '(' or text[i] == '[':
                        depth += 1
                    elif text[i] == ')' or text[i] == ']':
                        depth -= 1
                    elif text[i] == '{' and depth == 0:
                        body_a = i + 1
                        break
                i += 1
            if body_a is None:
                continue
            depth = 1
            i = body_a
            while i < len(text) and depth:
                if mk[i] == 'c':
                    if text[i] == '{':
                        depth += 1
                    elif text[i] == '}':
                        depth -= 1
                        if depth == 0:
                            break
                i += 1
            body_b = i
        elif kind == 'data':
            i = line_start
            depth = 0
            while i < len(text):
                if mk[i] == 'c':
                    if text[i] in '([':
                        depth += 1
                    elif text[i] in ')]':
                        depth -= 1
                    elif text[i] == '=' and depth == 0:
                        body_a = i + 1
                        break
                i += 1
            if body_a is None:
                continue
            nxt = heads[idx + 1][0] if idx + 1 < len(heads) else len(text)
            body_b = nxt
        else:
            continue
        # block end: the next header, minus its leading comment/blank preamble
        nxt = heads[idx + 1][0] if idx + 1 < len(heads) else len(text)
        block_end = nxt
        if idx + 1 < len(heads):
            lines = text[:nxt].split('\n')
            cut = len(lines) - 1  # the blank/last line before the header
            while cut > 0:
                s = lines[cut].strip()
                if s == '' or s.startswith('//'):
                    cut -= 1
                    continue
                break
            # rebuild an offset for lines[0..cut] inclusive, then drop trailing blank/comment lines
            block_end = len('\n'.join(lines[:cut + 1]))
            while block_end > body_b and text[body_a:block_end].strip() == '':
                block_end -= 1
            if block_end < body_b:
                block_end = body_b
        m = NAME.match(text[line_start:text.find('\n', line_start)])
        regions.append({
            'start': line_start, 'kind': kind, 'marked': marked,
            'name': m.group(1) if m else None,
            'body_a': body_a, 'body_b': body_b, 'block_end': block_end,
            'header': text[line_start:text.find('\n', line_start)],
        })
    return regions, mk


def preamble_start(text, pos):
    """Walk back from a declaration's header over its contiguous comment/blank preamble.

    The preamble is the author's commentary ON the declaration, and when the tool deletes a helper it
    deleted commentary about a subject that no longer exists there -- so the helper's preamble travels
    with its fixture into the claim that inlined it, rather than dangling beside nothing.
    """
    i = pos
    while i > 0:
        line_end = text.rfind('\n', 0, i - 1) if i > 0 else -1
        line_a = line_end + 1
        line = text[line_a:i]
        if line.strip() == '' or line.strip().startswith('//'):
            i = line_a
            continue
        break
    return i


def split_args_top(text):
    """The top-level commas of an expression, as a string with only those commas kept. Used to reject an
    argument that is really two arguments -- a call this tool should not guess at."""
    mk = mask(text)
    depth, out = 0, []
    for i, ch in enumerate(text):
        if mk[i] != 'c':
            continue
        if ch in '([':
            depth += 1
        elif ch in ')]':
            depth -= 1
        elif ch == ',' and depth == 0:
            out.append(ch)
    return ''.join(out)


def parse_call(text, mk, a, b):
    """The four arguments of one emit-check call, or None."""
    open_paren = text.index('(', a)
    args = split_args(text, mk, open_paren + 1, b - 1)
    if len(args) != 4:
        return None
    src, path, inc, exc = args
    # The emitted path is USUALLY a literal, and it does not have to be: a file-local helper takes
    # the path as a parameter and every claim that calls it passes its own. Requiring a literal here
    # would push such a helper to the hand-fix pile for no reason; the row reads the same expression.
    # An includes/excludes argument is a list EXPRESSION, not necessarily a literal: the corpus keeps
    # a marker roster in a `data` and passes its name. Only a literal is inspected structurally.
    for a in (inc, exc):
        a = a.strip()
        if a.startswith('[') and not a.endswith(']'):
            return None
        if list_elements(a) is None and ',' in split_args_top(a):
            return None
    return {'source': src, 'path': path.strip(), 'includes': inc.strip(), 'excludes': exc.strip()}


POST_NEG = re.compile(r"\s*(?:==\s*false\b|!=\s*true\b)")


def calls_in(text, mk, a, b):
    """[(parsed_call, negated)] for calls inside [a,b), plus whether each is `!`-prefixed."""
    out = []
    for (s, e) in call_spans(text, mk, a):
        if e > b:
            continue
        c = parse_call(text, mk, s, e)
        if c is None:
            return None
        before = code_only(text, mk, a, s).rstrip()
        after = code_only(text, mk, e, min(b, e + 24))
        out.append((c, before.endswith('!') or bool(POST_NEG.match(after))))
    return out


def residual_of(text, mk, a, b, extra_spans=()):
    """The body's code with call spans (and helper-call spans) blanked; only operators should remain."""
    keep = bytearray(text[a:b], 'utf-8')
    spans = list(call_spans(text, mk, a)) + [x for x in extra_spans]
    for (s, e) in spans:
        if s < a or e > b:
            continue
        for i in range(max(s, a) - a, min(e, b) - a):
            keep[i] = 0x20
    s = keep.decode('utf-8')
    s = ''.join(' ' if mk[a + i] == 'm' else ch for i, ch in enumerate(s))
    s = re.sub(r'\bnot\b', ' ', s)
    s = re.sub(r'==\s*false\b', ' ', s)
    s = re.sub(r'[!&()\s]', '', s)
    return s


def helper_fn_spans(text, mk, a, b, defined):
    """Spans in [a,b) of calls to any of `defined` file-local function names."""
    out = []
    for name in defined:
        for m in re.finditer(r'(?<![A-Za-z0-9_])' + re.escape(name) + r'[ \t]*\(', code_only(text, mk, a, b)):
            s = a + m.start()
            j = text.index('(', s)
            depth = 0
            k = j
            while k < len(text):
                if mk[k] == 'c':
                    if text[k] == '(':
                        depth += 1
                    elif text[k] == ')':
                        depth -= 1
                        if depth == 0:
                            break
                k += 1
            out.append((s, k + 1))
    return out


def reader_path(text, mk, regions, name):
    """If file-local `name` (fn or data) is a reader of a literal fixture path, return that path."""
    for r in regions:
        if r['name'] != name:
            continue
        body = code_only(text, mk, r['body_a'], r['body_b'])
        m = re.search(r'filesystem_read\(\s*path:\s*("(?:[^"\\\n]|\\.)*")', body)
        if m:
            return m.group(1)
        if r['kind'] == 'data':
            inner = body.strip()
            if re.search(r'filesystem_read\(\s*path:\s*("(?:[^"\\\n]|\\.)*")', inner):
                return re.search(r'filesystem_read\(\s*path:\s*("(?:[^"\\\n]|\\.)*")', inner).group(1)
    return None


def fixture_expr(text, mk, regions, source):
    src = source.strip()
    m = re.fullmatch(r'([a-z_0-9]+)[ \t]*\(', src)
    if m:
        head = m.group(1)
        p = reader_path(text, mk, regions, head)
        if p:
            return 'single_module_fixture(tree_file_fixture_module(%s))' % p, 'tree-file'
    if re.fullmatch(r'[a-z_0-9]+', src):
        p = reader_path(text, mk, regions, src)
        if p:
            return 'single_module_fixture(tree_file_fixture_module(%s))' % p, 'tree-file'
    return 'single_module_fixture(inline_fixture_module(%s))' % src, 'inline'


def render_row(checks):
    """One row, one check per entry, formatted the way the corpus formats a multi-line call."""
    lines = ['test data {name}: CompileFixtureRow =', '  compile_fixture_row(checks: [']
    for i, (fname, exp, _neg, _kind) in enumerate(checks):
        lines.append('    compile_fixture_check(')
        lines.append('      fixture: %s,' % fname)
        lines.append('      expectation: %s' % exp)
        lines.append('    )' + (',' if i + 1 < len(checks) else ''))
    lines.append('  ])')
    return lines


IMPORT_NAMES = {
    'row': 'CompileFixtureRow',
    'row_ctor': 'compile_fixture_row',
    'check_ctor': 'compile_fixture_check',
    'single': 'single_module_fixture',
    'inline': 'inline_fixture_module',
    'tree': 'tree_file_fixture_module',
    'text': 'emitted_text_expected',
    'unnamed': 'unnamed_refusal_expected',
    'located': 'refusal_expected',
    'diag': 'expected_blocking_diagnostic',
    'wr': 'row_with_emitted_text',
    'rr': 'row_refused',
    'ra': 'rows_all',
}


def fn_header_params(text, r):
    """The `(params)` text of an `fn` declaration's header, or ''."""
    header = text[r['start']:r['body_a']]
    a = header.find('(')
    b = header.rfind(')')
    return header[a:b + 1] if a >= 0 and b > a else '()'


def call_sites(text, mk, a, b, names):
    """[(name, start, end, negated, call_text)] for calls to any of `names` inside [a,b)."""
    out = []
    code = code_only(text, mk, a, b)
    for name in names:
        for m in re.finditer(r'(?<![A-Za-z0-9_])' + re.escape(name) + r'[ \t]*\(', code):
            s = a + m.start()
            j = text.index('(', s)
            depth = 0
            k = j
            while k < len(text):
                if mk[k] == 'c':
                    if text[k] == '(':
                        depth += 1
                    elif text[k] == ')':
                        depth -= 1
                        if depth == 0:
                            break
                k += 1
            end = k + 1
            # THE NEGATION IS RELATIVE TO THE REGION: `code` already starts at `a`, so slicing
            # `code[a:s]` looked backwards past the region and reported every helper call unnegated.
            # Both spellings the corpus uses are read -- `!helper()` and `helper() == false`.
            neg = code[:m.start()].rstrip().endswith('!') or bool(POST_NEG.match(code[end - a:end - a + 24]))
            out.append((name, s, end, neg, text[s:end]))
    return sorted(out, key=lambda x: x[1])


def render_fixture(source, text, mk, regions):
    return fixture_expr(text, mk, regions, source)[0]


def expectation_text(c):
    return 'emitted_text_expected(%s, %s, %s)' % (c['path'], c['includes'], c['excludes'])


class File:
    """One claim module: its declarations, the emit-check reachability closure, and the edits."""

    def __init__(self, path):
        self.path = path
        self.text = open(path).read()
        self.regions, self.mk = decl_regions(self.text)
        self.fns = {r['name']: r for r in self.regions if r['kind'] == 'fn' and r['name']}
        self.pure = {}          # name -> (calls, callee_sites) for fns that are pure emit-check bodies
        self.role = {}          # name -> ('fixture'|'row', payload)
        self.sibling = {}       # row builder -> (params, fixture expression) for its negated uses
        self.sibling_needed = set()
        self.edits = []
        self.log = {'converted': [], 'deleted': [], 'refused': [], 'promoted': [], 'kept': [],
                 'shared_expectations': []}

    def code(self, r):
        return code_only(self.text, self.mk, r['body_a'], r['body_b'])

    def callee_names(self, r, candidates):
        return [n for n in candidates if n in self.fns and re.search(
            r'(?<![A-Za-z0-9_])' + re.escape(n) + r'[ \t]*\(', self.code(r))]

    def analyse(self):
        """Which `fn`s are pure combinations of emit checks (possibly through such fns)."""
        candidates = [n for n, r in self.fns.items() if CALL + '(' in self.code(r) and not r['marked']]
        for _ in range(len(self.fns) + 2):
            grown = False
            for n, r in self.fns.items():
                if n in self.pure or r['marked']:
                    continue
                scratch_text, sa, sb = self.scratch(r)
                if CALL + '(' not in code_only(scratch_text, mask(scratch_text), sa, sb):
                    continue
                callees = self.callee_names(r, list(self.pure))
                if not callees:
                    continue
                sites = call_sites(scratch_text, mask(scratch_text), sa, sb, callees)
                blanked = code_only(scratch_text, mask(scratch_text), sa, sb)
                for (_n, s, e, _neg, _t) in sorted(sites, key=lambda x: -x[1]):
                    blanked = blanked[:s - sa] + ' ' * (e - s) + blanked[e - sa:]
                if re.sub(r'[!&()\s]', '', re.sub(r'==\s*false\b', ' ', re.sub(r'\bnot\b', ' ', blanked))) == '':
                    self.pure[n] = ([], sites)
                    grown = True
            if not grown:
                break
        for n in candidates:
            r = self.fns[n]
            scratch_text, sa, sb = self.scratch(r)
            scratch_mask = mask(scratch_text)
            calls = calls_in(scratch_text, scratch_mask, sa, sb)
            if calls is None:
                continue
            params = [m.group(0) for m in re.finditer(r'[a-z_0-9]+(?=[ \t]*[:,)])',
                     fn_header_params(self.text, r).strip('()'))]
            callees = self.callee_names(r, list(self.pure))
            sites = call_sites(scratch_text, scratch_mask, sa, sb, callees)
            blanked = code_only(scratch_text, scratch_mask, sa, sb)
            spans = [(s, e) for (_x, s, e, _neg, _t) in sites]
            spans += [(s, e) for (s, e) in call_spans(scratch_text, scratch_mask, sa)
                      if s >= sa and e <= sb]
            for (s, e) in sorted(spans, key=lambda x: -x[1]):
                blanked = blanked[:s - sa] + ' ' * (e - s) + blanked[e - sa:]
            if re.sub(r'[!&()\s]', '', re.sub(r'==\s*false\b', ' ', re.sub(r'\bnot\b', ' ', blanked))) != '':
                continue
            self.pure[n] = (calls, sites)
        for n, (calls, sites) in self.pure.items():
            params = [m.group(0) for m in re.finditer(r'[a-z_0-9]+(?=[ \t]*[:,)])',
                     fn_header_params(self.text, self.fns[n]).strip('()'))]
            def closed(c):
                # A fixture builder returns the BYTES only, so the claim states the expectation. That
                # is possible only when the expectation does not depend on the helper's parameters --
                # otherwise the expectation is the helper's own knowledge and the row is built there.
                text_of = ' '.join([c['path'], c['includes'], c['excludes']])
                return not any(re.search(r'(?<![A-Za-z0-9_])' + re.escape(p) + r'(?![A-Za-z0-9_])', text_of)
                               for p in params)
            if calls and not sites and len(calls) == 1 and closed(calls[0][0]):
                self.role[n] = ('fixture', calls[0][0])
            else:
                self.role[n] = ('row', (calls, sites))

    def callers(self):
        out = collections.defaultdict(list)
        for r in self.regions:
            if r['kind'] != 'fn' or not r['name']:
                continue
            for n in self.pure:
                if n == r['name']:
                    continue
                if re.search(r'(?<![A-Za-z0-9_])' + re.escape(n) + r'[ \t]*\(', self.code(r)):
                    out[n].append(r)
        return out

    def fixture_expr_for(self, source):
        return fixture_expr(self.text, self.mk, self.regions, source)[0]

    def row_expr_for_call(self, c, negated):
        f = self.fixture_expr_for(c['source'])
        if negated:
            # THE PATH STAYS ON A REFUSAL ROW. The deleted builtin handed `file_path` to the compile
            # itself -- `compile_fixture_rendering_only_what_is_read` renders only what is read -- so
            # the path is part of WHICH COMPILE ran, not only of what gets read back. A refusal row
            # that dropped it asserts about a different compile (measured on
            # test.claim.claim_cost_observation_type_wall_witness, whose refusal arms flipped from
            # held to did-not-hold with the path removed).
            return 'row_refused(%s, %s)' % (f, c['path'])
        return 'row_with_emitted_text(%s, %s, %s, %s)' % (f, c['path'], c['includes'], c['excludes'])

    def rewrite_helper(self, name):
        r = self.fns[name]
        role, payload = self.role[name]
        params = fn_header_params(self.text, r)
        if role == 'fixture':
            body = '  ' + self.fixture_expr_for(payload['source'])
            new = 'fn %s%s -> RunnerFixtureManifest {\n%s\n}' % (name, params, body)
        else:
            calls, sites = payload
            rows = [self.row_expr_for_call(c, neg) for (c, neg) in calls]
            for (cn, _s, _e, neg, call_text) in sites:
                if neg:
                    if cn in self.sibling:
                        self.sibling_needed.add(cn)
                        rows.append(self.sibling_call(cn, call_text))
                        continue
                    self.log['refused'].append((name, 'negated use of row builder %s' % cn))
                    return None
                rows.append(call_text)
            if not rows:
                self.log['refused'].append((name, 'row builder with no check'))
                return None
            # A builder whose only check requires no emitted text at all says nothing beyond "the
            # compile was ACCEPTED". Its negated use -- `!compiles(source, path)` -- is therefore
            # exactly "the compile was refused", which is a row the author cannot write by calling
            # this builder. Rather than refuse those claims, the builder grows a refusal sibling next
            # to it, built from the same fixture; the sibling is emitted only when a negated use
            # exists in the file.
            if len(rows) == 1 and len(calls) == 1 and not sites:
                (c, neg) = calls[0]
                if not neg and c['includes'].strip() == '[]' and c['excludes'].strip() == '[]':
                    self.sibling[name] = (params, self.fixture_expr_for(c['source']), c['path'])
            body = ('  ' + rows[0]) if len(rows) == 1 else '  rows_all([\n    %s\n  ])' % ',\n    '.join(rows)
            new = 'fn %s%s -> CompileFixtureRow {\n%s\n}' % (name, params, body)
        self.edits.append((r['start'], r['block_end'], new))
        return new

    def sibling_call(self, name, call_text):
        """The negated helper's call, rewritten to the builder's refusal sibling."""
        return '%s_refused(%s)' % (name, call_text[call_text.index('(') + 1:-1])

    def emit_siblings(self):
        """Insert a `row_refused` sibling after each row builder that a negated use reached."""
        for name in sorted(self.sibling_needed):
            if name not in self.sibling:
                continue
            params, fixture, path = self.sibling[name]
            r = self.fns.get(name)
            if r is None:
                continue
            text = ('\n\n// THE REFUSAL SIBLING of `%s`: the same fixture, expected to be REFUSED. A builder\n'
                    '// whose only check requires no emitted text asserts "the compile was accepted"; its\n'
                    '// negated use is the mirror fact, which the builder itself cannot express. It keeps the\n'
                    '// SAME rendered path as the positive builder, because the path goes into the compile\n'
                    '// (`compile_fixture_rendering_only_what_is_read` renders only what is read), so a\n'
                    '// refusal asserted over a differently scoped compile is a different fact.\n'
                    'fn %s_refused%s -> CompileFixtureRow {\n  row_refused(%s, %s)\n}'
                    % (name, name, params, fixture, path))
            self.edits.append((r['block_end'], r['block_end'], text))

    def reaches_builtin(self, name, seen):
        # Transitive emit-check reachability through file-local helpers.
        if name in seen or name not in self.fns:
            return False
        seen.add(name)
        scratch_text, sa, sb = self.scratch(self.fns[name])
        code = code_only(scratch_text, mask(scratch_text), sa, sb)
        if CALL + '(' in code:
            return True
        return any(self.reaches_builtin(n, seen) for n in self.fns
                   if re.search(r'(?<![A-Za-z0-9_])' + re.escape(n) + r'[ \t]*\(', code))

    def census_helpers(self):
        """File-local census-count helpers: a body that reads `compile_dag_diagnostic_census` and
        returns a count. These are the layer-2 item's subject; the only use this tool makes of them is
        the subsumption test in `claim_row`."""
        # Transitive: `eq_admitted` calls `eq_census_of` calls the census. What matters is that the
        # fact the conjunct states is a read of the diagnostic census, not which helper spells it.
        reads = {n for n, r in self.fns.items() if 'compile_dag_diagnostic_census(' in self.code(r)}
        for _ in range(len(self.fns) + 2):
            grown = False
            for n, r in self.fns.items():
                if n in reads:
                    continue
                if any(re.search(r'(?<![A-Za-z0-9_])' + re.escape(c) + r'[ \t]*\(', self.code(r))
                       for c in reads):
                    reads.add(n)
                    grown = True
            if not grown:
                break
        return {n for n in reads
                if '-> Int' in self.text[self.fns[n]['start']:self.fns[n]['body_a']]
                or '-> Bool' in self.text[self.fns[n]['start']:self.fns[n]['body_a']]}

    def conjuncts(self, r):
        """The top-level `&&` conjuncts of a body, as (start, end, text, negated)."""
        code = self.code(r)
        parts, depth, start, instr, esc = [], 0, 0, False, False
        text = self.text
        for i in range(r['body_a'], r['body_b']):
            ch = text[i]
            if self.mk[i] == 'm':
                continue
            if self.mk[i] == 's':
                continue
            if ch == '(' or ch == '[':
                depth += 1
            elif ch == ')' or ch == ']':
                depth -= 1
            elif depth == 0 and text[i:i + 2] == '&&':
                parts.append((start, i - r['body_a']))
                start = i + 2
                depth = 0
        parts.append((start, r['body_b'] - r['body_a']))
        out = []
        for (a, b) in parts:
            t = code[a:b].strip()
            if not t:
                continue
            neg = t.startswith('!') or re.match(r'^not\s', t) is not None or bool(re.match(r'^.*==\s*false\s*$', t, re.S))
            out.append((r['body_a'] + a, r['body_a'] + b, t, neg))
        return out

    def claim_row(self, r):
        """The row expression for a marked claim, or None (with a reason logged).

        A claim is this item's subject when it reaches an emit check -- directly or through a file-local
        witness helper that is itself a pure emit check. Everything else in its body must be either
        another emit check or a REDUNDANT census conjunct (see `droppable_census_conjunct`); anything
        else is reported for a human, because a claim must not quietly lose an assertion.
        """
        return self._claim_row(r)

    def scratch(self, r):
        # (text, body_a, body_b, mask) for a declaration's body with its head `let` bindings inlined
        # into the emit-check calls that alone use them. Parsing happens here; the file's own bytes and
        # the queued edits never move.
        text = self.text
        body = text[r['body_a']:r['body_b']]
        while True:
            m = re.match(r'\s*let ([a-z_0-9]+) = ([^\n]+)\n', body)
            if not m:
                break
            name, value = m.group(1), m.group(2).strip()
            rest = body[m.end():]
            outside = rest
            for (s0, e0) in sorted(call_spans(rest, mask(rest), 0), key=lambda x: -x[0]):
                outside = outside[:s0] + ' ' * (e0 - s0) + outside[e0:]
            outside = re.sub(r'"(?:[^"]|\\")*"', ' ', outside)
            if re.search(r'(?<![A-Za-z0-9_])' + re.escape(name) + r'(?![A-Za-z0-9_])', outside):
                break
            if not re.fullmatch(r'"(?:[^"\\]|\\.)*"|[a-z_0-9]+(\([^()]*\))?', value, re.S):
                break
            body = re.sub(r'(?<![A-Za-z0-9_])' + re.escape(name) + r'(?![A-Za-z0-9_])', value, rest)
        return text[:r['body_a']] + body + text[r['body_b']:], r['body_a'], r['body_a'] + len(body)

    def lets_substituted(self, r):
        # A `test data` declaration has no statement position, so a claim whose body opened with a `let`
        # would be left behind. The binding is inlined into the emit-check calls only when every use of
        # the name is inside such a call and the bound value is a self-contained expression -- a `let`
        # that also feeds an ordinary predicate is left for a human rather than half-erased.
        text = self.text
        body = text[r['body_a']:r['body_b']]
        offset = r['body_a']
        end = r['body_b']
        while True:
            m = re.match(r'\s*let ([a-z_0-9]+) = ([^\n]+)\n', body)
            if not m:
                break
            name, value = m.group(1), m.group(2).strip()
            rest = body[m.end():]
            outside = rest
            body_mask = mask(rest)
            for (s0, e0) in sorted(call_spans(rest, body_mask, 0), key=lambda x: -x[0]):
                outside = outside[:s0] + ' ' * (e0 - s0) + outside[e0:]
            if re.search(r'(?<![A-Za-z0-9_])' + re.escape(name) + r'(?![A-Za-z0-9_])',
                        re.sub(r'"(?:[^"\\\n]|\\.)*"', ' ', outside)):
                break
            if not re.fullmatch(r'"(?:[^"\\\n]|\\.)*"|[a-z_0-9]+(\([^()]*\))?', value):
                break
            body = re.sub(r'(?<![A-Za-z0-9_])' + re.escape(name) + r'(?![A-Za-z0-9_])', value, rest)
            text = text[:offset] + body + text[end:]
            end = offset + len(body)
        self.text = text
        self.regions, self.mk = decl_regions(text)
        same = [x for x in self.regions if x['name'] == r['name'] and x['kind'] == 'fn']
        return (same[0]['body_a'], same[0]['body_b']) if same else (r['body_a'], r['body_b'])

    def _claim_row(self, r):
        scratch_text, body_a, body_b = self.scratch(r)
        scratch_mask = mask(scratch_text)
        saved = (r['body_a'], r['body_b'])
        r['body_a'], r['body_b'] = body_a, body_b
        saved_text, saved_mask = self.text, self.mk
        self.text, self.mk = scratch_text, scratch_mask
        try:
            return self._claim_row_parsed(r)
        finally:
            self.text, self.mk, r['body_a'], r['body_b'] = saved_text, saved_mask, saved[0], saved[1]

    def _claim_row_parsed(self, r):
        calls = calls_in(self.text, self.mk, r['body_a'], r['body_b'])
        if calls is None:
            self.log['refused'].append((r['name'], 'an emit check this tool cannot parse'))
            return None
        if not calls:
            # Only reachable through a helper: the helper's own rows carry the checks.
            rows = []
        else:
            rows = [self.row_expr_for_call(c, neg) for (c, neg) in calls]
        pure_called = [n for n in self.pure if re.search(
            r'(?<![A-Za-z0-9_])' + re.escape(n) + r'[ \t]*\(', self.code(r))]
        sites = call_sites(self.text, self.mk, r['body_a'], r['body_b'], pure_called)
        for (cn, _s, _e, neg, call_text) in sites:
            role, payload = self.role[cn]
            if role == 'fixture':
                f = '%s(%s)' % (cn, call_text[call_text.index('(') + 1:-1])
                if neg:
                    rows.append('row_refused(%s, %s)' % (f, payload['path']))
                else:
                    c = payload
                    rows.append('row_with_emitted_text(%s, %s, %s, %s)'
                                % (f, c['path'], c['includes'], c['excludes']))
            else:
                if neg:
                    if cn in self.sibling:
                        self.sibling_needed.add(cn)
                        rows.append(self.sibling_call(cn, call_text))
                        continue
                    self.log['refused'].append((r['name'], 'negated use of row builder %s' % cn))
                    return None
                rows.append(call_text)
        # Every conjunct must be accounted for: a check this tool produced, or a census conjunct the
        # accepted compile already decides.
        accepted_sources = [c['source'].strip() for (c, neg) in calls if not neg]
        for csp in call_spans(self.text, self.mk, r['body_a']):
            if csp[1] <= r['body_b']:
                for (c, neg) in calls:
                    pass
        census = self.census_helpers()
        left = self.code(r)
        for (cn, s0, e0, _neg, _t) in sorted(sites, key=lambda x: -x[1]):
            left = left[:s0 - r['body_a']] + ' ' * (e0 - s0) + left[e0 - r['body_a']:]
        for (s0, e0) in call_spans(self.text, self.mk, r['body_a']):
            if s0 >= r['body_a'] and e0 <= r['body_b']:
                left = left[:s0 - r['body_a']] + ' ' * (e0 - s0) + left[e0 - r['body_a']:]
        for (_a, _b, conj_text, _neg) in self.conjuncts(r):
            dropped = self.droppable_census_conjunct(conj_text, census, accepted_sources)
            if dropped is None:
                continue
            self.log.setdefault('dropped_census_conjuncts', []).append((r['name'], dropped))
            needle = re.sub(r'\s+', ' ', conj_text)
            plain = re.sub(r'\s+', ' ', left)
            if needle in plain:
                left = plain.replace(needle, ' ')
        residual = re.sub(r'[!&()\s]', '', re.sub(r'==\s*false\b', ' ', re.sub(r'\bnot\b', ' ', left)))
        if residual != '':
            self.log['refused'].append((r['name'], 'residual predicate: %s' % residual[:140]))
            return None
        if not rows:
            self.log['refused'].append((r['name'], 'no emit check reached'))
            return None
        if len(rows) == 1:
            return '  ' + rows[0]
        return '  rows_all([\n    %s\n  ])' % ',\n    '.join(rows)

    def droppable_census_conjunct(self, conj, census, accepted_sources):
        """A census conjunct an ACCEPTED emitted-text check over the SAME source already decides.

        `<count helper>(source: S) == 0` where the helper counts blocking rows of one diagnostic class
        over `compile_dag_diagnostic_census(S)`: a compile the row accepts reports NO blocking row of
        any class, so the conjunct cannot fail while the row holds. It is a restatement, not a second
        assertion, and the layer-2 item's own census claims (which stand alone) are untouched.

        Returns the conjunct's text when it may be dropped, None when a human must look.
        """
        m = re.fullmatch(
            r'([a-z_0-9]+)\(((?:[^()]|\([^()]*\))*)\)(?:\s*==\s*(?:0|true))?\s*', conj.strip(), re.S)
        if not m or m.group(1) not in census:
            return None
        sm = re.search(r'source:\s*(?:"(?:[^"\\\n]|\\.)*"|[a-z_0-9]+\([^()]*\)|[a-z_0-9]+)', m.group(2), re.S)
        if sm is None:
            return None
        source = re.sub(r'\s+', ' ', sm.group(0)[len('source:'):]).strip()
        if source not in [re.sub(r'\s+', ' ', a).strip() for a in accepted_sources]:
            return None
        return conj.strip()

    def convert(self):
        self.analyse()
        callers = self.callers()
        for name in list(self.pure):
            if callers[name]:
                if self.rewrite_helper(name) is None:
                    continue
                self.log['converted'].append(('helper:' + name, self.role[name][0]))
            else:
                # Nothing calls it. It is NOT a claim and does not become one: some of these are
                # witnesses deliberately UNENROLLED at the floor (their own comments say so -- e.g.
                # `w_table_present_name_renders_from_the_table` in
                # test.claim.checkpoint_identity_keying_witness, unenrolled for measured cost), and a
                # migration tool that re-enrols them adds claims the corpus decided not to run. It
                # keeps being a declaration, and it keeps being true data rather than a call into a
                # builtin this item deletes: it becomes an UNMARKED row builder, which the runner
                # never enrolls and which any future claim can compose.
                r = self.fns[name]
                if fn_header_params(self.text, r) != '()':
                    self.log['refused'].append((name, 'uncalled helper with parameters'))
                    continue
                if self.role[name][0] == 'fixture':
                    payload = self.role[name][1]
                    body = self.row_expr_for_call(payload, False)
                else:
                    calls, sites = self.role[name][1]
                    if sites:
                        self.log['refused'].append(
                            (name, 'unenrolled helper with a residual predicate beside its checks'))
                        continue
                    rows = [self.row_expr_for_call(c, neg) for (c, neg) in calls]
                    body = rows[0] if len(rows) == 1 else 'rows_all([%s])' % ', '.join(rows)
                self.edits.append((preamble_start(self.text, r['start']), r['block_end'],
                                   'fn %s() -> CompileFixtureRow {\n  %s\n}' % (name, body)))
                self.log['kept'].append(name)
        marked = [r for r in self.regions if r['marked'] and r['kind'] == 'fn']
        for r in marked:
            reaches = CALL + '(' in self.code(r) or any(
                re.search(r'(?<![A-Za-z0-9_])' + re.escape(n) + r'[ \t]*\(', self.code(r)) for n in self.pure)
            if not reaches:
                # No emit check reached: not this item's subject, whatever else it calls. Census claims
                # belong to the layer-2 item and are left exactly as they are. But a claim that reaches
                # the builtin through a helper this tool could NOT make a row builder is left with a
                # call to a deleted builtin -- that is reported, never skipped.
                blocked = [n for n in self.fns if n != r['name'] and n not in self.pure
                           and self.reaches_builtin(n, set())]
                if blocked and (CALL + '(' in self.code(r) or any(
                        re.search(r'(?<![A-Za-z0-9_])' + re.escape(b) + r'[ \t]*\(', self.code(r))
                        for b in blocked)):
                    self.log['refused'].append(
                        (r['name'], 'reaches the emit check through %s, which is not a pure emit check'
                         % ', '.join(sorted(set(blocked))[:3])))
                continue
            body = self.claim_row(r)
            if body is None:
                continue
            self.edits.append((r['start'], r['block_end'],
                               'test data %s: CompileFixtureRow =\n%s' % (r['name'], body.rstrip())))
            self.log['converted'].append(('claim:' + r['name'], 'claim'))
        self.emit_siblings()
        return self.log

    def write(self):
        out = self.text
        for (a, b, replacement) in sorted(self.edits, key=lambda e: e[0], reverse=True):
            out = out[:a] + replacement + out[b:]
        used = []
        for key, name in IMPORT_NAMES.items():
            if name in ('compile_fixture_row', 'compile_fixture_check', 'single_module_fixture',
                        'inline_fixture_module', 'tree_file_fixture_module', 'emitted_text_expected',
                        'unnamed_refusal_expected', 'CompileFixtureRow', 'RunnerFixtureManifest',
                        'row_with_emitted_text', 'row_refused', 'rows_all'):
                if re.search(r'(?<![A-Za-z0-9_])' + re.escape(name) + r'(?![A-Za-z0-9_])', out):
                    used.append(name)
        if used and not re.search(r'^import ' + re.escape(ROW_MODULE), out, re.M):
            # AN IMPORT GOES IN THE HEADER, BEFORE THE FIRST DECLARATION -- the parser refuses an
            # `import` that follows one, and the previous version of this anchor searched the WHOLE
            # file for a line ending in `}`, which for a module whose imports are single-line landed
            # the block after the first `fn` and made the file unparseable.
            first_decl = re.search(r'(?m)^(?:test[ \t]+)?(?:fn|data|type|pattern|const|alias|service|resource|extern)\b', out)
            header_end = first_decl.start() if first_decl else len(out)
            last_import = None
            for m in re.finditer(r'(?m)^import [a-z_0-9.]+(?: \{[^}]*\})?[ \t]*\n', out):
                if m.end() > header_end:
                    break
                last_import = m
            if last_import is None:
                anchor = re.search(r'(?m)^module [a-z_0-9.]+\n', out).end()
            else:
                anchor = last_import.end()
            block = 'import %s {\n  %s\n}\n' % (ROW_MODULE, ',\n  '.join(sorted(set(used))))
            out = out[:anchor] + '\n' + block + out[anchor:].lstrip('\n')
        elif used:
            m = re.search(r'^import ' + re.escape(ROW_MODULE) + r' \{', out, re.M)
            end = out.index('}', m.start())
            existing = [x.strip() for x in out[m.end():end].split(',') if x.strip()]
            for n in sorted(set(used)):
                if n not in existing:
                    existing.append(n)
            out = out[:m.end()] + '\n  ' + ',\n  '.join(existing) + '\n' + out[end:]
        out = re.sub(r'\n{3,}', '\n\n', out)
        return out


def convert_file(path, apply_changes):
    f = File(path)
    log = f.convert()
    report = {
        'path': path,
        'converted': [(n, k) for (n, k) in log['converted']],
        'refused': log['refused'],
        'deleted_helpers': [],
        'promoted': log['promoted'],
        'kept': log['kept'],
    }
    if apply_changes and f.edits:
        open(path, 'w').write(f.write())
    return report


def main():
    args = sys.argv[1:]
    apply_changes = False
    if args and args[0] == '--apply':
        apply_changes = True
        args = args[1:]
    elif args and args[0] == '--report':
        args = args[1:]
    totals = collections.Counter()
    refused = []
    promoted = []
    for f in args:
        rep = convert_file(f, apply_changes)
        for name, kind in rep['converted']:
            totals['claims' if kind == 'claim' else 'helpers'] += 1
        totals['refused'] += len(rep['refused'])
        totals['promoted'] += len(rep['promoted'])
        totals['keptunenrolled'] += len(rep['kept'])
        for name, why in rep['refused']:
            refused.append((f, name, why))
        for name in rep['promoted']:
            promoted.append((f, name))
    print(json.dumps(dict(totals), indent=2))
    for f, name, why in refused:
        print('REFUSED %s :: %s -- %s' % (f, name, why))
    for f, name in promoted:
        print('PROMOTED %s :: %s' % (f, name))


if __name__ == '__main__':
    main()
