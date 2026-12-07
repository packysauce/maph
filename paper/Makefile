# paper/Makefile — one command for the paper, one for the proof that nothing drifted.
#
# `make`       collect, render, compile
# `make check` regenerate into .check/ and fail on any byte difference
# `make refs`  resolve every DOI in refs.bib (the only networked target)
# `make watch` rebuild on change

TYPST ?= typst
PYTHON ?= python3

.PHONY: all data check refs watch clean clean-data

all: data
	@mkdir -p out
	$(TYPST) compile paper.typ out/paper.pdf

data:
	$(PYTHON) tools/collect.py
	$(PYTHON) tools/render.py

watch: data
	@mkdir -p out
	$(TYPST) watch paper.typ out/paper.pdf

check:
	rm -rf .check
	$(PYTHON) tools/collect.py --paper paper/.check
	$(PYTHON) tools/render.py --paper paper/.check
	diff -r .check/data data
	diff -r .check/figures figures
	$(TYPST) compile paper.typ .check/paper.pdf
	@echo "check: data/, figures/ and the PDF are current"
	rm -rf .check

refs:
	$(PYTHON) tools/check_refs.py

clean:
	rm -rf out

clean-data:
	rm -rf data figures
