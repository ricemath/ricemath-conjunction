step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_numbers.py --check
python3 -I tools/gen_wasm_numbers.py --check
# The Node tests build no artifacts and use the wasm binary prepared by the binding step.
