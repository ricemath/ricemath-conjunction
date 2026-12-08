fail(){ echo "FAIL $*" >&2; exit 1; }
check_publish_workflow() {
  local wf="$1" publish line
  grep -Eq '^    tags: \["py-v\*"\]$' "$wf" || { echo "$wf: the trigger must be tags py-v* only" >&2; return 1; }
  if grep -Eq 'tags:.*"v\*"' "$wf"; then echo "$wf: a v* tag trigger must not start the wheel workflow" >&2; return 1; fi
  grep -Eq '^  workflow_dispatch:$' "$wf" || { echo "$wf: workflow_dispatch is required" >&2; return 1; }
  grep -Eq '^  publish:$' "$wf" || { echo "$wf: the publish job is missing" >&2; return 1; }
  publish=$(sed -n '/^  publish:$/,$p' "$wf")
  printf '%s\n' "$publish" | grep -Eq '^    needs: wheels$' || { echo "$wf: publish must need the build job" >&2; return 1; }
  printf '%s\n' "$publish" | grep -Eq "^    if: startsWith\(github.ref, 'refs/tags/py-v'\)$" || { echo "$wf: publish must run only on py-v tags" >&2; return 1; }
  printf '%s\n' "$publish" | grep -Eq '^      name: pypi$' || { echo "$wf: publish must use environment pypi" >&2; return 1; }
  printf '%s\n' "$publish" | grep -Eq '^      url: https://pypi.org/p/pyrmathconjunction$' || { echo "$wf: the environment url must name pyrmathconjunction" >&2; return 1; }
  printf '%s\n' "$publish" | grep -Eq 'uses: pypa/gh-action-pypi-publish@' || { echo "$wf: publish must use pypa/gh-action-pypi-publish" >&2; return 1; }
  printf '%s\n' "$publish" | grep -Eq 'python/pyproject.toml' || { echo "$wf: publish must check the version against python/pyproject.toml" >&2; return 1; }
  printf '%s\n' "$publish" | grep -Eq 'pattern: wheels-\*' || { echo "$wf: publish must download the wheels-* artifacts" >&2; return 1; }
  [ "$(grep -c 'id-token: write' "$wf")" -eq 1 ] || { echo "$wf: id-token: write must appear exactly once" >&2; return 1; }
  printf '%s\n' "$publish" | grep -q 'id-token: write' || { echo "$wf: id-token: write must be in the publish job" >&2; return 1; }
  if printf '%s\n' "$publish" | grep -Eq 'secrets\.|TOKEN|PASSWORD'; then echo "$wf: publish must use no token or secret" >&2; return 1; fi
  while IFS= read -r line; do
    if [[ "$line" =~ ^[[:space:]]*(-[[:space:]]*)?uses: ]]; then
      [[ "$line" =~ @[[:xdigit:]]{40}[[:space:]]+\#[[:space:]]+[^[:space:]]+ ]] || { echo "$wf: unpinned action: $line" >&2; return 1; }
    fi
  done < "$wf"
  return 0
}
check_publish_workflow .github/workflows/wheels.yml && echo REAL_OK
NOPUB_REJECTED
UNPIN_REJECTED
