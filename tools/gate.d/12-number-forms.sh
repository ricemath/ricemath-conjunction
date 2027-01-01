step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_numbers.py --check
<<<<<<< HEAD
python3 -I tools/gen_python_numbers.py --check
=======
python3 -I tools/gen_wasm_numbers.py --check
node --test wasm/tests/number-forms.mjs
>>>>>>> 9cba5a4ef15b22c6c4eab33f8a0c6d73e53df15a
