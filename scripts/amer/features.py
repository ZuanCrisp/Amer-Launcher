#!/usr/bin/env python3
"""Which of Amer's add-ons does the upstream launcher bring itself?

  features.py --name Tequila --mine kerosene,truekeys --theirs discord <folder with the launcher's source>

Amer adds a thing only when upstream does not have it: Tequila has its own Discord presence, so Amer Tequila brings none.
This looks in the source of each new release, prints a table for the run's summary, and warns when that has changed. It
never stops a build. The same file is on the branches vodka, lmb and tequila.
"""
import argparse
import os
import re
import sys
from pathlib import Path

# What the launcher's code says when it does the thing itself, not when it only knows of it.
SIGNS = {
    "discord": ("Discord Rich Presence", r"discord-ipc"),
    "kerosene": ("Kerosene", r"ACDevkit/Kerosene/releases|include_bytes!\([^)]*Kerosene"),
    "truekeys": ("TrueKeys", r"FiveNine/truekeys/releases|\"truekeys\.exe\""),
    "vise": ("VISE", r"vise-bundle\.json"),  # its whole bundle; Vodka's Quit Game takes one part of it
    "emotes": ("VI Emotes", r"skicarver522/VI-Emotes"),
    "ironman": ("Iron Man (VIronMan)", r"ApolloVulpez/VIronMan"),
}
CODE = {".rs", ".ts", ".js", ".json"}
SKIP = {"node_modules", "target", "dist", "tests", "locales", ".git"}


def found(folder):
    texts = []
    for where, folders, files in os.walk(folder):
        folders[:] = [f for f in folders if f not in SKIP]
        for file in files:
            if Path(file).suffix in CODE and "test" not in file:
                texts.append((Path(where) / file).read_text(encoding="utf-8", errors="replace"))
    if not texts:
        raise SystemExit(f"no source in {folder}")
    return {key for key, (_, sign) in SIGNS.items() if any(re.search(sign, text) for text in texts)}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("folder", type=Path)
    parser.add_argument("--name", required=True)
    parser.add_argument("--mine", default="")
    parser.add_argument("--theirs", default="")
    args = parser.parse_args()
    mine, theirs = (set(filter(None, text.split(","))) for text in (args.mine, args.theirs))
    if unknown := (mine | theirs) - set(SIGNS):
        raise SystemExit(f"unknown add-on: {', '.join(sorted(unknown))}")
    now = found(args.folder)
    print("| Fitur | Dari siapa |\n| --- | --- |")
    for key, (label, _) in SIGNS.items():
        if key in now and key in mine:
            print(f"| {label} | ⚠️ {args.name} sekarang punya sendiri, tambahan Amer jadi dobel |")
            print(f"::warning::{args.name} now has {label} itself: take Amer's out (AGENTS.md)", file=sys.stderr)
        elif key in now:
            print(f"| {label} | bawaan {args.name}, Amer tidak menambah |")
        elif key in mine:
            print(f"| {label} | ditambahkan Amer |")
        elif key in theirs:
            print(f"| {label} | ⚠️ tidak ada lagi di {args.name} |")
            print(f"::warning::{args.name} no longer has {label} itself: Amer can add it (AGENTS.md)", file=sys.stderr)


if __name__ == "__main__":
    main()
