#define RASTER
#include "common.slang"

struct Push {
    Ref<Frame> f;
    uint kind;
    uint depth;
};
#include "rain.slang"
