# Assistant descriptions, example results, and question search use the Python C-library environment.
export PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1
export RICEMATH_CONJUNCTION_LIB="$PWD/target/release/libricemath_conjunction_capi.so"
python3 tools/check_assistant.py pyrmathconjunction --self-test
python3 tools/check_assistant.py pyrmathconjunction
