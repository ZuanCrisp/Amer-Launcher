"""Rebrand the F9 performance overlay in the official vodka.exe: title VODKA -> AMER, V logo -> Amer wine glass.

  python overlay_title.py <vodka.exe>          (rewrites the file in place)

The overlay draws its title from a five-byte string literal ("VODKA") that one
instruction loads. Only those five bytes change, to "AMER " (the trailing space
does not show). No instruction, length or other string changes, so the game
runs the same code as the official release. The literal is found by the code
that draws it: a call that passes the length 5 and the 15 px italic black face
(15.0f = 0x41700000), then loads the literal into r9 with a RIP-relative lea.
Anything other than exactly one such site, with no other reference to the
literal, stops the build instead of guessing.

The logo beside the title is drawn from a constant table of 18 path edges
(each 10 bytes: a u16 kind, 0 = line, 1 = quadratic curve, then four i16
coordinates in the logo's 360 x 363 box). That table is replaced, edge for
edge and byte for byte, with the wine glass of the launcher's
header mark. Again only data changes; the table must be found exactly once.
"""

from __future__ import annotations

import hashlib
import re
import struct
import sys
from pathlib import Path

OLD = b"VODKA"
NEW = b"AMER "
# movl $0x41700000,0x28(%rsp) ... movq $5,0x20(%rsp) ... lea disp32(%rip),%r9
SITE = re.compile(
    rb"\xc7\x44\x24\x28\x00\x00\x70\x41"
    rb"\x48\xc7\x44\x24\x20\x05\x00\x00\x00"
    rb".{0,16}?"
    rb"\x4c\x8d\x0d(.{4})",
    re.S,
)


# The V, as VODKA's crates/larp-overlay/src/widgets.rs has it (GLYPH).
V_GLYPH = [
    (0, 622, 644, 0, 0), (1, 615, 621, 636, 621), (0, 690, 621, 0, 0), (1, 708, 621, 715, 640),
    (0, 766, 780, 0, 0), (0, 825, 655, 0, 0), (1, 852, 585, 916, 612), (1, 929, 619, 922, 632),
    (1, 858, 618, 835, 671), (1, 882, 637, 907, 666), (1, 868, 655, 814, 716), (1, 865, 681, 893, 696),
    (1, 853, 696, 798, 766), (1, 830, 734, 875, 732), (0, 818, 841, 0, 0), (1, 807, 861, 790, 861),
    (0, 749, 861, 0, 0), (1, 721, 861, 708, 831),
]
# The wine glass and its splash: the bowl and stem, then the wine line with one drop joined to
# its crest. One closed path of 18 edges.
WINE_GLYPH = [
    (0, 636, 634, 0, 0), (1, 649, 799, 758, 804), (0, 764, 844, 0, 0), (1, 760, 854, 714, 877),
    (0, 861, 856, 0, 0), (1, 811, 847, 804, 838), (0, 798, 798, 0, 0), (1, 902, 764, 869, 601),
    (0, 849, 603, 0, 0), (0, 855, 659, 0, 0), (1, 816, 683, 787, 630), (0, 768, 558, 0, 0),
    (1, 815, 604, 780, 613), (1, 744, 614, 768, 558), (0, 787, 630, 0, 0), (1, 772, 699, 729, 695),
    (1, 688, 693, 668, 716), (0, 655, 631, 0, 0),
]


def table(edges: list[tuple[int, int, int, int, int]]) -> bytes:
    return b"".join(struct.pack("<Hhhhh", *e) for e in edges)


def relogo(d: bytes) -> bytes:
    old, new = table(V_GLYPH), table(WINE_GLYPH)
    assert len(old) == len(new) == 180
    found = d.count(old)
    if found != 1:
        sys.exit(f"expected one overlay V logo table in vodka.exe, found {found}")
    return d.replace(old, new)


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
        # A RIP-relative operand always follows a ModRM byte with mod = 00 and rm = 101. Other
        # bytes that happen to add up (v0.9.0: the middle of a jne) are not references.
        if rva - 4 <= tva + i + 4 + disp <= rva and i and code[i - 1] & 0xC7 == 0x05:
            users += 1
    if users != 1 or (base + rva).to_bytes(8, "little") in d:
        sys.exit(f"the overlay title literal has {users} code references or a pointer; not changing it")

    return d[:off] + NEW + d[off + len(OLD):]


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    path = Path(sys.argv[1])
    before = path.read_bytes()
    after = relogo(retitle(before))
    changed = sum(a != b for a, b in zip(before, after))
    if len(after) != len(before) or changed > len(OLD) + 180:
        sys.exit("unexpected change size")
    path.write_bytes(after)
    print(f"overlay title VODKA -> AMER and V logo -> Amer wine glass: {changed} bytes changed; "
          f"official {hashlib.sha256(before).hexdigest()} -> {hashlib.sha256(after).hexdigest()}")


if __name__ == "__main__":
    main()
