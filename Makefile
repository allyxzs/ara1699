.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1699 demo
serve: build
	./bin/ara1699 serve
grafico: build
	./bin/ara1699 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1699 grafico assets/.grafico-check.svg
	diff assets/grafico.svg assets/.grafico-check.svg
	rm -f assets/.grafico-check.svg
	./bin/ara1699 demo > /dev/null
	./bin/ara1699 search exemplo/search.json > /dev/null
clean:
	cargo clean
