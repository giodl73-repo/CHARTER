#!/usr/bin/env bash
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
name="$1"
case "$name" in
    vtrace) revision=c2917169cf14c231324735485122e41bdadd49ac ;;
    scenarium) revision=998fd0fcac316f5759ea5e2976a7a5fc68198a4d ;;
    rune) revision=b5dfd95bceb0380bb0f9dc84ffdb10deb49df98a ;;
    *) echo "Unknown CHARTER workbench: $name" >&2; exit 1 ;;
esac

tree="$(git rev-parse "HEAD:projects/$name")"
owner="$(git rev-parse HEAD)"
release_tree="$(git rev-parse "$revision^{tree}")"
qualify_owned_vtrace=false
# Exact RUNE source tree with the shared replay implementation and source preview.
reviewed_rune_replay_tree=3d0c9c80e06b41262478183a23fdab2b1d504dcd
if [[ "$name" == vtrace && "$tree" != "$release_tree" ]]; then
    # The archived browser package has its own exact-source replay contract.
    # Qualify the reviewed native validator and role metadata together.
    reviewed_tree=e5edc9624843bebaef6054a911798c44806a3a4e
    if [[ "$tree" != "$reviewed_tree" ]]; then
        echo "Unqualified CHARTER VTRACE tree: $tree (reviewed: $reviewed_tree)" >&2
        exit 1
    fi
    qualify_owned_vtrace=true
elif [[ "$name" == scenarium && "$tree" != "$release_tree" ]] ||
    [[ "$name" == rune && (
        "$tree" == 8f5b0065a734fb4b39791bf2d0273e639f885ecc ||
        "$tree" == 73176ea29d70e43c48cfbdf260b3d6b5aa7327a1 ||
        "$tree" == "$reviewed_rune_replay_tree"
    ) ]]; then
    if [[ "$name" == scenarium ]]; then
        expected=$'Cargo.toml\ntests/browser/launcher-readiness.spec.js\nweb/adapter/Cargo.toml\nweb/app.js'
        test "$(git diff --name-only "$release_tree" "$tree")" = "$expected"
    fi
    date="$(git show -s --format=%cI "$owner")"
    revision="$(printf '%s source from CHARTER revision %s\n' "${name^^}" "$owner" |
        GIT_AUTHOR_NAME='CHARTER Pages' GIT_COMMITTER_NAME='CHARTER Pages' \
        GIT_AUTHOR_EMAIL='charter-pages@example.invalid' GIT_COMMITTER_EMAIL='charter-pages@example.invalid' \
        GIT_AUTHOR_DATE="$date" GIT_COMMITTER_DATE="$date" \
        git commit-tree "$tree" -p "$revision")"
    test "$(git rev-parse "$revision^{tree}")" = "$tree"
elif [[ "$tree" != "$release_tree" ]]; then
    echo "$name source tree $tree differs from release pin $release_tree" >&2
    exit 1
fi
source_dir="$RUNNER_TEMP/$name-source"
git worktree add --detach "$source_dir" "$revision"
cd "$source_dir"
export CARGO_TARGET_DIR="$RUNNER_TEMP/$name-target"
export RUSTUP_TOOLCHAIN=1.95.0
rustup toolchain install 1.95.0 --profile minimal --component rustfmt,clippy --target wasm32-unknown-unknown

install_bindings() {
    local directory="$RUNNER_TEMP/$name-bindgen"
    mkdir -p "$directory"
    curl --fail --location --retry 2 --max-time 60 https://github.com/wasm-bindgen/wasm-bindgen/releases/download/0.2.127/wasm-bindgen-0.2.127-x86_64-unknown-linux-musl.tar.gz -o "$directory/bindgen.tar.gz"
    echo "61d4a7dc85acfa0d2354ccc0b8361928c7e52a746d17f28ebaa795ed3dc1614a  $directory/bindgen.tar.gz" | sha256sum --check
    tar -xzf "$directory/bindgen.tar.gz" -C "$directory" --strip-components=1
    export PATH="$directory:$PATH"
}

case "$name" in
    vtrace)
        if [[ "$qualify_owned_vtrace" == true ]]; then
            manifest="$root/projects/vtrace/Cargo.toml"
            echo "Qualifying CHARTER's native VTRACE tree $tree at $owner"
            cargo fmt --manifest-path "$manifest" --check
            CARGO_TARGET_DIR="$RUNNER_TEMP/vtrace-owned-target" \
                cargo test --manifest-path "$manifest" --locked
        fi
        echo "Qualifying the archived VTRACE browser source at $revision"
        cargo fmt --check
        cargo clippy --all-targets --locked -- -D warnings
        cargo clippy --lib --target wasm32-unknown-unknown --locked -- -D warnings
        cargo test --locked
        cargo run --locked -- .
        cargo run --locked -- examples/existing-repo-migration
        cargo fmt --manifest-path browser/package-inspector/Cargo.toml -- --check
        cargo test --manifest-path browser/package-inspector/Cargo.toml --all-targets --locked
        cargo clippy --manifest-path browser/package-inspector/Cargo.toml --all-targets --locked -- -D warnings
        cargo clippy --manifest-path browser/package-inspector/Cargo.toml --lib --target wasm32-unknown-unknown --locked -- -D warnings
        install_bindings
        python browser/package-inspector/build-prototype.py --bindgen "$(command -v wasm-bindgen)"
        (cd browser/package-inspector
            npm ci
            npx playwright install --with-deps chromium
        )
        (cd browser/package-inspector
            npm run test:pages
        )
        python browser/package-inspector/package-site.py
        python browser/package-inspector/verify-release.py
        python browser/package-inspector/verify-source.py --bindgen "$(command -v wasm-bindgen)"
        cargo test --locked
        site=target/package-release/VTRACE
        ;;
    scenarium)
        install_bindings
        npm ci --fetch-retries=1 --fetch-timeout=60000
        npx playwright install --with-deps chromium
        cargo fmt --all --check
        cargo test --locked
        cargo test --locked --manifest-path web/adapter/Cargo.toml --all-features
        cargo clippy --locked --all-targets -- -D warnings
        cargo fmt --manifest-path web/adapter/Cargo.toml --check
        cargo clippy --locked --manifest-path web/adapter/Cargo.toml --all-features --all-targets -- -D warnings
        cargo clippy --locked --manifest-path web/adapter/Cargo.toml --lib --features wasm --target wasm32-unknown-unknown -- -D warnings
        python -B tools/build-pages.py
        python "$root/tools/qualify-pages-receipt.py" dist/SCENARIUM "$name" "$tree" "$revision" "$owner"
        npm run test:pages
        site=dist/SCENARIUM
        ;;
    rune)
        install_bindings
        npm ci --fetch-retries=1 --fetch-timeout=60000
        npx playwright install --with-deps chromium
        cargo fmt --all --check
        cargo test --locked
        cargo build --locked --release
        cargo doc --locked --no-deps
        cargo test --locked --manifest-path web/adapter/Cargo.toml --all-features
        # Existing core has two collapsible_if style findings under Rust 1.95.
        # Example macro metadata intentionally repeats namespace attributes.
        # Keep this allowance scoped to the unchanged workspace, not the consumer.
        cargo clippy --locked --all-targets -- -D warnings -A clippy::collapsible_if -A clippy::duplicated_attributes
        cargo fmt --manifest-path web/adapter/Cargo.toml --check
        cargo clippy --locked --manifest-path web/adapter/Cargo.toml --all-features --all-targets -- -D warnings
        cargo clippy --locked --manifest-path web/adapter/Cargo.toml --lib --features wasm --target wasm32-unknown-unknown -- -D warnings
        python -B tools/build-pages.py
        python "$root/tools/qualify-pages-receipt.py" dist/RUNE "$name" "$tree" "$revision" "$owner"
        npm run test:pages
        site=dist/RUNE
        ;;
esac

mkdir -p "$root/target/pages/$name"
cp -a "$site/." "$root/target/pages/$name/"
