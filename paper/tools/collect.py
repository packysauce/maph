#!/usr/bin/env python3
"""Collect the paper's facts from artefacts the crate already writes.

Reads the generated report, the fuzz report, the toolbox graph, the route table,
and the sources. Writes `paper/data/facts.json` and exact code excerpts.

Nothing here is typed by hand. If a section is missing, this fails loudly and
names it — a paper that quietly drops a table is worse than a build that stops.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
from html.parser import HTMLParser
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PAPER = ROOT / "paper"
DATA = PAPER / "data"
LISTINGS = DATA / "listings"
# Inputs are source, not output: a --paper run writes elsewhere, but the fit
# report being read is always the one in the real tree.
INPUTS = PAPER / "inputs"

STAT_KEYS = {
    "claims checked (callable)": "claims_checked",
    "generic, checked where instantiated": "generic_claims",
    "claims reaching Lean": "claims_reaching_lean",
    "claims registered": "claims_registered",
    "composed types": "composed_types",
    "mirrors registered": "mirrors_registered",
    "refused on purpose": "refused_on_purpose",
    "silent holes": "silent_holes",
    "types in the graph": "types_in_graph",
    "verdict mirrors (function claims)": "verdict_mirrors",
    "vocabulary, not checks": "vocabulary_not_checks",
    "unit products implemented": "unit_products",
    "unnamed gaps": "unnamed_gaps",
}

# name, file, anchor, doc lines above the anchor
EXCERPTS = [
    ("claims_false", "crates/maph/src/logic/claims.rs", "pub enum False", 4),
    ("coins_change", "crates/maph/src/number/coins.rs", "pub const fn change", 0),
    ("payable_impl", "crates/maph/src/number/coins.rs", "impl<const N: usize> Payable<N> {", 0),
    (
        "bertrand_witness",
        "examples/bertrand_bounded/src/lib.rs",
        "pub const fn witness(k: usize)",
        2,
    ),
    ("su3_clock", "crates/maph/src/structure/su3.rs", "fn the_clock_and_shift_matrices_are_in_s_u3()", 8),
    ("turn_exact", "crates/maph/src/geometry/turn.rs", "fn the_quarter_turns_are_exact()", 2),
]

# Section headings in docs/report.html. A missing one is a hard failure, because
# a silently empty table is a paper that lies by omission.
SECTIONS = [
    "Quick hits",
    "Burndown",
    "The unit algebra",
    "Names the arithmetic cannot separate",
    "The type graph",
    "What `maph` can do",
    "Claims that name a source",
    "Claims by subject",
    "Claims that reach Lean",
    "Claims with a callable mirror, and their damaged siblings",
    "The toolbox",
    "The function nodes",
]


class Report(HTMLParser):
    """Read the generated report into sections of rows, plus the stat cards.

    The markup is produced by `maph report`, so it is regular: one `<h2>` per
    section, one `<tr>` per row, `<td>` for data and `<th>` for headers.
    """

    def __init__(self) -> None:
        super().__init__(convert_charrefs=True)
        self.section: str | None = None
        self.sections: dict[str, list[list[str]]] = {}
        self.stats: dict[str, int] = {}
        self._h2: list[str] | None = None
        self._row: list[str] | None = None
        self._cell: list[str] | None = None
        self._stat: dict[str, str] | None = None
        self._field: str | None = None

    def handle_starttag(self, tag, attrs):  # noqa: D401 - HTMLParser interface
        attributes = dict(attrs)
        if tag == "h2":
            self._h2 = []
        elif tag == "div" and attributes.get("class") == "stat":
            self._stat = {"n": "", "l": ""}
        elif tag == "span" and self._stat is not None:
            if attributes.get("class") in {"n", "l"}:
                self._field = attributes["class"]
        elif tag == "tr":
            self._row = []
        elif tag == "td":
            self._cell = []
        elif tag == "th":
            self._cell = None

    def handle_data(self, data):
        if self._h2 is not None:
            self._h2.append(data)
        if self._stat is not None and self._field:
            self._stat[self._field] += data
        if self._cell is not None:
            self._cell.append(data)

    def handle_endtag(self, tag):
        if tag == "h2" and self._h2 is not None:
            self.section = "".join(self._h2).strip()
            self.sections.setdefault(self.section, [])
            self._h2 = None
        elif tag == "div" and self._stat is not None:
            label = " ".join(self._stat["l"].split())
            number = "".join(self._stat["n"].split())
            if label and number:
                try:
                    self.stats[label] = int(number)
                except ValueError:
                    # Some figures are sentences, not counts: "0 of 11 crate mirrors",
                    # "2: HasPrimeBetween, ...". Keep the text; the paper reads the
                    # numeric keys by name and ignores the rest.
                    self.stats[label] = number
            self._stat = None
            self._field = None
        elif tag == "td" and self._cell is not None:
            self._row.append(" ".join("".join(self._cell).split()))
            self._cell = None
        elif tag == "tr" and self._row is not None:
            if self._row and self.section:
                self.sections[self.section].append(self._row)
            self._row = None


def read_report(path: Path) -> Report:
    parser = Report()
    parser.feed(path.read_text(encoding="utf-8"))
    parser.close()
    return parser


def section(parser: Report, name: str) -> list[list[str]]:
    if name not in parser.sections:
        raise SystemExit(f"collect: docs/report.html has no section {name!r}")
    return parser.sections[name]


def grid_of(rows: list[list[str]]) -> dict[str, object]:
    cells = [
        {"left": row[0], "right": row[1], "product": row[2], "state": row[3]}
        for row in rows
        if len(row) >= 4
    ]
    states: dict[tuple[str, str], set[str]] = {}
    for cell in cells:
        states.setdefault((cell["left"], cell["right"]), set()).add(cell["state"])
    names = sorted({cell["left"] for cell in cells} | {cell["right"] for cell in cells})
    merged = []
    for (left, right), seen in sorted(states.items()):
        if seen == {"implemented"}:
            state = "implemented"
        elif seen == {"refused"}:
            state = "refused"
        elif "implemented" in seen and "refused" in seen:
            state = "gap"
        else:
            state = sorted(seen)[0]
        merged.append({"left": left, "right": right, "state": state})
    return {
        "names": names,
        "product_rows": len(cells),
        "implemented_rows": sum(1 for cell in cells if cell["state"] == "implemented"),
        "refused_rows": sum(1 for cell in cells if cell["state"] == "refused"),
        "cells": merged,
    }


def toolbox_layers(path: Path) -> dict[str, object]:
    layers: dict[int, dict[str, int]] = {}
    current: int | None = None
    for line in path.read_text(encoding="utf-8").splitlines():
        layer = re.search(r"subgraph layer(\d+)", line)
        if layer:
            current = int(layer.group(1))
            layers.setdefault(current, {"whole": 0, "part": 0, "untouched": 0, "unnamed": 0})
            continue
        state = re.search(r":::(\w+)", line)
        if state and current is not None:
            layers[current][state.group(1)] += 1
    return {
        "count": len(layers),
        "layers": [
            {
                "layer": index,
                "built": counts["whole"],
                "half": counts["part"],
                "not_started": counts["untouched"] + counts["unnamed"],
            }
            for index, counts in sorted(layers.items())
        ],
    }


def routes(path: Path) -> list[dict[str, str]]:
    out = []
    for line in path.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        claim, _, route = line.partition(":")
        out.append({"claim": claim.strip(), "route": route.strip()})
    return out


def refusal_counts(source: Path) -> dict[str, object]:
    by_module = []
    total = 0
    for path in sorted(source.rglob("*.rs")):
        count = path.read_text(encoding="utf-8").count("```compile_fail")
        if count:
            module = path.relative_to(source).with_suffix("").as_posix()
            by_module.append({"module": module, "count": count})
            total += count
    by_module.sort(key=lambda row: (-row["count"], row["module"]))
    return {
        "total": total,
        "modules_with_refusals": len(by_module),
        "by_module": by_module,
    }


def module_totals(source: Path) -> dict[str, int]:
    files = sorted(source.rglob("*.rs"))
    return {
        "files": len(files),
        "lines": sum(len(path.read_text(encoding="utf-8").splitlines()) for path in files),
    }


def dialect_traits(source: Path) -> dict[str, object]:
    """The renderer pile, counted from the traits rather than listed by hand.

    A **dialect trait** is one whose body takes already-visited children and gives back an `Output` -- the
    `children: &[Self::Output]` (or `visited: Vec<Self::Output>`) signature that makes a fold a fold. That definition
    is the census: a trait joins the pile by having that parameter and leaves when it does not, so the number cannot
    go stale behind a list somebody forgot. `ToNode` (returns a `Source`) and `ToShaderNode` (a const row) are
    deliberately outside it, because they are builders and not dialects -- and so is every typestate trait that
    happens to declare a `type Output`, which is what the first draft of this function counted.
    """
    pattern = re.compile(r"pub trait (\w+)\s*\{")
    found: dict[str, str] = {}
    for path in sorted(source.rglob("*.rs")):
        text = path.read_text(encoding="utf-8")
        for match in pattern.finditer(text):
            body = text[match.end() :]
            end = body.find("\n}")
            if end == -1:
                continue
            body = body[:end]
            if "Self::Output" in body and ("children" in body or "visited" in body):
                found[match.group(1)] = path.relative_to(source).with_suffix("").as_posix()

    impls: dict[str, int] = {name: 0 for name in found}
    for path in sorted(source.rglob("*.rs")):
        text = path.read_text(encoding="utf-8")
        for name in found:
            impls[name] += len(re.findall(rf"\b{name}\b for ", text))

    rows = [
        {"trait": name, "module": module, "impls": impls[name]}
        for name, module in sorted(found.items(), key=lambda row: (-impls[row[0]], row[0]))
    ]
    return {"traits": len(rows), "impls": sum(impls.values()), "rows": rows}


def core_totals(source: Path) -> dict[str, object]:
    """The part you have to trust: claims, numbers, ordering."""
    names = {
        "claims": "logic/claims.rs",
        "binary": "number/binary.rs",
        "order": "number/order.rs",
    }
    lines = {
        name: len((source / path).read_text(encoding="utf-8").splitlines())
        for name, path in names.items()
    }
    return {"files": list(names.values()), "lines": lines, "total": sum(lines.values())}


def excerpt(lines: list[str], anchor: str, doc_lines: int) -> tuple[list[str], int, int]:
    """A complete item starting at `anchor` (plus some doc comment above it).

    Ends at the brace that closes the item, or at a `;` when the item has no
    body. Crude on purpose: the seven excerpts are chosen to be brace-balanced
    and free of braces inside strings.
    """
    index = next((i for i, line in enumerate(lines) if anchor in line), None)
    if index is None:
        raise SystemExit(f"collect: anchor {anchor!r} not found")
    start = index
    cursor = index - 1
    while doc_lines and cursor >= 0:
        stripped = lines[cursor].lstrip()
        if not stripped.startswith(("///", "#[", "//")):
            break
        start = cursor
        doc_lines -= 1
        cursor -= 1
    depth = 0
    seen = False
    end = index
    for cursor in range(index, len(lines)):
        for char in lines[cursor]:
            if char == "{":
                depth += 1
                seen = True
            elif char == "}":
                depth -= 1
        if seen and depth <= 0:
            end = cursor
            # A macro invocation closes with `});` on the following line; the item is
            # not over until that semicolon.
            if end + 1 < len(lines):
                following = lines[end + 1].strip()
                if following.endswith(";") and following[:1] in (")", "}"):
                    end += 1
            break
        if not seen and lines[cursor].rstrip().endswith(";"):
            end = cursor
            break
    else:
        end = min(index + 40, len(lines) - 1)
    return lines[start : end + 1], start + 1, end + 1


def write_listings() -> list[dict[str, object]]:
    LISTINGS.mkdir(parents=True, exist_ok=True)
    meta = []
    wanted = {name for name, _, _, _ in EXCERPTS}
    for stale in LISTINGS.glob("*.txt"):
        if stale.stem not in wanted:
            stale.unlink()
    for name, relative, anchor, doc_lines in EXCERPTS:
        path = ROOT / relative
        taken, start, end = excerpt(path.read_text(encoding="utf-8").splitlines(), anchor, doc_lines)
        text = "\n".join(taken) + "\n"
        (LISTINGS / f"{name}.txt").write_text(text, encoding="utf-8")
        meta.append(
            {
                "name": name,
                "source": relative,
                "start": start,
                "end": end,
                "sha256": hashlib.sha256(text.encode("utf-8")).hexdigest(),
            }
        )
    return meta




def audit() -> dict[str, object]:
    """The independent audit of the claims, read from `inputs/audit.json`.

    Recorded by hand from a review run against one commit. The counts are checked
    for internal consistency: the verdicts have to account for every claim examined.
    """
    path = INPUTS / "audit.json"
    if not path.exists():
        raise SystemExit("collect: paper/inputs/audit.json is missing")
    report = json.loads(path.read_text(encoding="utf-8"))
    accounted = sum(report[key] for key in ("true", "vacuous", "overclaimed", "stated_wrong", "unchecked"))
    if accounted != report["examined"]:
        raise SystemExit(
            f"collect: audit verdicts sum to {accounted} against {report['examined']} examined"
        )
    return {**report, "share_biting": round(report["true"] / report["examined"], 3)}

def case_study() -> dict[str, object]:
    """The fit-report numbers, read from `inputs/fit.json` and checked for consistency.

    Every number here was typed once, off a Quartus report. This function is what stops
    it being typed a second time, and the checks are what stop a transcription slip from
    becoming a claim: the shape rows are summed and compared against the count the
    report gives, and a disagreement is reported rather than smoothed.
    """
    path = INPUTS / "fit.json"
    if not path.exists():
        raise SystemExit("collect: paper/inputs/fit.json is missing")
    fit = json.loads(path.read_text(encoding="utf-8"))

    rows = sum(shape["paths"] for shape in fit["shapes"])
    stated = fit["reported_paths"]
    if rows != stated:
        print(
            f"collect: fit.json shapes sum to {rows} against a stated {stated}; "
            "the paper prints both rather than choosing"
        )

    provenance = fit["provenance"]
    clock = provenance["clock_ns"]
    for shape in fit["shapes"]:
        if shape["worst_ns"] > 0:
            raise SystemExit(f"collect: {shape['shape']} has positive slack, so it is not violated")

    return {
        "provenance": provenance,
        "shapes": fit["shapes"],
        "shape_rows": rows,
        "reported_paths": stated,
        "congestion": fit["congestion"],
        "distinct_cells": fit["distinct_cells"],
        "memberships": fit["memberships"],
        "routing": fit["routing"],
        "worst_carries_everything": max(
            entry["paths"] for entry in fit["congestion"]
        ) == stated,
        "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
    }

def main() -> None:
    options = argparse.ArgumentParser(description=__doc__)
    options.add_argument("--paper", default="paper", help="paper directory, relative to the repo root")
    args = options.parse_args()
    global PAPER, DATA, LISTINGS
    PAPER = ROOT / args.paper
    DATA = PAPER / "data"
    LISTINGS = DATA / "listings"

    parser = read_report(ROOT / "docs" / "report.html")

    stats = {}
    for label, key in STAT_KEYS.items():
        if label not in parser.stats:
            raise SystemExit(f"collect: docs/report.html has no stat {label!r}")
        stats[key] = parser.stats[label]

    fuzz_raw = json.loads((ROOT / "fuzz" / "report.json").read_text(encoding="utf-8"))
    fuzz = [
        {
            "claim": entry["claim"],
            "checked": entry["checked"],
            "killed": [
                {"mutant": mutant, "witness": witness}
                for mutant, witness in entry["killed"].items()
            ],
            "survivors": entry["survivors"],
        }
        for entry in fuzz_raw["claims"].values()
    ]
    fuzz.sort(key=lambda entry: entry["claim"])

    source = ROOT / "crates" / "maph" / "src"
    facts = {
        "generated_by": "paper/tools/collect.py",
        "stats": stats,
        "modules": module_totals(source),
        "dialects": dialect_traits(source),
        "core": core_totals(source),
        "refusals": refusal_counts(source),
        "units": grid_of(section(parser, "The unit algebra")),
        "units_collisions": [
            {"a": row[0], "b": row[1], "why": row[2]}
            for row in section(parser, "Names the arithmetic cannot separate")
            if len(row) >= 3
        ],
        "toolbox": {
            **toolbox_layers(ROOT / "docs" / "toolbox-graph.mmd"),
            "tools": [
                {"number": row[0], "tool": row[1], "have": row[2], "needs": row[3]}
                for row in section(parser, "The toolbox")
                if len(row) >= 4
            ],
        },
        "functions": {
            "total": len(section(parser, "The function nodes")),
            "nodes": [
                {
                    "function": row[0],
                    "takes": row[1],
                    "returns": row[2],
                    "rests_on": [] if row[3] == "-" else [name.strip() for name in row[3].split(",")],
                }
                for row in section(parser, "The function nodes")
                if len(row) >= 4
            ],
        },
        "routes": routes(ROOT / "sources" / "claims.txt"),
        "subjects": [
            {"subject": row[0], "claims": int(row[1]), "modules": int(row[2])}
            for row in section(parser, "Claims by subject")
            if len(row) >= 3
        ],
        "lean": [
            {"claim": row[0], "proof": row[1]}
            for row in section(parser, "Claims that reach Lean")
            if len(row) >= 2
        ],
        "mirrors": [
            {"claim": row[0], "faults": int(row[1]), "labels": row[2]}
            for row in section(parser, "Claims with a callable mirror, and their damaged siblings")
            if len(row) >= 3
        ],
        "citations": [
            {"claim": row[0], "authors": row[1], "year": row[2], "title": row[3], "venue": row[4]}
            for row in section(parser, "Claims that name a source")
            if len(row) >= 5
        ],
        "fuzz": fuzz,
        "case_study": case_study(),
        "audit": audit(),
        "burndown": [
            {"state": row[0], "count": int(row[1].split()[0]), "total": int(row[1].split()[-1])}
            for row in section(parser, "Burndown")
            if len(row) >= 2
        ],
        "verbs": [
            {"verb": row[0], "what": row[1]}
            for row in section(parser, "What `maph` can do")
            if len(row) >= 2
        ],
        "quick_hits": [
            {"check": row[0], "target": row[1], "now": row[2], "state": row[3]}
            for row in section(parser, "Quick hits")
            if len(row) >= 4
        ],
    }
    facts["listings"] = write_listings()

    DATA.mkdir(parents=True, exist_ok=True)
    out = json.dumps(facts, indent=2, sort_keys=True, ensure_ascii=False) + "\n"
    (DATA / "facts.json").write_text(out, encoding="utf-8")

    print(f"collect: {DATA / 'facts.json'} ({len(out)} bytes)")
    print(
        "collect: "
        f"{stats['claims_registered']} claims, "
        f"{facts['modules']['files']} modules, "
        f"{facts['refusals']['total']} compile_fail blocks, "
        f"{len(facts['citations'])} named sources, "
        f"{len(facts['listings'])} listings"
    )


if __name__ == "__main__":
    main()
