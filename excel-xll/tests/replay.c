/* Standalone replay entry, sharing the implementation instantiated by the fixed harness build. */
#include "xll_abi.h"
#include <stdio.h>
#include <string.h>
#include <minwindef.h>
#include <libloaderapi.h>
#define XLL_REPLAY_IMPLEMENTATION
#include "udf_list.h"
unsigned xll_fixture_replay(HMODULE library, const char *path); unsigned xll_fixture_replay(HMODULE library, const char *path) { return replay(library, path); }
