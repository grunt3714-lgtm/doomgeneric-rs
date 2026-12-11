// p_saveg.c from doomgeneric, unmodified, with one harness change:
// pointer fields in save files are written as 1 (non-null) or 0 (null)
// instead of memory addresses, which differ on every run and which no
// port could reproduce. On loading, doomgeneric only tests these fields
// for null or overwrites them, so play is unaffected.
#include <stdint.h>
#define intptr_t _Bool
#include "p_saveg.c"
