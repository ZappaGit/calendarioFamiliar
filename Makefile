.PHONY: verify

verify:
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings
	cargo test
	@echo VERIFY OK
