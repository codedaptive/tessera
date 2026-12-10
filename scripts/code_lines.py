#!/usr/bin/env python3
"""Lines of code in Rust files, counted as the small-files charter's 150-line ceiling counts them
(docs/CHARTER-small-code-files-2026-10-30.md).

A line of code is a statement. Comments and blank lines are not lines of code. One statement wrapped across several lines
counts once, and several statements packed onto one line count each. 150 is a rough ceiling, not an exact count: this
measure tells a lane and its reviewer where to look, and whether a file is one objective stays their judgment.

How it counts: each file is laid out by rustfmt first, read from stdin, so every packed statement gets a line of its own
(the file as written is used when rustfmt cannot parse it). A formatted line then counts when it starts something new. It
does not count when it holds only comments, starts inside a string, or sits inside an open `(` or `[` of its block, as
wrapped arguments and parameters do. It also does not count when it begins with a closer or an attribute, continues a
method chain, a binary operator or a `use` list, or follows a line ending in `=` or `=>`. Struct fields, match arms and
the statements in a closure's block each count.

Usage: code_lines.py LIMIT FILE...   Prints `<code> <formatted> <written> <path>` for each file over LIMIT.
"""
import re
import subprocess
import sys

CONTINUATION_STARTS = ('.', '?', '&&', '||', '+ ', '- ', '* ', '/ ', '% ', '| ', '& ', '^ ', '== ', '!= ', '<= ',
                       '>= ', '< ', '> ', 'as ', '=>')
CONTINUATION_ENDS = ('=', '=>', '&&', '||', '+', '->')
USE_START = re.compile(r'^(pub(\([^)]*\))?\s+)?use\s')


def code_lines(text):
    """The charter's line count of one file's text."""
    frames = [0]
    in_string = None  # None, '"' for a normal string, or the closing run ('"' + '#' * n) of a raw string
    comment_depth = 0
    prev_code = ''
    in_use = False
    count = 0
    for line in text.split('\n'):
        starts_in_string = in_string is not None
        depth_at_start = frames[-1]
        code = []
        i = 0
        n = len(line)
        while i < n:
            c = line[i]
            if comment_depth:
                if line.startswith('*/', i):
                    comment_depth -= 1
                    i += 2
                elif line.startswith('/*', i):
                    comment_depth += 1
                    i += 2
                else:
                    i += 1
                continue
            if in_string is not None:
                if in_string == '"':
                    if c == '\\':
                        i += 2
                        continue
                    if c == '"':
                        in_string = None
                elif line.startswith(in_string, i):
                    i += len(in_string)
                    in_string = None
                    code.append('"')
                    continue
                code.append(c)
                i += 1
                continue
            if line.startswith('//', i):
                break
            if line.startswith('/*', i):
                comment_depth = 1
                i += 2
                continue
            raw = re.match(r'b?r(#*)"', line[i:])
            if raw and (i == 0 or not (line[i - 1].isalnum() or line[i - 1] == '_')):
                in_string = '"' + raw.group(1)
                code.append(raw.group(0))
                i += len(raw.group(0))
                continue
            if c == '"':
                in_string = '"'
            elif c == "'":
                if i + 1 < n and line[i + 1] == '\\':
                    end = line.find("'", i + 2)
                    end = n - 1 if end < 0 else end
                    code.append(line[i:end + 1])
                    i = end + 1
                    continue
                if i + 2 < n and line[i + 2] == "'":
                    code.append(line[i:i + 3])
                    i += 3
                    continue
            elif c in '([':
                frames[-1] += 1
            elif c in ')]':
                frames[-1] = max(0, frames[-1] - 1)
            elif c == '{':
                frames.append(0)
            elif c == '}':
                if len(frames) > 1:
                    frames.pop()
            code.append(c)
            i += 1
        stripped = ''.join(code).strip()
        if not stripped or starts_in_string:
            continue
        counts = not (
            depth_at_start > 0
            or stripped[0] in '})];,'
            or stripped.startswith('#[') or stripped.startswith('#![')
            or stripped.startswith(CONTINUATION_STARTS)
            or prev_code.endswith(CONTINUATION_ENDS)
            or in_use
        )
        if counts:
            count += 1
            if USE_START.match(stripped):
                in_use = True
        if in_use and stripped.endswith(';'):
            in_use = False
        prev_code = stripped
    return count


def formatted(path):
    with open(path, encoding='utf-8', errors='replace') as f:
        written = f.read()
    run = subprocess.run(['rustfmt', '--edition', '2021'], input=written, capture_output=True, text=True)
    return written, (run.stdout if run.returncode == 0 and run.stdout else written)


def main(argv):
    limit = int(argv[1])
    for path in argv[2:]:
        written, laid_out = formatted(path)
        n = code_lines(laid_out)
        if n > limit:
            print(f'{n} {laid_out.count(chr(10))} {written.count(chr(10))} {path}')


if __name__ == '__main__':
    main(sys.argv)
