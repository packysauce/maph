#!/usr/bin/env python3
"""Tiny deterministic SVG writer. No dependencies, no timestamps, no fonts to install.

Every coordinate goes through `num()` so two runs produce identical bytes.
Text names DejaVu Sans, which Typst ships, so the SVG looks the same everywhere.
"""

from __future__ import annotations

from collections.abc import Callable

INK = "#222222"
MUTED = "#6b6b6b"
RULE = "#d5d5d5"

COLORS = {
    "implemented": ("#3b6ea5", "none"),
    "gap": ("#b0553f", "none"),
    "absent": ("#f1f1f1", "#cfcfcf"),
}

STATE_LABELS = {
    "implemented": "implemented",
    "gap": "impl. + refused",
    "absent": "absent",
}


def num(value: float) -> str:
    text = f"{value:.2f}".rstrip("0").rstrip(".")
    return text or "0"


def esc(text: str) -> str:
    return (
        text.replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
        .replace('"', "&quot;")
    )


def _open(width: float, height: float) -> list[str]:
    return [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{num(width)}" height="{num(height)}" '
        f'viewBox="0 0 {num(width)} {num(height)}" role="img">',
        f'<g font-family="DejaVu Sans, Helvetica, sans-serif" fill="{INK}">',
    ]


def _close(out: list[str]) -> str:
    out.append("</g></svg>")
    return "\n".join(out) + "\n"


def _legend(out: list[str], x: float, y: float, items: list[tuple[str, str]]) -> None:
    cursor = x
    for state, label in items:
        fill, stroke = COLORS[state]
        out.append(
            f'<rect x="{num(cursor)}" y="{num(y - 6)}" width="7" height="7" '
            f'fill="{fill}" stroke="{stroke}" stroke-width="0.6"/>'
        )
        out.append(f'<text x="{num(cursor + 10)}" y="{num(y)}" font-size="7.6" fill="{MUTED}">{esc(label)}</text>')
        cursor += 11 + 4.6 * len(label)


def matrix(
    names: list[str],
    state_of: Callable[[str, str], str],
    *,
    cell: float = 11,
    left: float = 88,
    top: float = 132,
    font: float = 7.4,
) -> str:
    """An n x n grid, one cell per ordered pair."""
    n = len(names)
    width = left + n * cell + 10
    height = top + n * cell + 30
    out = _open(width, height)
    out.append(
        f'<rect x="{num(left - 0.5)}" y="{num(top - 0.5)}" width="{num(n * cell + 0.5)}" '
        f'height="{num(n * cell + 0.5)}" fill="none" stroke="#bbbbbb" stroke-width="0.6"/>'
    )
    for index, name in enumerate(names):
        x = left + index * cell + cell / 2
        out.append(
            f'<text x="{num(x)}" y="{num(top - 12)}" transform="rotate(50 {num(x)} {num(top - 12)})" '
            f'text-anchor="end" font-size="{num(font)}">{esc(name)}</text>'
        )
    for row, left_name in enumerate(names):
        y = top + row * cell + cell / 2 + font / 2.6
        out.append(
            f'<text x="{num(left - 6)}" y="{num(y)}" text-anchor="end" font-size="{num(font)}">'
            f"{esc(left_name)}</text>"
        )
        for column, right_name in enumerate(names):
            state = state_of(left_name, right_name)
            fill, stroke = COLORS[state]
            out.append(
                f'<rect x="{num(left + column * cell)}" y="{num(top + row * cell)}" '
                f'width="{num(cell - 1)}" height="{num(cell - 1)}" '
                f'fill="{fill}" stroke="{stroke}" stroke-width="0.6"/>'
            )
    _legend(
        out,
        8,
        top + n * cell + 18,
        [("implemented", STATE_LABELS["implemented"]), ("gap", STATE_LABELS["gap"]), ("absent", STATE_LABELS["absent"])],
    )
    return _close(out)


def stacked(
    rows: list[dict],
    *,
    width: float = 300,
    height: float = 176,
    left: float = 30,
    top: float = 12,
    bottom: float = 46,
) -> str:
    """One stacked column per row: built / half / not started."""
    plot_width = width - left - 12
    plot_height = height - top - bottom
    total_max = max(sum(row[key] for key in ("built", "half", "not_started")) for row in rows)
    ceiling = ((total_max + 4) // 5) * 5
    out = _open(width, height)
    for tick in range(0, ceiling + 1, 5):
        y = top + plot_height - plot_height * tick / ceiling
        out.append(
            f'<line x1="{num(left)}" y1="{num(y)}" x2="{num(left + plot_width)}" y2="{num(y)}" '
            f'stroke="{RULE}" stroke-width="0.6"/>'
        )
        out.append(
            f'<text x="{num(left - 4)}" y="{num(y + 2.4)}" text-anchor="end" font-size="7" '
            f'fill="{MUTED}">{tick}</text>'
        )
    slot = plot_width / len(rows)
    bar_width = slot * 0.62
    colors = {"built": "#3b6ea5", "half": "#c9a227", "not_started": "#d9d9d9"}
    for index, row in enumerate(rows):
        x = left + index * slot + (slot - bar_width) / 2
        baseline = top + plot_height
        for key in ("built", "half", "not_started"):
            value = row[key]
            if not value:
                continue
            segment = plot_height * value / ceiling
            baseline -= segment
            out.append(
                f'<rect x="{num(x)}" y="{num(baseline)}" width="{num(bar_width)}" '
                f'height="{num(segment)}" fill="{colors[key]}"/>'
            )
        out.append(
            f'<text x="{num(x + bar_width / 2)}" y="{num(top + plot_height + 11)}" '
            f'text-anchor="middle" font-size="7.2">{row["layer"]}</text>'
        )
    out.append(
        f'<text x="{num(left + plot_width / 2)}" y="{num(height - 8)}" text-anchor="middle" '
        f'font-size="7.2" fill="{MUTED}">layer (longest chain beneath a tool)</text>'
    )
    legend_y = top + plot_height + 26
    cursor = left
    for key, label in (("built", "built"), ("half", "half"), ("not_started", "not started")):
        out.append(
            f'<rect x="{num(cursor)}" y="{num(legend_y - 6)}" width="7" height="7" fill="{colors[key]}"/>'
        )
        out.append(f'<text x="{num(cursor + 10)}" y="{num(legend_y)}" font-size="7.4" fill="{MUTED}">{label}</text>')
        cursor += 18 + 4.8 * len(label)
    return _close(out)


def hbars(
    rows: list[dict],
    *,
    width: float = 314,
    row_height: float = 15,
    left: float = 96,
    top: float = 8,
    color: str = "#3b6ea5",
) -> str:
    """Horizontal bars; `rows` carry `module` and `count`."""
    height = top + row_height * len(rows) + 10
    plot_width = width - left - 30
    peak = max(row["count"] for row in rows) or 1
    out = _open(width, height)
    for index, row in enumerate(rows):
        y = top + index * row_height
        out.append(
            f'<text x="{num(left - 5)}" y="{num(y + row_height * 0.66)}" text-anchor="end" '
            f'font-size="7.4">{esc(row["module"])}</text>'
        )
        bar = plot_width * row["count"] / peak
        out.append(
            f'<rect x="{num(left)}" y="{num(y + 3)}" width="{num(bar)}" '
            f'height="{num(row_height - 7)}" fill="{color}"/>'
        )
        out.append(
            f'<text x="{num(left + bar + 4)}" y="{num(y + row_height * 0.66)}" '
            f'font-size="7.2" fill="{MUTED}">{row["count"]}</text>'
        )
    return _close(out)
