#include "land_turf.slang"

static const float EYE = 1.7;
static const float2 LEAVES[3] = { float2(.19, .23), float2(.45, .06), float2(.03, .03) };
static const float FAR[3] = { 58, 22, 58 };
struct On {
    Frame* f;
    LandLook* l;
    float* o;
};
[[vk::push_constant]] ConstantBuffer<On> on;

float ground(uint kind, float dist, float light, out float covers) {
    View<LandLook> l = view(on.l);
    Work w = {};
    w.n = float3(0, 1, 0);
    w.dist = dist;
    float down = EYE / dist;
    w.view = float3(0, down, sqrt(1 - down * down));
    Surf s = {};
    s.n = w.n;
    s.base = float3(.1) * light;
    s.rough = .6;
    s.ao = 1;
    Turf t = turf_at(w, l, kind);
    turf_onto(s, w, t, l.turf[kind].rgb, l.leaf[kind].z, light, 1);
    covers = t.share;
    return lum(s.base);
}
[shader("compute")]
[numthreads(1, 1, 1)]
void numbers(uint3 id: SV_DispatchThreadID) {
    uint k = id.x;
    on.l->turf_end = 1;
    on.l->turf[k] = float4(float3(.12), LEAVES[k].y);
    on.l->leaf[k] = float4(LEAVES[k].x, .4, .8, .4);
    on.l->ground[k].w = FAR[k];
    float covers, same;
    float bright = ground(k, 2 + id.y, 1.5, covers), dark = ground(k, 2 + id.y, .5, same);
    on.o[(k * 101 + id.y) * 2] = covers;
    on.o[(k * 101 + id.y) * 2 + 1] = bright / dark;
}
