default: check

fmt:
    leptosfmt --quiet --experimental-tailwind crates
    cargo fmt

check:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo fmt --check
    leptosfmt --check --experimental-tailwind crates
    cargo clippy --workspace --all-targets -- --deny warnings
    cargo test --workspace
    tailwindcss --input crates/component-gallery/style/input.css \
        --output target/class-check.css 2>/dev/null
    cargo run --quiet -p class-check -- target/class-check.css \
        crates/design-system/src crates/component-gallery/src
    cargo clippy -p component-gallery --no-default-features --features ssr \
        --all-targets -- --deny warnings
    cargo clippy -p component-gallery --lib --no-default-features --features hydrate \
        --target wasm32-unknown-unknown --target-dir target/front \
        -- --deny warnings
    cargo build -p component-gallery --release --no-default-features --features ssr \
        --bin component-gallery-server --target-dir target/release
    cargo build -p component-gallery --lib --release --no-default-features --features hydrate \
        --target wasm32-unknown-unknown --target-dir target/release-front

stress seed=`date +%s` *flags='':
    #!/usr/bin/env bash
    set -euo pipefail
    export CARGO_TARGET_DIR=target/stress/cargo
    export LEPTOS_SITE_ROOT=target/stress/site
    cargo leptos build -p component-gallery
    cargo build -p stress
    server_log=target/stress/server.log
    LEPTOS_SITE_PKG_DIR=pkg LEPTOS_OUTPUT_NAME=component-gallery \
        LEPTOS_SITE_ADDR=127.0.0.1:3099 LEPTOS_RELOAD_PORT=5099 \
        "$CARGO_TARGET_DIR/debug/component-gallery-server" >"$server_log" 2>&1 &
    server=$!
    trap 'kill "$server" 2>/dev/null' EXIT
    until curl --silent --output /dev/null http://127.0.0.1:3099/; do sleep 1; done
    stress_result=0
    env --unset=LD_LIBRARY_PATH "$CARGO_TARGET_DIR/debug/stress" http://127.0.0.1:3099 "{{seed}}" {{flags}} || stress_result=$?
    if grep --quiet panicked "$server_log"; then
        grep --after-context=3 panicked "$server_log"
        echo "the server panicked under stress (seed {{seed}}), see $server_log"
        exit 1
    fi
    exit "$stress_result"

behaviour:
    #!/usr/bin/env bash
    set -euo pipefail
    export CARGO_TARGET_DIR=target/behaviour/cargo
    export LEPTOS_SITE_ROOT=target/behaviour/site
    cargo leptos build -p component-gallery
    cargo build -p stress --bin behaviour
    server_log=target/behaviour/server.log
    LEPTOS_SITE_PKG_DIR=pkg LEPTOS_OUTPUT_NAME=component-gallery \
        LEPTOS_SITE_ADDR=127.0.0.1:3098 LEPTOS_RELOAD_PORT=5098 \
        "$CARGO_TARGET_DIR/debug/component-gallery-server" >"$server_log" 2>&1 &
    server=$!
    trap 'kill "$server" 2>/dev/null' EXIT
    until curl --silent --output /dev/null http://127.0.0.1:3098/; do sleep 1; done
    env --unset=LD_LIBRARY_PATH "$CARGO_TARGET_DIR/debug/behaviour" http://127.0.0.1:3098

browser-tests:
    #!/usr/bin/env bash
    set -euo pipefail
    tailwindcss --input crates/component-gallery/style/input.css --output target/browser-tests.css 2>/dev/null
    export CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER=wasm-bindgen-test-runner
    export CARGO_TARGET_DIR=target/browser-tests
    GECKODRIVER="$(command -v geckodriver)" cargo test -p browser-tests --target wasm32-unknown-unknown
    printf '{"goog:chromeOptions": {"binary": "%s", "args": ["--no-sandbox"]}}\n' "$(command -v chromium)" > crates/browser-tests/webdriver.json
    CHROMEDRIVER="$(command -v chromedriver)" env --unset=LD_LIBRARY_PATH cargo test -p browser-tests --target wasm32-unknown-unknown
