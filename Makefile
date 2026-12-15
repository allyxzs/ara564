# ARA 564 — Sindicatos & Associações
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara564 demo

serve: build
	./bin/ara564 serve

grafico: build
	./bin/ara564 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara564 grafico /tmp/grafico-564.svg
	diff assets/grafico.svg /tmp/grafico-564.svg

clean:
	cargo clean
