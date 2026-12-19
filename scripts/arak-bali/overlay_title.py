"""Rename the F9 performance overlay title in the official vodka.exe from VODKA to ARAK.

  python overlay_title.py <vodka.exe>          (rewrites the file in place)

The overlay draws its title from a five-byte string literal ("VODKA") that one
instruction loads. Only those five bytes change, to "ARAK " (the trailing space
does not show). No instruction, length or other string changes, so the game
runs the same code as the official release. The literal is found by the code
that draws it: a call that passes the length 5 and the 15 px italic black face
(15.0f = 0x41700000), then loads the literal into r9 with a RIP-relative lea.
Anything other than exactly one such site, with no other reference to the
literal, stops the build instead of guessing.
"""

from __future__ import annotations

import hashlib
import re
import struct
import sys
from pathlib import Path

OLD = b"VODKA"
NEW = b"ARAK "
# movl $0x41700000,0x28(%rsp) ... movq $5,0x20(%rsp) ... lea disp32(%rip),%r9
SITE = re.compile(
    rb"\xc7\x44\x24\x28\x00\x00\x70\x41"
    rb"\x48\xc7\x44\x24\x20\x05\x00\x00\x00"
    rb".{0,16}?"
    rb"\x4c\x8d\x0d(.{4})",
    re.S,
)


def sections(d: bytes) -> tuple[int, list[tuple[str, int, int, int, int]]]:
    if d[:2] != b"MZ":
        sys.exit("vodka.exe is not a PE file")
    pe = struct.unpack_from("<I", d, 0x3C)[0]
    if d[pe:pe + 4] != b"PE\0\0":
        sys.exit("vodka.exe is not a PE file")
    count = struct.unpack_from("<H", d, pe + 6)[0]
    opt = struct.unpack_from("<H", d, pe + 20)[0]
    base = struct.unpack_from("<Q", d, pe + 24 + 24)[0]
    out = []
    for i in range(count):
        o = pe + 24 + opt + 40 * i
        name = d[o:o + 8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", d, o + 8)
        out.append((name, va, vsize, raw, rsize))
    return base, out


def retitle(d: bytes) -> bytes:
    base, secs = sections(d)
    text = next((s for s in secs if s[0] == ".text"), None)
    if text is None:
        sys.exit("vodka.exe has no .text section")
    _, tva, _, traw, tsize = text

    def offset(rva: int) -> int | None:
        for _, va, vsize, raw, rsize in secs:
            if va <= rva < va + min(vsize, rsize):
                return raw + rva - va
        return None

    code = d[traw:traw + tsize]
    targets = set()
    for m in SITE.finditer(code):
        end = m.end()
        rva = tva + end + struct.unpack("<i", m.group(1))[0]
        off = offset(rva)
        if off is not None and d[off:off + len(OLD)] == OLD:
            targets.add((rva, off))
    if len(targets) != 1:
        sys.exit(f"expected one overlay title site in vodka.exe, found {len(targets)}")
    rva, off = targets.pop()

    # The literal must have no other user: no other RIP-relative reference and no pointer.
    users = 0
    for i in range(len(code) - 3):
        disp = int.from_bytes(code[i:i + 4], "little", signed=True)
        if rva - 4 <= tva + i + 4 + disp <= rva:
            users += 1
    if users != 1 or (base + rva).to_bytes(8, "little") in d:
        sys.exit(f"the overlay title literal has {users} code references or a pointer; not changing it")

    return d[:off] + NEW + d[off + len(OLD):]


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    path = Path(sys.argv[1])
    before = path.read_bytes()
    after = retitle(before)
    changed = sum(a != b for a, b in zip(before, after))
    if len(after) != len(before) or changed > len(OLD):
        sys.exit("unexpected change size")
    path.write_bytes(after)
    print(f"overlay title VODKA -> ARAK: {changed} bytes changed; "
          f"official {hashlib.sha256(before).hexdigest()} -> {hashlib.sha256(after).hexdigest()}")


if __name__ == "__main__":
    main()
