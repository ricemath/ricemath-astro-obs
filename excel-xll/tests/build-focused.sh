#!/bin/sh
# Build the XLL and its single harness with the project's gate flags.
set -eu
XLL_CC=x86_64-w64-mingw32-gcc
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
XLL_LIB=target/x86_64-pc-windows-gnu/release/libricemath_astro_obs_capi.a
mkdir -p target/xll
$XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" -lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt -lmingwex -lmsvcrt -o target/xll/ricemath_astroobs.xll
$XLL_CC $XLL_FLAGS -Wl,--export-all-symbols excel-xll/tests/harness.c "$XLL_LIB" -lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt -lmingwex -lmsvcrt -o target/xll/harness.exe
