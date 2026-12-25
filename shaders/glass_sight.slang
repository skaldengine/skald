#pragma once
#include "glass_ends.slang"

struct Later {
    float3 o, d, w;
    float rough;
    bool dim;
};
struct Sight {
    float3 c;
    Ask ask;
    float3 keep;
    float2 off;
    float blur;
    bool bent;
    Later mirror[2];
    Shine shine;
    Side first;
    bool any;
};
