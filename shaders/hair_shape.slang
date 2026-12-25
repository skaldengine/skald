#pragma once
#include "hair_types.slang"

struct Trait {
    float a, b, c;
    float length;
    bool under;
};
Trait self_of(Groom g, uint n, float mask) {
    uint r = pcg(n * 2 + 1);
    Trait s;
    s.a = rnd(r);
    s.b = rnd(r);
    s.c = rnd(r);
    s.under = rnd(r) < g.under;
    s.length = g.length * mask * (1 - g.vary * s.a) * (s.under ? .5 : 1);
    return s;
}
Trait guide_self(Groom g, float mask) {
    Trait s;
    s.a = .5;
    s.b = .5;
    s.c = .5;
    s.under = false;
    s.length = g.length * mask;
    return s;
}

void lie(Groom g, Trait s, float3 p, float3 n, float3 pull, float clump, float4 ball, uint segs,
    out float3 at[POINTS]) {
    float3 way = normalize(g.comb), lay = way - n * dot(way, n);
    float l = length(lay);
    float3 tx, ty;
    basis(n, tx, ty);
    lay = l > .05 ? lay / l : tx;
    float whirl = (vnoise(p * 23 + 3.7) - .5) * 2.4 * g.frizz + (vnoise(p * 71) - .5) * g.frizz;
    lay = normalize(lay + cross(n, lay) * whirl);
    float3 mess = float3(s.a, s.b, s.c) * 2 - 1;
    float lift = saturate(g.lift + (s.under ? .25 : 0));
    float3 d0 = normalize(n * (lift + .04) + lay * (1 - lift) + mess * g.frizz * .4);
    float3 d1 = normalize(lay + n * lerp(.06, .5, lift) + way * .35);
    bool hug = ball.w > 0 && s.length > ball.w * .5;
    float3 c = ball.xyz - p, q = 0;
    float part = s.length / segs, free = hug ? 1 / max(ball.w, 1e-3) : 1 / max(s.length, 1e-4);
    float3 up, side;
    basis(d0, up, side);
    float phase = 2 * PI * (frac(dot(pull + p, float3(37.1, 91.7, 53.3))) + s.c * .15);
    at[0] = 0;
    [loop]
    for (uint k = 1; k <= segs; k++) {
        float t = float(k) / segs, half_way = (k - .5) / segs;
        float3 d = normalize(lerp(d0, d1, g.bend * saturate(half_way * 1.6)));
        float drop = g.fall * saturate(half_way * s.length * free * 1.5);
        d = normalize(lerp(d, float3(0, -1, 0), drop) + mess.yzx * g.frizz * .12 * half_way + 1e-5);
        float3 next = q + d * part;
        if (hug) {
            float3 o = next - c;
            float r = length(o), least = ball.w * (1.01 + .03 * s.b);
            if (r < least) next = c + o * (least / max(r, 1e-5));
            next = q + normalize(next - q + 1e-7) * part;
        }
        q = next;
        float3 o = q;
        o += pull * clump * (s.under ? .35 : 1) * pow(t, .8);
        if (g.curl > 0) {
            float w = phase + 2 * PI * g.turns * t;
            o += (up * cos(w) + side * sin(w)) * g.curl * smoothstep(0, .3, t);
        }
        at[k] = o;
    }
}
