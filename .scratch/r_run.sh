#!/usr/bin/env bash
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
export PATH="$PATH:$HOME/.local/rlang/bin"
rm -rf target/r
mkdir -p target/r/lib target/r/pkg
cp -R r/. target/r/pkg/
RICEMATH_FFC_INCLUDE="$PWD/capi/include" RICEMATH_FFC_LIBDIR="$PWD/target/release" \
  R CMD INSTALL --no-test-load --library="$PWD/target/r/lib" target/r/pkg
RICEMATH_FFC_FIXTURES="$PWD/tests/fixtures/values.tsv" R_LIBS="$PWD/target/r/lib" \
  Rscript -e 'library(testthat); library(ricemathfinitefieldscodes); test_dir("r/tests/testthat", stop_on_failure = TRUE)'
