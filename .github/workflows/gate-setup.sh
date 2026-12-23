#!/usr/bin/env bash
# Install prerequisites before the offline gate runs.
set -euo pipefail
cd "$(dirname "$0")/../.."

sudo apt-get update
sudo apt-get install -y --no-install-recommends binutils build-essential clang-tidy cppcheck \
  gcc-mingw-w64-x86-64 libffi-platypus-perl octave-dev libperl-critic-perl \
  libtest2-suite-perl fortran-fpm gfortran gnat gnucobol gprbuild libaunit-dev octave perltidy python3-dev python3-pip python3-venv r-base r-cran-testthat wine wine64 dotnet-sdk-10.0
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages \
  ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44 maturin==1.16.0
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-package-lock --no-save \
  eslint@9.39.5 typescript-eslint@8.74.0 prettier@3.10.1 @types/node@22.20.7 typescript@5.9.3
# Each independent package needs its own locked cache before offline builds.
# Use tracked lockfiles so build output cannot add a package to this list.
git ls-files -z -- Cargo.lock '**/Cargo.lock' | while IFS= read -r -d '' lock; do
  cargo fetch --locked --manifest-path "${lock%Cargo.lock}Cargo.toml"
done
