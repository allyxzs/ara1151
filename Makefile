.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1151 demo
serve: build
	./bin/ara1151 serve
grafico: build
	./bin/ara1151 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1151 grafico /tmp/ara1151-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1151-grafico-check.svg
	./bin/ara1151 demo > /dev/null
	./bin/ara1151 assess exemplo/guia.json > /dev/null
clean:
	cargo clean
