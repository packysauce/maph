"""Which claims are foundations: their witness makes no call outside the blessed set.

The question a `witness()` answers is "does this hold". If its body only ever does integer arithmetic, comparisons,
indexing and loops, then the answer rests on nothing but arithmetic -- there is no other claim to appeal to and no
helper whose correctness is assumed. That is what "foundation" should mean here, and it is decidable by reading the
body.

Blessed: the operators, `while`/`if`/`match`/`let`, indexing, the assertion macros, and a short list of methods that
are themselves arithmetic (`len`, `is_empty`). Anything else -- `crate::...`, `Self::helper()`, another claim's
`witness()` -- makes the claim a *derived* one, and it should declare `needs` instead.
"""

import re
import sys
import pathlib

SRC = pathlib.Path("/Users/packy/src/proofcarry/crates/proofcarry/src")

BLESSED_CALLS = {
    "panic", "assert", "assert_eq", "assert_ne", "unreachable", "todo",
    "while", "if", "match", "for", "loop", "return", "format", "write",
    "len", "is_empty", "min", "max", "abs", "wrapping_add", "wrapping_mul",
    "div_ceil", "count_ones", "count_zeros", "leading_zeros", "trailing_zeros",
}


def claims():
    for path in sorted(SRC.glob("*.rs")):
        text = path.read_text()
        for m in re.finditer(
            r"#\[math\(((?:[^\[\]]|\[[^\]]*\])*)\)\]\s*\n(?:pub )?(?:struct|enum) (\w+)", text, re.S
        ):
            attr, name = m.group(1), m.group(2)
            if "tool(" in attr or "model = true" in attr:
                continue
            yield path, text, name, attr


def witness_body(text, name):
    m = re.search(r"impl(?:<[^>]*>)? " + name + r"(?:<[^>]*>)? \{(.*?)\n\}", text, re.S)
    if not m:
        return None
    block = m.group(1)
    w = re.search(r"fn witness\([^)]*\)[^{]*\{(.*?)\n    \}", block, re.S)
    return w.group(1) if w else None


def calls_in(body):
    """Every `name(` or `path::name(` in the body, minus the ones that are syntax."""
    found = set()
    for m in re.finditer(r"([A-Za-z_][A-Za-z0-9_]*(?:::[A-Za-z_][A-Za-z0-9_]*)*)\s*(?:::\s*<[^>]*>)?\s*\(", body):
        found.add(m.group(1).split("::")[-1])
    for m in re.finditer(r"([A-Za-z_][A-Za-z0-9_]*)\s*!\s*\(", body):
        found.add(m.group(1))
    return found


def main():
    # Two tiers, because "rests on nothing" and "uses nothing but arithmetic" are different claims.
    #
    #   ★  gold    -- the witness calls no other claim and reaches into no other module: it rests on arithmetic
    #   ★★ diamond -- and every call it makes is on the blessed list: no helper is assumed either
    #
    # A claim whose witness calls another claim's witness is derived, whatever else it does.
    names = {name for _, _, name, _ in claims()}
    gold, diamond, derived, unwritten = [], [], [], []
    for path, text, name, attr in claims():
        body = witness_body(text, name)
        if body is None:
            unwritten.append((path.name, name))
            continue
        mentioned = sorted(c for c in calls_in(body) if c in names and c != name)
        if mentioned:
            derived.append((path.name, name, "calls claim " + ", ".join(mentioned)))
            continue
        if "crate::" in body:
            derived.append((path.name, name, "reaches into crate::"))
            continue
        gold.append(name)
        unblessed = sorted(c for c in calls_in(body) if c not in BLESSED_CALLS)
        if not unblessed:
            diamond.append(name)

    print(f"claims with a witness: {len(gold) + len(derived)}")
    print(f"  ★  gold    rests on no other claim: {len(gold)}")
    print(f"  ★★ diamond gold, and calls nothing but arithmetic: {len(diamond)}")
    print(f"  derived    calls a claim or another module: {len(derived)}")
    if unwritten:
        print(f"  no witness at all:             {len(unwritten)}")
    print()
    print("derived, by what they call:")
    for where, name, why in derived[:20]:
        print(f"  {name:44} {why}")
    print()
    print("★★ diamond (first 30):")
    for name in diamond[:30]:
        print("  ★★", name)
    print()
    print("★ gold (first 30):")
    for name in gold[:30]:
        print("  ★ ", name)


if __name__ == "__main__":
    main()
