#define OWN_DECALS
#include "decals_flat.slang"
#include "material_layers.slang"
#include "own_api.slang"

struct On {
    Frame* f;
    Instance* i;
    float* o;
};
[[vk::push_constant]] ConstantBuffer<On> on;

static own::Point GOT;
void own_decal_of(Frame* f, uint nr, uint at, inout own::Surface s, own::Point p) { GOT = p; }
float3 own_move_of(Frame* f, uint nr, uint at, own::Point p) { return 0; }

static const float DEG = 180 / PI;
static const float LEAN = .3;

float3x3 turned_by(float a, float b) {
    float3x3 y = float3x3(cos(a), 0, sin(a), 0, 1, 0, -sin(a), 0, cos(a));
    return mul(y, float3x3(1, 0, 0, 0, cos(b), -sin(b), 0, sin(b), cos(b)));
}
void place(float3x3 t, float3 s, bool wide) {
    on.i->m0 = float4(t[0] * s, 5);
    on.i->m1 = float4(t[1] * s, -2);
    on.i->m2 = float4(t[2] * s, 9);
    on.i->scale = max(s.x, max(s.y, s.z));
    on.i->flags = wide ? I_STRETCHED : 0;
}
float off(float3 a, float3 b) { return length(a - b) * DEG; }
static bool INSIDE;
Work work(uint flags, float3 up, out VOut v) {
    v = {};
    v.rest = up;
    v.normal = xform_n(on.i->m0, on.i->m1, on.i->m2, up);
    Work w = {};
    w.i = view(on.i);
    w.m.flags = flags;
    w.n = INSIDE ? -v.normal : v.normal;
    w.sizes = sizes(w);
    return w;
}
float3 set_down_before(Work w, float3 up, float3 r, float3 n, float3 k) {
    if (!uneven(w)) return normalize(carried(w.i.m0, w.i.m1, w.i.m2, n / k));
    float high = dot(n, r);
    float3 lean = carried(w.i.m0, w.i.m1, w.i.m2, (n - r * high) / stretch(w.i));
    float3 now = dot(w.n, carried(w.i.m0, w.i.m1, w.i.m2, up)) < 0 ? -w.n : w.n;
    return normalize(now * high + along(now, lean));
}
float3 bring_before(Work w, float3 g) {
    if (!uneven(w)) return carried(w.i.m0, w.i.m1, w.i.m2, g);
    return along(w.n, carried(w.i.m0, w.i.m1, w.i.m2, g * w.i.scale / stretch(w.i)));
}
float moved(float3 up, uint flags) {
    VOut v;
    Work w = work(flags, up, v);
    float3 k = metres(w) ? stretch(w.i) : 1, r = normalize(up / k), g = float3(.3, -.2, .25);
    float3 n = normalize(r + g - r * dot(r, g));
    return off(stretch(w), k) + off(set_down(w, v, r, n), set_down_before(w, up, r, n, k))
        + off(bring(w, g), bring_before(w, g)) / w.i.scale;
}
float laid(float3 up, float3 n, uint flags, float3 goal) {
    VOut v;
    Work w = work(flags, up, v);
    float3 k = stretch(w), r = normalize(up / k);
    return off(set_down(w, v, r, normalize(n + r - up)), goal);
}
float before(float3 up) {
    float3 a = on.i->m0.xyz, b = on.i->m1.xyz, c = on.i->m2.xyz;
    VOut v;
    Work w = work(0, up, v);
    return off(set_down(w, v, up, up), normalize(float3(dot(a, up), dot(b, up), dot(c, up))));
}
float stuck(float3x3 t, float3 s, float3 p) {
    float3x3 d = mul(turned_by(.7, 1.1), 4);
    Decal o = {};
    o.m0 = float4(mul(d[0], t) * s, dot(d[0], float3(5, -2, 9)));
    o.m1 = float4(mul(d[1], t) * s, dot(d[1], float3(5, -2, 9)));
    o.m2 = float4(mul(d[2], t) * s, dot(d[2], float3(5, -2, 9)));
    Decal q = in_world(o, on.i->m0, on.i->m1, on.i->m2);
    float3 at = xform(on.i->m0, on.i->m1, on.i->m2, p);
    float3 k = stretch(on.i->m0, on.i->m1, on.i->m2), n = xform_n(on.i->m0, on.i->m1, on.i->m2, p);
    float bad = off(normalize(carried(on.i->m0, on.i->m1, on.i->m2, slope_of(o.m0.xyz, k))), normalize(q.m0.xyz));
    bad += off(normalize(carried(on.i->m0, on.i->m1, on.i->m2, slope_of(o.m1.xyz, k))), normalize(q.m1.xyz));
    bad += abs(dot(normalize(p / k), normalize(o.m2.xyz / k)) - dot(n, normalize(q.m2.xyz))) * DEG;
    return bad + off(q.m0.xyz, d[0]) + off(q.m1.xyz, d[1]) + off(q.m2.xyz, d[2])
        + length(xform(q.m0, q.m1, q.m2, at) - xform(o.m0, o.m1, o.m2, p));
}
float pasted(float3x3 t, float3 s, float3 p, bool wide) {
    float3x3 r = turned_by(.7, 1.1), d = mul(r, 4);
    float3 low = float3(5, -2, 9), at = xform(on.i->m0, on.i->m1, on.i->m2, p), n = normalize(mul(t, p / s));
    Decal o = {};
    o.own = 1;
    o.m0 = float4(mul(d[0], t) * s, dot(d[0], low));
    o.m1 = float4(mul(d[1], t) * s, dot(d[1], low));
    o.m2 = float4(mul(d[2], t) * s, dot(d[2], low));
    float3 across = across_of(o), size = across * .25;
    if (wide) o = in_world(o, on.i->m0, on.i->m1, on.i->m2);
    under_ray(view(on.f), on.i, !wide, o, across, at, n, .01);
    on.f->own = (float4*)(on.i + 8);
    on.f->own[0] = 1;
    Surf a = {};
    float3 glow = 0;
    float share = 1;
    float3 there = wide ? at : p, dx = wide ? UNDER.wx : mul(UNDER.wx, t) / s;
    float3 dy = wide ? UNDER.wy : mul(UNDER.wy, t) / s;
    own_dab(on.f, o, UNDER, xform(o.m0, o.m1, o.m2, there), wide ? n : p, dx, dy, a, glow, share);
    float bad = off(GOT.tangent, r[0]) + off(GOT.across, -r[1]) + off(GOT.rest, mul(r, n)) + off(GOT.normal, n);
    bad += off(GOT.local, mul(r, at) / size) + off(GOT.at, 0);
    return bad + off(GOT.dlx * 100, mul(r, UNDER.wx) / size * 100) + off(GOT.dly * 100, mul(r, UNDER.wy) / size * 100);
}
float beside(float3 p) {
    own::Point a = own_begin(on.f, on.i, xform(on.i->m0, on.i->m1, on.i->m2, p));
    a.local = p;
    a = own_beside(a, float3(.3, -.2, .4));
    return length(xform(on.i->m0, on.i->m1, on.i->m2, a.local) - a.world);
}
[shader("compute")]
[numthreads(1, 1, 1)]
void numbers(uint3 id: SV_DispatchThreadID) {
    INSIDE = (id.y & 1) != 0;
    float turn = id.y * .0628, high = id.y * .02 - 1;
    float3 p = float3(cos(turn * 3) * sqrt(1 - high * high), high, sin(turn * 3) * sqrt(1 - high * high));
    float3x3 t = id.x == 0 ? float3x3(1, 0, 0, 0, 1, 0, 0, 0, 1) : turned_by(turn, .6);
    float3 s = id.x < 2 ? float3(3, 1, 1) : id.x == 2 ? float3(10, .2, 6) : id.x == 3 ? float3(1.7) : float3(1);
    place(t, s, id.x < 3);
    float2 o = 0;
    if (id.x < 2) {
        float3 goal = normalize(mul(t, p / s));
        o = float2(laid(p, p, 0, goal), laid(p, p, M_METRES, goal));
    } else if (id.x == 2) {
        float3 up = float3(0, 1, 0), g = float3(cos(turn), 0, sin(turn)) * LEAN, goal = normalize(mul(t, up + g));
        VOut v;
        Work w = work(0, up, v);
        o = float2(laid(up, normalize(up + g), 0, goal), off(bring(w, g) / w.i.scale, mul(t, g)));
    } else
        o.x = before(p);
    o.x += moved(p, 0) + moved(p, M_METRES);
    if (id.x < 3) o.y += stuck(t, s, p);
    o.y += beside(p) * DEG + pasted(t, s, p, id.x < 3);
    on.o[(id.x * 101 + id.y) * 2] = o.x;
    on.o[(id.x * 101 + id.y) * 2 + 1] = o.y;
}
