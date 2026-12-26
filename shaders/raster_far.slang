#define RASTER
#include "portrait_shade.slang"
#include "raster_pixels.slang"

static const float NO_SHADOWS = .01;

[shader("compute")] [numthreads(8, 8, 1)]
void shade_far(uint3 id: SV_DispatchThreadID) {
    RICH = false;
    Scene f = scene(pc.f);
    if (any(float2(id.xy) >= f.res)) return;
    uint n = number_at(id.xy);
    if (n == 0 || (n - 1) >> 7 < AT_FAR) return;
    uint2 seen = visible_at((n - 1) >> 7);
    InstanceView i = instance(f, thing_of(seen));
    CHANNELS = i.channels;
    PLANT = true;
    float3 world;
    GOut o = portrait_shade(f, i, view(pc.portraits, seen.y), (n - 1) & 127, id.xy, NO_SHADOWS, world);
    put_lit(f, id.xy, o, world);
}
