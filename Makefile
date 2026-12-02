.PHONY: tidy fmt fmt-check vet test-unit test-integration test-all check validate \
	build build-release run clean

url ?= example.com

tidy:
	cargo fetch

fmt:
	cargo fmt --all

fmt-check:
	cargo fmt --all -- --check

vet:
	cargo clippy --all-targets --all-features -- -D warnings

test-unit:
	cargo test --lib

test-integration:
	cargo test --test resolve

test-all: test-unit test-integration

check:
	cargo check

validate: tidy fmt fmt-check vet check test-all build

build:
	cargo build

build-release:
	cargo build --release

run:
	cargo run -- $(url)

clean:
	cargo clean
