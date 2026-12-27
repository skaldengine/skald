#include "composite_paint.slang"
#include "composite_types.slang"
#include "material_layers.slang"
#include "material_paint.slang"

static const uint DICE = 64;
static const float MIRRORED[2] = { .05, 4 };
struct On {
    Frame* f;
    Instance* i;
    float* o;
};
[[vk::push_constant]] ConstantBuffer<On> on;

Surf layer(uint kind) {
    Surf q = {};
    q.n = float3(0, 1, 0);
    q.height = .5;
    q.ao = 1;
    q.base = kind == 0 ? float3(.10, .08, .06) : kind == 1 ? float3(.45) : float3(.55);
    q.rough = kind == 0 ? .9 : kind == 1 ? .05 : .3;
    q.metal = kind == 2 ? 1 : 0;
    return q;
}
float seen(Scene f, uint kind, float mirrored, float k, float dice, out bool shows) {
    Work w = {};
    VOut v = {};
    w.f = f;
    w.i = view(on.i);
    w.n = float3(0, 1, 0);
    w.view = normalize(float3(0, .5, 1));
    w.cover = NOTHING_ON_IT;
    w.lx = w.ly = float3(.01, 0, 0);
    w.m.flags = M_PAINT;
    w.m.paint = { float3(.6), .75, .42, .03, 0, .0012, .3 };
    w.s = layer(1);
    w.s.base = float3(.6);
    paint(w, v);
    DITHER = dice;
    w.s = mix_surf(w.s, layer(kind), k);
    hide(w, k, k);
    paint_done(w, v);
    Pixel s = { 0, w.s.n, w.view, w.s.base, w.s.ao, w.s.rough, w.s.metal, w.sss, w.special * .25, .6, mirrored, 1 };
    shows = is_kind(s.special, K_PAINT);
    return lum(shows ? paint(f, s, w.emissive) : surface(f, s));
}
[shader("compute")]
[numthreads(1, 1, 1)]
void numbers(uint3 id: SV_DispatchThreadID) {
    on.f->sun_dir = normalize(float3(.5, .7, .4));
    on.f->sun_color = 3;
    on.i->scale = 1;
    for (uint d = 0; d < DICE; d++) {
        bool shows;
        float c = seen(view(on.f), id.x / 2, MIRRORED[id.x % 2], id.y * .01, (d + .5) / DICE, shows);
        on.o[(id.x * 101 + id.y) * 2] += c / DICE;
        on.o[(id.x * 101 + id.y) * 2 + 1] += shows ? 1. / DICE : 0;
    }
}
