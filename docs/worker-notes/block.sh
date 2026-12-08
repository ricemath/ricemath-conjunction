# Returns 1 (with a message) when a wheels.yml breaks the publish rules. Bash only: it runs where grep is absent.
check_publish_workflow() {
  local wf="$1" line in_pub=0 pub="" has_trig=0 has_wd=0 has_pub=0 idt=0
  local ok_needs=0 ok_if=0 ok_env=0 ok_url=0 ok_pypa=0 ok_pyproject=0 ok_pattern=0
  while IFS= read -r line || [ -n "$line" ]; do
    if [[ $line == *'tags:'*'"v*"'* ]]; then echo "$wf: a v* tag trigger must not start the wheel workflow" >&2; return 1; fi
    if [[ $line == '    tags: ["py-v*"]' ]]; then has_trig=1; fi
    if [[ $line == '  workflow_dispatch:' ]]; then has_wd=1; fi
    if [[ $line == '  publish:' ]]; then has_pub=1; in_pub=1; fi
    if [[ $line == *'id-token: write'* ]]; then idt=$((idt + 1)); fi
    if (( in_pub )); then
      pub+="$line"$'\n'
      if [[ $line == '    needs: wheels' ]]; then ok_needs=1; fi
      if [[ $line == "    if: startsWith(github.ref, 'refs/tags/py-v')" ]]; then ok_if=1; fi
      if [[ $line == '      name: pypi' ]]; then ok_env=1; fi
      if [[ $line == '      url: https://pypi.org/p/pyrmathconjunction' ]]; then ok_url=1; fi
      if [[ $line == *'uses: pypa/gh-action-pypi-publish@'* ]]; then ok_pypa=1; fi
      if [[ $line == *'python/pyproject.toml'* ]]; then ok_pyproject=1; fi
      if [[ $line == *'pattern: wheels-*'* ]]; then ok_pattern=1; fi
      if [[ $line == *'secrets.'* || $line == *TOKEN* || $line == *PASSWORD* ]]; then echo "$wf: publish must use no token or secret" >&2; return 1; fi
    fi
    if [[ $line =~ ^[[:space:]]*(-[[:space:]]*)?uses: ]]; then
      if ! [[ $line =~ @[[:xdigit:]]{40}[[:space:]]+\#[[:space:]]+[^[:space:]]+ ]]; then echo "$wf: unpinned action: $line" >&2; return 1; fi
    fi
  done < "$wf"
  (( has_trig )) || { echo "$wf: the trigger must be tags py-v* only" >&2; return 1; }
  (( has_wd )) || { echo "$wf: workflow_dispatch is required" >&2; return 1; }
  (( has_pub )) || { echo "$wf: the publish job is missing" >&2; return 1; }
  (( ok_needs )) || { echo "$wf: publish must need the build job" >&2; return 1; }
  (( ok_if )) || { echo "$wf: publish must run only on py-v tags" >&2; return 1; }
  (( ok_env )) || { echo "$wf: publish must use environment pypi" >&2; return 1; }
  (( ok_url )) || { echo "$wf: the environment url must name pyrmathconjunction" >&2; return 1; }
  (( ok_pypa )) || { echo "$wf: publish must use pypa/gh-action-pypi-publish" >&2; return 1; }
  (( ok_pyproject )) || { echo "$wf: publish must check the version against python/pyproject.toml" >&2; return 1; }
  (( ok_pattern )) || { echo "$wf: publish must download the wheels-* artifacts" >&2; return 1; }
  (( idt == 1 )) || { echo "$wf: id-token: write must appear exactly once" >&2; return 1; }
  [[ $pub == *'id-token: write'* ]] || { echo "$wf: id-token: write must be in the publish job" >&2; return 1; }
  return 0
}

step "wheels.yml publishes to PyPI on py-v* tags only (standard-library check)"
check_publish_workflow .github/workflows/wheels.yml || fail "wheels.yml publish rules are broken"
bad_wf=$(mktemp)
trap 'rm -f "$bad_wf"' EXIT
line=
while IFS= read -r line || [ -n "$line" ]; do
  [[ $line == '  publish:' ]] && break
  printf '%s\n' "$line"
done < .github/workflows/wheels.yml > "$bad_wf"
if check_publish_workflow "$bad_wf" 2>/dev/null; then fail "publish check accepted a wheels.yml without the publish job"; fi
while IFS= read -r line || [ -n "$line" ]; do
  printf '%s\n' "${line/pypa\/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b # v1.14.3/pypa\/gh-action-pypi-publish@v1}"
done < .github/workflows/wheels.yml > "$bad_wf"
if check_publish_workflow "$bad_wf" 2>/dev/null; then fail "publish check accepted an unpinned action"; fi
