step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_numbers.py --check
python3 -I tools/gen_wasm_numbers.py --check
# Build and replay only this binding before checking its generated forms.
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-conjunction-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_conjunction_wasm.wasm target/wasm/
cargo run --offline --locked $J --quiet -p ricemath-conjunction-wasm --example fixture_results > target/wasm/fixture_results.tsv
node --test wasm/tests/number-forms.mjs
