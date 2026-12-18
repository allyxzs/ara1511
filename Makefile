.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1511 demo
serve: build
	./bin/ara1511 serve
grafico: build
	./bin/ara1511 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1511 grafico /tmp/ara1511-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1511-grafico-check.svg
	./bin/ara1511 demo > /dev/null
	./bin/ara1511 track exemplo/reembolsos.json > /dev/null
clean:
	cargo clean
