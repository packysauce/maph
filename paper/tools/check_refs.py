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
    request = urllib.request.Request(url, headers={"User-Agent": "proofcarry-paper/0.1"})
    try:
        with urllib.request.urlopen(request, timeout=20) as response:
            payload = json.loads(response.read().decode("utf-8"))
        return payload.get("responseCode") == 1
    except (urllib.error.URLError, TimeoutError, json.JSONDecodeError):
        return False


def main() -> int:
    text = BIB.read_text(encoding="utf-8")
    blocks = re.findall(r"@\w+\{([^,]+),(.*?)\n\}", text, re.S)
    dois = re.findall(r"doi\s*=\s*\{([^}]+)\}", text)

    failures = 0
    for doi in dois:
        ok = resolve(doi)
        print(("ok   " if ok else "FAIL ") + doi)
        failures += 0 if ok else 1

    print(f"\n{len(dois) - failures}/{len(dois)} DOIs resolved")

    without = [name.strip() for name, body in blocks if "doi" not in body]
    if without:
        print(f"{len(without)} entries have no DOI and need a human check:")
        for name in without:
            print("  - " + name)

    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
