# Contributing

Use the Rust 1.99.0 toolchain declared in `rust-toolchain.toml`. Keep inputs validated at public boundaries and add regression coverage for changes to date calculations, timezone transitions, or Laravel integration. For a calendar discrepancy, include both civil dates, a primary or independently transcribed reference, and the versions of the calendar and timezone dependencies.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --no-default-features
cargo test --locked --no-default-features --features serde
cargo test --locked --no-default-features --features laravel
cargo test --locked --all-features
cargo doc --locked --all-features --no-deps
cargo run --locked --example core
cargo run --locked --features serde --example standalone_json
cargo run --locked --features laravel --example laravel_controller
cargo run --locked --features laravel --example laravel_validation
cargo run --locked --features laravel --example laravel_rest
cargo bench --locked --bench conversion
```

The GitHub workflow tests all four combinations on Linux, Windows, and Intel macOS with Rust 1.99 and runs a latest-stable Linux job. Manually dispatch CI with `macos_arm64` to add Apple Silicon coverage when runners are available. Run `cargo audit` to check the locked graph against RustSec.

## Manual release

Verify the manifest version, changelog, CI and dependency audit before publishing. Run `cargo package --locked --all-features` and `cargo publish --locked --all-features --dry-run`. Run the extracted-crate consumers with `.github/scripts/check-packaged-consumers.sh`.
