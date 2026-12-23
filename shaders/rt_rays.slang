// Dasselbe Licht wie rt.slang mit einer Strahlen-Pipeline statt eines Rechenschritts.
#define RAYS_PIPELINE
#include "rt.slang"

[shader("raygeneration")]
void lighting_rays() { light_at(DispatchRaysIndex()); }
/// Loch im Laub, oder ein Ding, das gerade verblasst?
[shader("anyhit")]
void leaf(inout BounceRay p, BuiltInTriangleIntersectionAttributes at) {
    if (!solid_at(pc.f, InstanceID(), PrimitiveIndex(), at.barycentrics) || slips(pc.f, InstanceID(), at.barycentrics))
        IgnoreHit();
}
[shader("closesthit")]
void surface(inout BounceRay p, BuiltInTriangleIntersectionAttributes at) {
    PREV_HDR = pc.prev_hdr;
    PREV_DEPTH = pc.prev_depth;
    p.t = RayTCurrent();
    float3 o = WorldRayOrigin(), d = WorldRayDirection();
    Hit h = hit_at(pc.f, InstanceID(), PrimitiveIndex(), at.barycentrics, o, d, p.t, p.light.x);
    p.light = shade(pc.f, h, d, p.seed);
}
[shader("miss")]
void sky_seen(inout BounceRay p) { p.light = sky_map(pc.f, WorldRayDirection(), 1); }
