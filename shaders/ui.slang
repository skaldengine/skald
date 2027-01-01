#include "common.slang"
#include "math.slang"
#include "ui_shapes.slang"
#include "ui_ring.slang"
#ifdef OWN
#include "own_ui.slang"
#endif

PASS(Push);

struct V {
    float4 pos: SV_Position;
    [[vk::location(0)]] float2 q: Q;
    [[vk::location(1)]] nointerpolation uint id: ID;
    [[vk::location(2)]] float3 at: AT;
};

[shader("vertex")]
V vs(uint vi: SV_VertexID) {
    static const float2 Q[6] = { float2(0, 0), float2(1, 0), float2(1, 1), float2(0, 0), float2(1, 1), float2(0, 1) };
    Item i = pc.items[vi / 6];
    float2 q = Q[vi % 6];
    bool whole = i.kind == 1 || i.kind == 4 || i.kind == 8;
    float pad = whole ? 0 : i.soft + 1;
    float2 p = i.rect.xy - pad + q * (i.rect.zw + pad * 2);
    V o;
    o.pos = PLACED(float4(p / pc.size * 2 - 1, 0, 1));
    o.at = float3(p, 0);
    if (i.frame > 0) {
        UiFrame f = pc.frames[i.frame - 1];
        float3 h = float3(dot(f.m0, float3(p, 1)), dot(f.m1, float3(p, 1)), dot(f.m2, float3(p, 1)));
        o.pos = PLACED(float4(h.xy / pc.size * 2 - h.z, 0, h.z));
        o.at.z = h.z;
    }
    o.q = whole ? q : (q * (i.rect.zw + pad * 2) - pad);
    o.id = vi / 6;
    return o;
}

float framed(V v, uint frame) {
    if (frame == 0) return 1;
    UiFrame f = pc.frames[frame - 1];
    if (any(v.at.xy < f.clip.xy) || any(v.at.xy > f.clip.zw)) return 0;
    float a = f.alpha;
#ifndef WEB
    if (f.hide > 0) {
        float z = T2[pc.depth].SampleLevel(S_POINT, v.pos.xy / pc.f->out_res, 0).x;
        a *= saturate((pc.f->near / max(z, 1e-7) - v.at.z) / f.hide + 1);
    }
#endif
    return a;
}

#ifdef OWN
float4 own_item(Item i, float2 q) {
    own::Ui u;
    u.uv = q;
    u.size = i.rect.zw / i.edge;
    u.at = q * u.size;
    u.color = i.color;
    u.time = pc.f->time;
    u.pixel = max(max(fwidth(u.at.x), fwidth(u.at.y)), 1e-6);
    u.sheet = i.sheet;
    float4 h = pc.f->own[i.own];
    return own_clean(own_ui_of(pc.f, uint(h.x), uint(h.y), u));
}
#endif

[shader("fragment")]
float4 fs(V v): SV_Target {
    Item i = pc.items[v.id];
    if (i.kind == 1) {
        float2 uv = lerp(i.uv.xy, i.uv.zw, v.q);
        float d = FONT.SampleLevel(S_LINEAR, uv, 0).r;
        float w = letter_edge(i, v.q);
        float a = smoothstep(.5 - w, .5 + w, d + i.param);
        float sh = smoothstep(0, .62, d);
        sh *= sh * i.soft;
        float k = a * i.color.a;
        float4 c = float4(i.color.rgb * k, k);
        if (i.edge > 0) {
            float e = smoothstep(.5 - i.edge - w, .5 - i.edge + w, d + i.param) * i.color2.a * i.color.a;
            c = over(c, float4(i.color2.rgb * e, e));
        }
        return over(c, float4(0, 0, 0, sh * i.color.a)) * framed(v, i.frame);
    }
    if (i.kind == 4) return letter(i, v.q) * framed(v, i.frame);
    if (i.kind == 5) return picture(i, v.q) * framed(v, i.frame);
    if (i.kind == 6) return stroke(i, v.q) * framed(v, i.frame);
    if (i.kind == 7) return box(i, v.q) * framed(v, i.frame);
    if (i.kind == 8) {
#ifdef OWN
        return own_item(i, v.q) * framed(v, i.frame);
#else
        return 0;
#endif
    }
    float2 h = i.rect.zw * .5, p = abs(v.q - h) - h + i.radius;
    float d = length(max(p, 0)) + min(max(p.x, p.y), 0) - i.radius;
    float a = 1 - smoothstep(-.7, max(i.soft, .7), d);
    float t = v.q.x / max(i.rect.z, 1);
    float4 c = lerp(i.color, i.color2, i.kind == 2 ? saturate(v.q.y / max(i.rect.w, 1)) : saturate(t));
    if (i.kind == 3) {
        float r = length(v.q - h), e = ring_edge(h.x, i.soft, pixel(v.q));
        float ang = atan2(v.q.x - h.x, h.y - v.q.y) / (2 * PI);
        ang = frac(ang + 1);
        a = smoothstep(h.x, h.x - e, r) * smoothstep(i.radius - e, i.radius, r) * (ang <= i.param ? 1 : 0);
    }
    a *= c.a * framed(v, i.frame);
    return float4(c.rgb * a, a);
}
