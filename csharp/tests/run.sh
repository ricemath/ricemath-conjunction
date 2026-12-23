#!/usr/bin/env bash
# Build the C# tests and run them against the release C library. Run from the repository root.
set -euo pipefail
export RICEMATH_CONJUNCTION_LIB="$PWD/target/release/libricemath_conjunction_capi.so"
export DOTNET_NOLOGO=1 DOTNET_CLI_TELEMETRY_OPTOUT=1
dotnet build csharp/tests -o target/csharp/tests --nologo -v q
dotnet target/csharp/tests/ConjunctionTests.dll
