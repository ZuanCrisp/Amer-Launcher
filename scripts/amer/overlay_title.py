"""Put Amer's name and wine glass on the panels of the official game program: F9, and the foot of F10.

  python overlay_title.py <vodka.exe>          (rewrites the file in place)

Only data changes, byte for byte in place: no instruction, length or other string, so the game runs the same
code as the official release.

- F9 draws its title from a 15-byte string literal ("Vodka Continued") that one instruction loads. It becomes
  "AMER" and spaces, which do not show. The literal is found by the code that draws it: a call that passes the
  length 15 and the 14.5 px heading face (14.5f = 0x41680000), then loads the literal into r9 with a RIP-relative
  lea. Anything other than exactly one such site, with no other reference to the literal, stops the build.
- F10 ends with the text "Vodka Continued {version}", kept as a format template: its length (16), the words and the
  mark of the argument. Words of the same length take their place.
- The logo beside the title is drawn from a constant table of 18 path edges (each 10 bytes: a u16 kind, 0 = line,
  1 = quadratic curve, then four i16 coordinates in the logo's 360 x 363 box). It is replaced, edge for edge, with
  the wine glass. Its evening-sky tile and the small plus are drawn by code, so they stay.
"""

from __future__ import annotations

import hashlib
import re
import struct
import sys
from pathlib import Path

OLD = b"Vodka Continued"
NEW = b"AMER".ljust(len(OLD))
FOOT_OLD = b"\x10Vodka Continued \xc0\x00"
FOOT_NEW = b"\x10" + "AMER · version ".encode("utf-8") + b"\xc0\x00"
# movl $0x41680000,0x28(%rsp) ... movq $15,0x20(%rsp) ... lea disp32(%rip),%r9
SITE = re.compile(
    rb"\xc7\x44\x24\x28\x00\x00\x68\x41"
    rb".{0,16}?"
    rb"\x48\xc7\x44\x24\x20\x0f\x00\x00\x00"
    rb".{0,16}?"
    rb"\x4c\x8d\x0d(.{4})",
    re.S,
)


# The V, as crates/larp-overlay/src/widgets.rs has it (LETTER).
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


def refoot(d: bytes) -> bytes:
    assert len(FOOT_OLD) == len(FOOT_NEW)
    found = d.count(FOOT_OLD)
    if found != 1:
        sys.exit(f"expected one F10 name in vodka.exe, found {found}")
    return d.replace(FOOT_OLD, FOOT_NEW)


def rename(d: bytes) -> bytes:
    """All of it, for prepare.py, package_linux.py and verify-release.sh."""
    return refoot(relogo(retitle(d)))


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
    after = rename(before)
    changed = sum(a != b for a, b in zip(before, after))
    if len(after) != len(before) or changed > len(OLD) + len(FOOT_OLD) + 180:
        sys.exit("unexpected change size")
    path.write_bytes(after)
    print(f"F9 and F10 say AMER, V logo -> Amer wine glass: {changed} bytes changed; "
          f"official {hashlib.sha256(before).hexdigest()} -> {hashlib.sha256(after).hexdigest()}")


if __name__ == "__main__":
    main()
