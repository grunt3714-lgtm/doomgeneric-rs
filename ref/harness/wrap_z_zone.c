// z_zone.c from doomgeneric, unmodified, with one harness change:
// every Z_Malloc block is zero-filled and followed by HARNESS_ZPAD zero
// bytes. doomgeneric reads uninitialised zone memory (e.g. the screen
// before the first wipe after -warp, gaps in composite textures) and
// reads a little past the end of texture and patch data while drawing
// columns. Without this those reads hit leftover memory and zone block
// headers holding addresses, which differ on every run and which no port
// could reproduce. With it they read 0.
#include <string.h>
#define Z_Malloc Z_Malloc_upstream
#include "z_zone.c"
#undef Z_Malloc

#define HARNESS_ZPAD 256

void *Z_Malloc(int size, int tag, void *user)
{
    void *p = Z_Malloc_upstream(size + HARNESS_ZPAD, tag, user);
    memset(p, 0, (size_t) size + HARNESS_ZPAD);
    return p;
}
