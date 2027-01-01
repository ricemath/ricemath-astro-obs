step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_c_number_forms.py --check
python3 -I tools/gen_python_number_forms.py --check
python3 -I tools/gen_python_stub.py --check
python3 -I tools/gen_wasm_number_forms.py --check
node wasm/tests/number-forms.mjs target/wasm/ricemath_astro_obs_wasm.wasm
tsc --noEmit --strict --target es2022 --module nodenext wasm/tests/number-form-types.ts
