build:
	@cargo build --bin main

check:
	@cargo check

clippy:
	@cargo clippy

coverage:
	@cargo llvm-cov -j=1

coverage_report_browser:
	@cargo llvm-cov --open

coverage_report_stdout:
	@cargo llvm-cov report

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

update:
	@cargo update --verbose

upgrade:
	@rustup update stable
