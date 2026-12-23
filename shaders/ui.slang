// Oberfläche: Rechtecke, Balken und Schrift als scharfe Abstandsfelder in jeder Auflösung.
#include "common.slang"
#include "math.slang"

/// kind: 0 Rechteck, 1 Schrift, 2 Verlauf nach unten, 3 Ring, 4 Strich von rect.xy nach rect.zw, `radius` halb so dick
struct Item {
    float4 rect;
    float4 uv;
    float4 color;
    float4 color2;
    float radius;
    float soft;
    uint kind;
    float param;
};
struct Push {
    Item* items;
    float2 size;
    uint font;
};
[[vk::push_constant]] Push pc;

struct V {
    float4 pos: SV_Position;
    [[vk::location(0)]] float2 q: Q;
    [[vk::location(1)]] nointerpolation uint id: ID;
};

[shader("vertex")]
V vs(uint vi: SV_VertexID) {
    static const float2 Q[6] = { float2(0, 0), float2(1, 0), float2(1, 1), float2(0, 0), float2(1, 1), float2(0, 1) };
    Item i = pc.items[vi / 6];
    float2 q = Q[vi % 6];
    float pad = i.kind == 1 ? 0 : i.soft + 1;
    float2 p = i.rect.xy - pad + q * (i.rect.zw + pad * 2);
    V o;
    if (i.kind == 4) {
        float2 d = i.rect.zw - i.rect.xy;
        d /= max(length(d), 1e-3);
        float side = (q.y * 2 - 1) * (i.radius + 1);
        p = lerp(i.rect.xy, i.rect.zw, q.x) + float2(-d.y, d.x) * side;
        q.y = side;
    }
    o.pos = float4(p / pc.size * 2 - 1, 0, 1);
    o.q = i.kind == 1 || i.kind == 4 ? q : (q * (i.rect.zw + pad * 2) - pad);
    o.id = vi / 6;
    return o;
}

[shader("fragment")]
float4 fs(V v): SV_Target {
    Item i = pc.items[v.id];
    if (i.kind == 1) {
        float2 uv = lerp(i.uv.xy, i.uv.zw, v.q);
        float d = T2[pc.font].SampleLevel(S_LINEAR, uv, 0).r;
        float w = max(fwidth(d), 1e-4);
        float a = smoothstep(.5 - w * .7, .5 + w * .7, d + i.param);
        float sh = smoothstep(0, .62, d);
        sh *= sh * i.soft;
        float k = a * i.color.a;
        float s = sh * (1 - k) * i.color.a;
        return float4(i.color.rgb * k, k + s);
    }
    if (i.kind == 4) {
        float a = saturate(i.radius + .5 - abs(v.q.y)) * i.color.a;
        return float4(i.color.rgb * a, a);
    }
    float2 h = i.rect.zw * .5, p = abs(v.q - h) - h + i.radius;
    float d = length(max(p, 0)) + min(max(p.x, p.y), 0) - i.radius;
    float a = 1 - smoothstep(-.7, max(i.soft, .7), d);
    float t = v.q.x / max(i.rect.z, 1);
    float4 c = lerp(i.color, i.color2, i.kind == 2 ? saturate(v.q.y / max(i.rect.w, 1)) : saturate(t));
    if (i.kind == 3) {
        float r = length(v.q - h) / h.x;
        float ang = atan2(v.q.x - h.x, h.y - v.q.y) / (2 * PI);
        ang = frac(ang + 1);
        a = smoothstep(1, .96, r) * smoothstep(i.radius / h.x - .04, i.radius / h.x, r) * (ang <= i.param ? 1 : 0);
    }
    a *= c.a;
    return float4(c.rgb * a, a);
}
