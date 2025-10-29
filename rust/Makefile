build:
	@cargo build --bin main

check:
	@cargo check

clippy:
	@cargo clippy

docker:
	@docker compose up -d

format:
	@cargo fmt

release:
	@cargo build --bin main --release

run:
	@cargo run --bin main

test:
	@cargo test --lib -- --test-threads=1

test_coverage:
	@cargo llvm-cov --jobs=1

test_coverage_html:
	@cargo llvm-cov --jobs=1 --open

test_coverage_report:
	@cargo llvm-cov report

update:
	@cargo update --verbose

upgrade:
	@rustup update stable
