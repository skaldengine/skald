// Staub in der Luft: Körnchen, die nur aufleuchten, wo Licht hinfällt. Ihr Licht kommt aus dem Volumennebel und kennt
// deshalb Schatten und Lichtkegel.
#include "mask.slang"
#include "math.slang"
#include "mist_shape.slang"
#include "noise.slang"
#include "view.slang"

struct Push {
    Frame* f;
    uint fog; // Licht je Nebelzelle
    uint depth;
    float dust; // überall in der Luft
};
[[vk::push_constant]] Push pc;

struct V {
    float4 pos: SV_Position;
    [[vk::location(0)]] float2 uv: UV;
    [[vk::location(1)]] nointerpolation float4 color: COLOR;
};
static const float2 Q[6] = { float2(-1, -1), float2(1, -1), float2(1, 1), float2(-1, -1), float2(1, 1), float2(-1, 1) };

[shader("vertex")]
V motes_vs(uint vi: SV_VertexID) {
    Frame* f = pc.f;
    uint n = vi / 6, s = pcg(n * 6151 + 29);
    float3 r = float3(rnd(s), rnd(s), rnd(s));
    float grain = rnd(s), ph = rnd(s) * 6.28, t = f->time;
    // Drei Kästen um die Kamera, damit nahe Körner nicht zu dicht und ferne nicht zu dünn stehen
    float box = n % 4 == 0 ? 3 : n % 4 == 1 ? 7 : 16;
    float2 way = f->air->drift * float2(.0375, .04689);
    float3 p = r * box + float3(way.x, -(.012 + .02 * grain) * t, way.y);
    p += .10 * float3(sin(t * .31 + ph), sin(t * .23 + ph * 2.1) * .7, cos(t * .27 + ph * 1.3));
    p = f->cam + (frac((p - (f->cam - f->origin)) / box) - .5) * box;
    float dust = pc.dust;
    for (uint k = 0; k < f->mists_n; k++) {
        Mist m = f->mists[k];
        if (m.dust > 0) dust += m.dust * saturate(mist_body(m, mist_local(m, p)) * 3);
    }
    V o;
    o.uv = Q[vi % 6];
    o.pos = float4(2, 2, 2, 1);
    o.color = 0;
    float4 q = mul(f->vp, float4(p, 1));
    if (float(n % 97) / 97 >= dust || q.w < .15) return o;
    float2 uv = q.xy / q.w * .5 + .5;
    if (any(uv < 0) || any(uv > 1)) return o;
    float4 light = T3[pc.fog].SampleLevel(S_LINEAR, float3(uv, pow(saturate(q.w / f->fog_far), 1 / 2.2)), 0);
    float size = lerp(.0006, .0022, grain * grain), px = size / (pixel_size(f) * q.w);
    float seen = saturate(px / 1.2);
    size *= max(1, 1.2 / max(px, .01));
    // Körner drehen sich: Mal blitzt eine Fläche, mal nur die Kante
    float turn = .35 + .65 * sq(.5 + .5 * sin(t * (1 + 3 * grain) + ph * 5));
    float edge = smoothstep(box * .5, box * .34, length(p - f->cam)) * smoothstep(.2, .7, q.w);
    o.color = float4(light.rgb / max(light.a, 1e-5) * 4 * turn, seen * edge);
    float3 rt = float3(f->view[0].xyz), up = float3(f->view[1].xyz);
    o.pos = mul(f->vp, float4(p + (rt * o.uv.x + up * o.uv.y) * size, 1));
    return o;
}

[shader("fragment")]
Over motes_fs(V v) {
    float r = length(v.uv);
    if (r > 1) discard;
    float z = T2[pc.depth].Load(int3(v.pos.xy, 0)).x;
    if (z > v.pos.z) discard;
    return over(pc.f, float4(v.color.rgb * v.color.a * smoothstep(1, .2, r), 0));
}
