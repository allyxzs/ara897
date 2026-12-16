# ARA 897 — Performance Art
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara897 demo

serve: build
	./bin/ara897 serve

grafico: build
	./bin/ara897 grafico assets/grafico.svg

assets: build
	python3 tools/make_assets.py
	./bin/ara897 grafico assets/grafico.svg

check: test build
	./bin/ara897 demo
	./bin/ara897 roteiro exemplo/performance.json
	./bin/ara897 grafico /tmp/grafico-897.svg
	diff assets/grafico.svg /tmp/grafico-897.svg

clean:
	cargo clean
