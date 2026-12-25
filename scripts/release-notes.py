#!/usr/bin/env python3
"""The body of a GitHub release, made from docs/release-notes/<tag>.md.

A release page resolves a relative link against /<owner>/<repo>/releases/,
so the notes' links into the repository ("../config.md",
"../../CHANGELOG.md") are all 404 there. release.yml uploads what `body`
prints instead of the file: the same notes, with their relative links
made absolute at the tag. The rules are the website's
(animaEngine_website, src/lib/release-manifest.js, `absolutizeLinks`), so
the release page and animaengine.eu's changelog link to the same places:
links in code blocks and code spans, absolute URLs and in-page anchors
are left alone.

    scripts/release-notes.py body OWNER/REPO TAG docs/release-notes/TAG.md
    scripts/release-notes.py check docs/release-notes/TAG.md...

`check` fails on a relative link to a file or folder the tree does not
have, which would be a 404 at the tag too. Run from the repository root.
Stdlib only; the examples below run in CI:

    python3 -m doctest scripts/release-notes.py
"""
import os
import re
import sys
import urllib.parse

# Left as they are: a scheme ("https:", "mailto:"), an anchor, "//host".
ABSOLUTE = re.compile(r"(?:[a-z][a-z0-9+.-]*:|#|//)", re.I)
FENCE = re.compile(r"\s*(`{3,}|~{3,})")
INLINE = re.compile(r'(\]\()([^)\s]+)((?:\s+"[^"]*")?\))')
REFERENCE = re.compile(r"^(\s*\[[^\]]+\]:\s*)(\S+)")
CODE_SPAN = re.compile(r"(`[^`]*`)")
REPOSITORY = re.compile(r"[\w.-]+/[\w.-]+")


def map_links(markdown, fn):
    """Applies fn to every link target a release page would resolve
    against the wrong folder: outside code, not absolute, not an anchor.

    >>> map_links('[a](../x.md) `[b](y.md)` [c](#top) [d](https://e.eu)', str.upper)
    '[a](../X.MD) `[b](y.md)` [c](#top) [d](https://e.eu)'
    >>> map_links('[t](x.md "Title") [p](//cdn.eu/i.png)', str.upper)
    '[t](X.MD "Title") [p](//cdn.eu/i.png)'
    >>> map_links('````\\n[a](x.md)\\n```\\n[b](y.md)\\n````\\n[r]: z.md', str.upper)
    '````\\n[a](x.md)\\n```\\n[b](y.md)\\n````\\n[r]: Z.MD'
    """

    def target(t):
        return t if ABSOLUTE.match(t) else fn(t)

    fence = ""
    out = []
    for line in markdown.split("\n"):
        m = FENCE.match(line)
        if m:
            mark = m.group(1)
            if not fence:
                fence = mark
            elif mark[0] == fence[0] and len(mark) >= len(fence):
                fence = ""
            out.append(line)
            continue
        if fence:
            out.append(line)
            continue
        parts = CODE_SPAN.split(line)
        for i, part in enumerate(parts):
            if part.startswith("`"):
                continue
            part = INLINE.sub(lambda m: m.group(1) + target(m.group(2)) + m.group(3), part)
            part = REFERENCE.sub(lambda m: m.group(1) + target(m.group(2)), part)
            parts[i] = part
        out.append("".join(parts))
    return "\n".join(out)


def resolve(markdown, repository, tag, notes_dir="docs/release-notes/"):
    """The notes with their relative links made absolute at the tag.

    >>> resolve('[c](../../CHANGELOG.md) [a](../accessibility.md#keys)', 'o/r', 'v1.7.0')
    '[c](https://github.com/o/r/blob/v1.7.0/CHANGELOG.md) [a](https://github.com/o/r/blob/v1.7.0/docs/accessibility.md#keys)'
    >>> resolve('[p](v0.2.0.md) [e](../examples/behaviors/)', 'o/r', 'v0.2.1')
    '[p](https://github.com/o/r/blob/v0.2.1/docs/release-notes/v0.2.0.md) [e](https://github.com/o/r/blob/v0.2.1/docs/examples/behaviors/)'
    """
    base = f"https://github.com/{repository}/blob/{urllib.parse.quote(tag, safe='')}/{notes_dir}"
    return map_links(markdown, lambda t: urllib.parse.urljoin(base, t))


def broken_links(path):
    """Relative links in the notes at `path` (from the repository root)
    to a file or folder the tree does not have."""
    with open(path, encoding="utf-8") as f:
        text = f.read()
    here = os.path.dirname(path)
    bad = []

    def visit(t):
        # "/x" leads to github.com/x, outside the repository: nothing to check.
        if not t.startswith("/"):
            rel = urllib.parse.unquote(urllib.parse.urlsplit(t).path)
            if rel:
                full = os.path.relpath(os.path.normpath(os.path.join(here, rel)))
                if full.startswith("..") or not os.path.exists(full):
                    bad.append(t)
        return t

    map_links(text, visit)
    return bad


def main(argv):
    if len(argv) == 4 and argv[0] == "body":
        repository, tag, path = argv[1:]
        if not REPOSITORY.fullmatch(repository):
            print(f"release-notes.py: {repository!r} is not OWNER/REPO", file=sys.stderr)
            return 2
        notes_dir = os.path.dirname(os.path.normpath(path)).replace(os.sep, "/")
        with open(path, encoding="utf-8") as f:
            text = f.read()
        sys.stdout.write(resolve(text, repository, tag, notes_dir + "/" if notes_dir else ""))
        return 0
    if len(argv) >= 2 and argv[0] == "check":
        status = 0
        for path in argv[1:]:
            for t in broken_links(path):
                print(f"{path}: links to {t}, which the tree does not have", file=sys.stderr)
                status = 1
        return status
    print("usage: release-notes.py body OWNER/REPO TAG NOTES.md\n"
          "       release-notes.py check NOTES.md...", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
