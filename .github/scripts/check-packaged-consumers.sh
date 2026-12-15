#!/usr/bin/env bash
set -euo pipefail

if [[ $# != 1 || ! -f $1 ]]; then
    echo 'Pass exactly one Cargo package archive.' >&2
    exit 2
fi
archive="$1"
archive_name="${archive##*/}"
package_name="${archive_name%.crate}"
mkdir -p target
workspace="$(mktemp -d target/package-consumers.XXXXXX)"
tar -xf "$archive" -C "$workspace"
mkdir -p "$workspace/standalone/src" "$workspace/framework/src/bin"

cat > "$workspace/standalone/Cargo.toml" <<EOF
[package]
name = "standalone-consumer"
version = "0.0.0"
edition = "2024"

[dependencies]
laravel-rust-jalali = { path = "../$package_name", default-features = false, features = ["serde"] }
serde_json = "1"
EOF
cp "$workspace/$package_name/examples/standalone_json.rs" "$workspace/standalone/src/main.rs"

cat > "$workspace/framework/Cargo.toml" <<EOF
[package]
name = "laravel-consumer"
version = "0.0.0"
edition = "2024"

[dependencies]
laravel-rust-jalali = { path = "../$package_name", features = ["laravel"] }
laravel = { package = "laravel-rust", version = "=0.3.0", default-features = false, features = ["database-sqlite"] }
serde_json = "1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
EOF
cp "$workspace/$package_name/examples/laravel_rest.rs" "$workspace/framework/src/bin/http.rs"
cp "$workspace/$package_name/examples/laravel_sqlite/persistence.rs" "$workspace/framework/src/bin/persistence.rs"

cargo run --manifest-path "$workspace/standalone/Cargo.toml"
cargo run --manifest-path "$workspace/framework/Cargo.toml" --bin http
cargo run --manifest-path "$workspace/framework/Cargo.toml" --bin persistence
