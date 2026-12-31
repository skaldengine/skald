#define RASTER
#include "land_shade.slang"
#include "raster_pixels.slang"

[shader("compute")] [numthreads(8, 8, 1)]
void shade_land(uint3 id: SV_DispatchThreadID) {
    Scene f = scene(pc.f);
    if (any(float2(id.xy) >= f.res)) return;
    uint n = number_at(id.xy);
    if (n == 0) return;
    uint2 seen = visible_at((n - 1) >> 7);
    seen.x = thing_of(seen);
    InstanceView i = instance(f, seen.x);
    if ((i.flags & I_LAND) == 0) return;
    AirView a = view(f.air);
    SNOWY = (a.on & AIR_WEATHER) != 0 && a.snow_depth > SNOW_LEAST;
    VOut v;
    GOut o = land_shade(f, i, id.xy, n, seen, v);
    put_lit(f, id.xy, o, v.world);
}
