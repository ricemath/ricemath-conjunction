"""Check the npm publish workflow (standard library only, no network).

Rules for .github/workflows/npm.yml:
  1. A step that runs `npm publish` without `--dry-run` runs only in a job
     that is limited to a tag (`github.ref_type == 'tag'`), so it never runs
     on workflow_dispatch.
  2. Such a publish job names `environment: npm`.
  3. The tag trigger is `npm-v*`.
  4. The workflow checks that the tag is `npm-v` plus the version of
     wasm/js/package.json.
  5. Every `uses:` line pins an action by a 40-character commit sha.

Usage:
  python3 -I tools/check_npm_workflow.py FILE   check one workflow file
  python3 -I tools/check_npm_workflow.py --self-test
"""

import pathlib
import re
import sys

USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
PIN = re.compile(r"@[0-9a-f]{40}(\s|$)")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
PUBLISH = re.compile(r"\bnpm publish\b")
DRY = re.compile(r"--dry-run")
TAG_TRIGGER = re.compile(r"""^\s*tags:\s*\[\s*['"]?([^'"\]]*)['"]?\s*\]""")
TAG_TYPE = "github.ref_type == 'tag'"
ENV_NPM = re.compile(r"^    environment:\s*npm\s*$")


def _job_index(lines: list[str]) -> tuple[list[str], dict[str, int]]:
    """Return the job name of each line and the line index where each job starts."""
    job_of: list[str] = []
    job_start: dict[str, int] = {}
    current = ""
    for index, line in enumerate(lines):
        found = JOB.match(line)
        if found:
            current = found.group(1)
            job_start[current] = index
        job_of.append(current)
    return job_of, job_start


def _job_body(lines: list[str], job_start: dict[str, int], job: str) -> list[str]:
    """Return the lines of one job, below its name line."""
    out: list[str] = []
    for line in lines[job_start.get(job, 0) + 1:]:
        if JOB.match(line):
            break
        out.append(line)
    return out


def _publish_errors(
    name: str, lines: list[str], job_of: list[str], job_start: dict[str, int]
) -> list[str]:
    """Return the errors of each npm publish that has no --dry-run."""
    errors: list[str] = []
    for number, line in enumerate(lines, 1):
        if not PUBLISH.search(line) or DRY.search(line):
            continue
        job = job_of[number - 1]
        body = _job_body(lines, job_start, job)
        limited = any(
            TAG_TYPE in b and b.lstrip().startswith("if:") for b in body
        )
        if not limited:
            errors.append(
                f"{name}:{number}: npm publish can run on workflow_dispatch "
                f"(the job {job} is not limited to tags)"
            )
        if not any(ENV_NPM.match(b) for b in body):
            errors.append(f"{name}:{number}: the publish has no environment: npm")
    return errors


def _tag_errors(name: str, lines: list[str], text: str) -> list[str]:
    """Return the errors of the tag trigger and of the tag/version check."""
    errors: list[str] = []
    trigger_ok = False
    check_ok = "package.json" in text and any("npm-v" in line for line in lines)
    for number, line in enumerate(lines, 1):
        trig = TAG_TRIGGER.match(line)
        if trig:
            if trig.group(1).strip() == "npm-v*":
                trigger_ok = True
            else:
                errors.append(
                    f"{name}:{number}: the tag pattern must be npm-v*"
                )
    if not trigger_ok:
        errors.append(f"{name}: the tag trigger npm-v* is missing")
    if not check_ok:
        errors.append(
            f"{name}: the tag/version check (npm-v plus package.json) is missing"
        )
    return errors


def _pin_errors(name: str, lines: list[str]) -> list[str]:
    """Return the errors of each uses: line without a 40-character sha."""
    errors: list[str] = []
    for number, line in enumerate(lines, 1):
        match = USES.match(line)
        if match and not PIN.search(line):
            errors.append(
                f"{name}:{number}: action is not pinned by a 40-character sha: "
                f"{line.strip()}"
            )
    return errors


def check_text(name: str, text: str) -> list[str]:
    """Return one error string per broken rule, each with file and line."""
    lines = text.splitlines()
    job_of, job_start = _job_index(lines)
    return (
        _publish_errors(name, lines, job_of, job_start)
        + _tag_errors(name, lines, text)
        + _pin_errors(name, lines)
    )


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check tag
        if: github.ref_type == 'tag'
        run: |
          v=$(node -p "require('./wasm/js/package.json').version")
          [ "$GITHUB_REF_NAME" = "npm-v$v" ] || exit 1
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
        working-directory: wasm/js
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""


def self_test() -> int:
    """Check the good text passes and each broken text fails with its rule."""
    failures: list[str] = []
    if check_text("good.yml", GOOD):
        failures.append("good file was refused")
    cases = {
        "publish without dry-run on dispatch": (
            GOOD.replace(
                "    if: github.ref_type == 'tag' && "
                "startsWith(github.ref_name, 'npm-v')\n",
                "",
            ),
            "can run on workflow_dispatch",
        ),
        "publish without environment npm": (
            GOOD.replace("    environment: npm\n", ""),
            "environment: npm",
        ),
        "tag pattern not npm-v*": (
            GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
            "tag pattern must be npm-v*",
        ),
        "tag/version check missing": (
            GOOD.replace("./wasm/js/package.json", "./x.json").replace(
                'npm-v$v', 'x'
            ),
            "tag/version check",
        ),
        "unpinned action": (
            GOOD.replace("11bd71901bbe5b1630ceea73d27597364c9af683", "v4"),
            "not pinned by a 40-character sha",
        ),
    }
    for label, (text, rule) in cases.items():
        errors = check_text("case.yml", text)
        if not any(rule in e for e in errors):
            failures.append(f"{label}: expected '{rule}', got {errors}")
    for failure in failures:
        print(f"self-test FAILED: {failure}", file=sys.stderr)
    if failures:
        return 1
    print("check_npm_workflow self-test ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or check the workflow file named in argv."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print(__doc__, file=sys.stderr)
        return 2
    path = pathlib.Path(argv[0])
    text = path.read_text(encoding="utf-8")
    errors = check_text(str(path), text)
    for error in errors:
        print(error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
