#!/usr/bin/env python3
"""Resolve every DOI in refs.bib. Networked, and deliberately not part of `make`.

Uses the DOI handle API rather than Crossref, because an arXiv DOI is registered
with DataCite and Crossref will not answer for it. A handle either exists or it
does not; retraction is a separate question and not something this can check.

Entries without a DOI are reported and do not fail the run. They are the ones a
human has to look at before submission.
"""

from __future__ import annotations

import json
import re
import sys
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BIB = ROOT / "paper" / "refs.bib"


def resolve(doi: str) -> bool:
    url = "https://doi.org/api/handles/" + urllib.parse.quote(doi)
    request = urllib.request.Request(url, headers={"User-Agent": "maph-paper/0.1"})
    try:
        with urllib.request.urlopen(request, timeout=20) as response:
            payload = json.loads(response.read().decode("utf-8"))
        return payload.get("responseCode") == 1
    except (urllib.error.URLError, TimeoutError, json.JSONDecodeError):
        return False


def resolves_arxiv(identifier: str) -> bool:
    """Ask arXiv for the id. An id that no longer answers is a dead citation."""
    url = "http://export.arxiv.org/api/query?id_list=" + urllib.parse.quote(identifier)
    request = urllib.request.Request(url, headers={"User-Agent": "maph-paper/0.1"})
    try:
        with urllib.request.urlopen(request, timeout=25) as response:
            body = response.read().decode("utf-8", "replace")
    except (urllib.error.URLError, TimeoutError):
        return False
    head, _, rest = body.partition("<entry>")
    return bool(rest) and "Error" not in head[-300:]


def main() -> int:
    text = BIB.read_text(encoding="utf-8")
    blocks = re.findall(r"@\w+\{([^,]+),(.*?)\n\}", text, re.S)

    failures = 0
    checked = 0
    for name, body in blocks:
        key = name.strip()
        doi = re.search(r"doi\s*=\s*\{([^}]+)\}", body)
        eprint = re.search(r"eprint\s*=\s*\{([^}]+)\}", body)
        if doi:
            ok = resolve(doi.group(1))
            label = doi.group(1)
        elif eprint:
            ok = resolves_arxiv(eprint.group(1))
            label = "arXiv:" + eprint.group(1)
        else:
            print("SKIP " + key + " (no doi or eprint)")
            continue
        checked += 1
        print(("ok   " if ok else "FAIL ") + f"{key:26s} {label}")
        failures += 0 if ok else 1

    print(f"\n{checked - failures}/{checked} entries resolved")

    cited = set()
    for source in sorted((ROOT / "paper").glob("sections/*.typ")) + [ROOT / "paper" / "paper.typ"]:
        cited |= set(re.findall(r"@([A-Za-z][A-Za-z0-9]*)", source.read_text(encoding="utf-8")))
    keys = {name.strip() for name, _ in blocks}
    unused = sorted(keys - cited)
    if unused:
        print(f"{len(unused)} entries resolve but are not cited, so Typst does not print them:")
        for name in unused:
            print("  - " + name)

    without = [
        name.strip()
        for name, body in blocks
        if "doi" not in body and "eprint" not in body
    ]
    if without:
        print(f"{len(without)} entries carry neither a DOI nor an arXiv id:")
        for name in without:
            print("  - " + name)

    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
