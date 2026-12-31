#include "geometry_lists.slang"
#include "land_shade.slang"

[shader("compute")] [numthreads(8, 8, 1)]
void resolve_land(uint3 id: SV_DispatchThreadID) {
    STUCK = false;
    SNOWY = false;
    land_pixel(id);
}
[shader("compute")] [numthreads(8, 8, 1)]
void resolve_land_stuck(uint3 id: SV_DispatchThreadID) {
    STUCK = true;
    SNOWY = false;
    land_pixel(id);
}
[shader("compute")] [numthreads(8, 8, 1)]
void resolve_land_snow(uint3 id: SV_DispatchThreadID) {
    STUCK = false;
    SNOWY = true;
    land_pixel(id);
}
[shader("compute")] [numthreads(8, 8, 1)]
void resolve_land_snow_stuck(uint3 id: SV_DispatchThreadID) {
    STUCK = true;
    SNOWY = true;
    land_pixel(id);
}
void land_pixel(uint3 id) {
    if (any(id.xy >= pc.size)) return;
    uint n = TU[pc.vis].Load(int3(id.xy, 0));
    if (n == 0) return;
    Scene f = view(pc.f);
    uint2 c = pc.w->visible[(n - 1) >> 7];
    c.x = thing_of(c);
    InstanceView i = view(f.instances, c.x);
    if ((i.flags & I_LAND) == 0) return;
    VOut v;
    GOut o = land_shade(f, i, id.xy, n, c, v);
    float3 al = o.albedo.rgb;
    al = select(al <= .0031308, al * 12.92, 1.055 * pow(max(al, 1e-5), 1 / 2.4) - .055);
    RW[pc.dst[0]][id.xy] = float4(al, o.albedo.a);
    RW[pc.dst[1]][id.xy] = o.normal;
    RW[pc.dst[2]][id.xy] = o.material;
    RW[pc.dst[3]][id.xy] = float4(o.motion.xy, 0, 0);
    RW[pc.dst[4]][id.xy] = o.emissive;
    RW[pc.dst[5]][id.xy] = o.motion.z;
}
