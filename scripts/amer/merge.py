"""Carry an Amer patch over to another VODKA release.

  python merge.py <checkout> <old tag> <patches/old tag.patch>

<checkout> is a clean clone at the new tag that also has <old tag>. Afterwards it holds the new release with
Amer's changes. Git merges what it can. In a file it cannot, it gives up as soon as both sides touched
neighbouring lines, which VODKA's releases do all the time: both add an entry at the end of the same list. So
those files are merged again here, more finely:

  - changes that only touch each other are both kept;
  - two additions in the same place are both kept, VODKA's first;
  - changes in the same lines are merged word by word, and kept when they are in different words.

What still disagrees is left between <<<<<<< and >>>>>>> to fix by hand (exit code 2). Merging this finely can
be wrong, so every such place is printed, and the port counts only when the type checker, the tests and the
build accept it.
"""

from __future__ import annotations

import difflib
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

CONF = "launcher/src-tauri/tauri.conf.json"  # brand.py's, never part of a patch
Edit = tuple[int, int, list[str]]  # replace base[start:end] by these


def git(repo: Path, *args: str, ok: tuple[int, ...] = (0,), env: dict | None = None, data: bytes | None = None) -> bytes:
    done = subprocess.run(["git", "-C", str(repo), *args], input=data, capture_output=True, env={**os.environ, **(env or {})})
    if done.returncode not in ok:
        sys.exit(f"git {' '.join(args[:3])}: {done.stderr.decode('utf-8', 'replace').strip()}")
    return done.stdout


def line_edits(base: list[str], new: list[str]) -> list[Edit]:
    with tempfile.TemporaryDirectory() as folder:
        for name, lines in (("a", base), ("b", new)):
            Path(folder, name).write_bytes("".join(lines).encode("utf-8"))
        diff = subprocess.run(["git", "diff", "--no-index", "--no-color", "-U0", "--histogram", "--", "a", "b"],
                              cwd=folder, capture_output=True).stdout.decode("utf-8")
    edits = []
    for a, an, b, bn in re.findall(r"(?m)^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@", diff):
        count, added = int(an or 1), int(bn or 1)
        start = int(a) - (1 if count else 0)  # "-5,0" is after line 5
        first = int(b) - (1 if added else 0)
        edits.append((start, start + count, new[first:first + added]))
    return edits


def word_edits(base: list[str], new: list[str]) -> list[Edit]:
    codes = difflib.SequenceMatcher(None, base, new, autojunk=False).get_opcodes()
    return [(i, j, new[k:l]) for kind, i, j, k, l in codes if kind != "equal"]


def clash(a: Edit, b: Edit) -> bool:
    """Whether the two change the same units. Two insertions, or an insertion at an edge, do not."""
    if a[0] == a[1] and b[0] == b[1]:
        return False
    return a[0] < b[1] and b[0] < a[1]


def combine(base: list[str], ours: list[Edit], theirs: list[Edit], solve, notes: list[tuple[int, str]]) -> list[str]:
    """`solve(base part, our part, their part, base start)` settles a clash."""
    out: list[str] = []
    at = 0
    edits = sorted([(*e, 0) for e in ours] + [(*e, 1) for e in theirs], key=lambda e: (e[0], e[1], e[3]))
    while edits:
        group = [edits.pop(0)]
        low, high = group[0][0], group[0][1]
        while True:
            more = [e for e in edits if any(e[3] != g[3] and clash(e, g) for g in group)]
            if not more:
                break
            group += more
            edits = [e for e in edits if e not in more]
            low, high = min(e[0] for e in group), max(e[1] for e in group)
            inside = [e for e in edits if low <= e[0] and e[1] <= high and not (e[0] == e[1] and e[0] in (low, high))]
            group += inside
            edits = [e for e in edits if e not in inside]
        out += base[at:low]
        if len(group) == 1:
            start, end, new, side = group[0]
            twin = next((e for e in edits if e[:3] == (start, end, new) and e[3] != side), None)
            if twin:  # both made the same change
                edits.remove(twin)
            elif start == end and any(e[0] == e[1] == start and e[3] != side for e in edits):
                notes.append((len(out), "both added here"))
            out += new
        else:
            part = []
            for side in (0, 1):
                text, here = [], low
                for start, end, new, _ in sorted((e for e in group if e[3] == side), key=lambda e: e[:2]):
                    text += base[here:start] + new
                    here = end
                part.append(text + base[here:high])
            out += part[0] if part[0] == part[1] else solve(base[low:high], part[0], part[1], len(out))
        at = high
    return out + base[at:]


class Disagree(Exception):
    pass


def merge(base: str, ours: str, theirs: str, notes: list[tuple[int, str]]) -> tuple[str, int]:
    """The merged text and how many places are left to fix by hand."""
    left = 0

    def disagree(*_):
        raise Disagree

    def by_word(o: list[str], a: list[str], b: list[str], line: int) -> list[str]:
        nonlocal left
        words = [re.findall(r"\w+|\s+|[^\w\s]", "".join(x)) for x in (o, a, b)]
        try:
            if not o or sum(map(len, words)) > 20000:
                raise Disagree
            text = "".join(combine(words[0], word_edits(words[0], words[1]), word_edits(words[0], words[2]), disagree, []))
            notes.append((line, "merged word by word"))
            return text.splitlines(keepends=True)
        except Disagree:
            left += 1
            end = lambda x: x if not x or x[-1].endswith("\n") else [*x[:-1], x[-1] + "\n"]  # noqa: E731
            return ["<<<<<<< VODKA\n", *end(a), "||||||| before\n", *end(o), "=======\n", *end(b), ">>>>>>> Amer\n"]

    o, a, b = (x.splitlines(keepends=True) for x in (base, ours, theirs))
    return "".join(combine(o, line_edits(o, a), line_edits(o, b), by_word, notes)), left


def main() -> int:
    repo, old, patch = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3]).resolve()
    # Three commits: VODKA before, and from it VODKA now and Amer before.
    who = {f"GIT_{x}_{y}": "amer" for x in ("AUTHOR", "COMMITTER") for y in ("NAME", "EMAIL")}
    commit = lambda tree, *parent: git(repo, "commit-tree", tree, "-m", "merge", *parent, env=who).decode().strip()  # noqa: E731
    with tempfile.TemporaryDirectory() as folder:
        index = {"GIT_INDEX_FILE": str(Path(folder, "index"))}
        git(repo, "read-tree", old, env=index)
        git(repo, "apply", "--cached", "--whitespace=nowarn", f"--exclude={CONF}", str(patch), env=index)
        amer = git(repo, "write-tree", env=index).decode().strip()
    base = commit(f"{old}^{{tree}}")
    vodka, amer = commit("HEAD^{tree}", "-p", base), commit(amer, "-p", base)
    tree, *entries = git(repo, "merge-tree", "--write-tree", "--no-messages", "-z", vodka, amer, ok=(0, 1)).decode("utf-8").split("\0")
    git(repo, "read-tree", "--reset", "-u", tree)

    stages: dict[str, dict[int, str]] = {}
    for entry in filter(None, entries):
        info, path = entry.split("\t", 1)
        _, blob, stage = info.split()
        stages.setdefault(path, {})[int(stage)] = blob
    stuck, shown = [], []
    for path, blobs in sorted(stages.items()):
        if set(blobs) != {1, 2, 3}:
            stuck.append(f"{path} (VODKA moved, removed or added this file itself)")
            continue
        raw = [git(repo, "cat-file", "blob", blobs[n]) for n in (1, 2, 3)]
        if any(b"\0" in x for x in raw):
            (repo / path).write_bytes(raw[2])
            print(f"{path}: Amer's own, VODKA changed its version")
            continue
        notes: list[tuple[int, str]] = []
        text, left = merge(*(x.decode("utf-8") for x in raw), notes)
        (repo / path).write_bytes(text.encode("utf-8"))
        for line, note in notes:
            print(f"{path}:{line + 1}: {note}")
        if left:
            stuck.append(f"{path} ({left} to fix)")
            shown += [f"\n--- {path}", *re.findall(r"(?ms)^<<<<<<< .*?^>>>>>>> .*?$", text)]
    git(repo, "add", "-A", "launcher")
    if stuck:
        print("Conflicts:", *(f"  {x}" for x in stuck), *shown, sep="\n")
        return 2
    print("No conflicts left.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
