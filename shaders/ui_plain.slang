#include "common.slang"
#include "math.slang"
#include "ui_ring.slang"

struct Corner {
    float4 pos;
    float2 q;
    float2 uv;
    float4 clip;
    float4 color;
    float4 color2;
    float4 shape;
    float4 ends;
    float3 more;
    float2 scale;
};
struct Push {
    Corner* corners;
    uint tex;
    uint pad;
};
[[vk::push_constant]] Push pc;

struct V {
    float4 pos: SV_Position;
    [[vk::location(0)]] float4 place: PLACE;
    [[vk::location(1)]] float4 clip: CLIP;
    [[vk::location(2)]] float2 scale: SCALE;
    [[vk::location(3)]] nointerpolation float4 color: COLOR;
    [[vk::location(4)]] nointerpolation float4 color2: SECOND;
    [[vk::location(5)]] nointerpolation float4 shape: SHAPE;
    [[vk::location(6)]] nointerpolation float4 ends: ENDS;
    [[vk::location(7)]] nointerpolation float3 more: MORE;
};

[shader("vertex")]
V vs(uint vi: SV_VertexID) {
    static const uint ORDER[6] = { 0, 1, 2, 0, 2, 3 };
    Corner c = pc.corners[vi / 6 * 4 + ORDER[vi % 6]];
    V o;
    o.pos = c.pos;
    o.place = float4(c.q, c.uv);
    o.clip = c.clip;
    o.scale = c.scale;
    o.color = c.color;
    o.color2 = c.color2;
    o.shape = c.shape;
    o.ends = c.ends;
    o.more = c.more;
    return o;
}

float4 clipped(V v, float4 c) { return any(v.clip < 0) ? float4(0) : c * v.more.z; }
float width(V v) { return max(v.scale.x, 1e-4) * .7; }
float letter_width(V v) {
    return clamp(width(v) * v.shape.z, 1e-4, max(.5 - v.more.y - v.more.x, .05));
}
float rounded(V v) {
    float2 h = v.shape.xy * .5, p = abs(v.place.xy - h) - h + v.shape.z;
    return length(max(p, 0)) + min(max(p.x, p.y), 0) - v.shape.z;
}
float4 over(float4 a, float4 b) { return a + b * (1 - a.a); }

[shader("fragment")]
float4 fs_plain(V v): SV_Target {
    float4 c = lerp(v.color, v.color2, saturate(v.place.z));
    c.a *= 1 - smoothstep(-.7, max(v.shape.w, .7), rounded(v));
    return clipped(v, float4(c.rgb * c.a, c.a));
}

[shader("fragment")]
float4 fs_ring(V v): SV_Target {
    float2 h = v.shape.xy * .5, p = v.place.xy - h;
    float r = length(p), inner = v.shape.z, e = ring_edge(h.x, v.shape.w, max(v.scale.x, 1e-4));
    float turn = frac(atan2(p.x, -p.y) / (2 * PI) + 1);
    float4 c = lerp(v.color, v.color2, saturate(v.place.z));
    c.a *= smoothstep(h.x, h.x - e, r) * smoothstep(inner - e, inner, r) * (turn <= v.more.x ? 1 : 0);
    return clipped(v, float4(c.rgb * c.a, c.a));
}

[shader("fragment")]
float4 fs_font(V v): SV_Target {
    float d = T2[pc.tex].SampleLevel(S_LINEAR, v.place.zw, 0).r, w = letter_width(v);
    float k = smoothstep(.5 - w, .5 + w, d + v.more.x) * v.color.a;
    float s = smoothstep(0, .62, d);
    s *= s * v.shape.w * v.color.a;
    float edge = v.more.y;
    float e = smoothstep(.5 - edge - w, .5 - edge + w, d + v.more.x) * v.color2.a * v.color.a * (edge > 0 ? 1 : 0);
    float4 c = over(float4(v.color.rgb * k, k), float4(v.color2.rgb * e, e));
    return clipped(v, over(c, float4(0, 0, 0, s)));
}

[shader("fragment")]
float4 fs_letter(V v): SV_Target {
    float d = T2[pc.tex].SampleLevel(S_LINEAR, v.place.zw, 0).r + v.more.x, w = letter_width(v), edge = v.more.y;
    float a = smoothstep(.5 - w, .5 + w, d) * v.color.a;
    float e = smoothstep(.5 - edge - w, .5 - edge + w, d) * v.color2.a * v.color.a * (edge > 0 ? 1 : 0);
    float s = smoothstep(0, .62, d);
    float4 c = over(float4(v.color.rgb * a, a), float4(v.color2.rgb * e, e));
    return clipped(v, over(c, float4(0, 0, 0, s * s * v.shape.w * v.color.a)));
}

[shader("fragment")]
float4 fs_picture(V v): SV_Target {
    float4 c = T2[pc.tex].SampleLevel(S_LINEAR, v.place.zw, v.scale.y) * v.color;
    float w = width(v);
    c.a *= 1 - smoothstep(-w, w, rounded(v));
    return clipped(v, float4(c.rgb * c.a, c.a));
}

[shader("fragment")]
float4 fs_stroke(V v): SV_Target {
    float2 b = v.ends.zw - v.ends.xy, p = v.place.xy - v.ends.xy;
    float t = saturate(dot(p, b) / max(dot(b, b), 1e-6)), w = width(v);
    float4 c = lerp(v.color, v.color2, t);
    c.a *= 1 - smoothstep(-w, max(v.shape.w, w), length(p - b * t) - v.more.x);
    return clipped(v, float4(c.rgb * c.a, c.a));
}

[shader("fragment")]
float4 fs_box(V v): SV_Target {
    float d = rounded(v), w = width(v), edge = v.more.y;
    float inner = edge > 0 ? 1 - smoothstep(-w, w, d + edge) : 1;
    float4 c = v.color;
    c.a *= 1 - v.more.x * saturate(v.place.y / v.shape.y);
    c = lerp(v.color2, c, inner);
    return clipped(v, float4(c.rgb, 1) * c.a * (1 - smoothstep(-w, max(v.shape.w, w), d)));
}
