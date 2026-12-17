#!/usr/bin/env bash
# Install prerequisites before the offline gate runs on the CI runner.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/../.."
sudo apt-get update
<<<<<<< HEAD
sudo apt-get install -y binutils build-essential clang-tidy cppcheck gnucobol \
  gcc-mingw-w64-x86-64 octave-dev libperl-critic-perl libtest2-suite-perl \
=======
sudo apt-get install -y binutils build-essential clang-tidy cppcheck \
  gcc-mingw-w64-x86-64 gfortran curl octave-dev libperl-critic-perl libtest2-suite-perl \
>>>>>>> origin/dev-001
  octave python3-venv r-base r-base-dev r-cran-testthat wine wine64
# Fortran package manager: pinned binary in the language-tool folder the gate puts on PATH.
sudo mkdir -p "$HOME/.local/rlang/bin"
sudo curl -fsSL -o "$HOME/.local/rlang/bin/fpm" \
  https://github.com/fortran-lang/fpm/releases/download/v0.11.0/fpm-0.11.0-linux-x86_64
sudo chmod 755 "$HOME/.local/rlang/bin/fpm"
# Use the same Perl formatter as the gate.
PERL_MM_USE_DEFAULT=1 PERL_MM_OPT="INSTALL_BASE=$HOME/perl5" \
  PERL_MB_OPT="--install_base $HOME/perl5" \
  cpan -T S/SH/SHANCOCK/Perl-Tidy-20260826.tar.gz
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages \
  ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44 maturin==1.16.0
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
# The Excel checks resolve these packages from this directory.
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-audit --no-fund \
  eslint@9.39.5 typescript-eslint@8.74.0 prettier@3.10.1 typescript@5.9.3 @types/node@22.20.7
cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
