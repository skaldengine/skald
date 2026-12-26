#pragma once
#include "common.slang"

struct Item {
    float4 rect;
    float4 uv;
    float4 color;
    float4 color2;
    float radius;
    float soft;
    uint kind;
    float param;
    uint sheet;
    uint frame;
    float edge;
    uint own;
};
struct UiFrame {
    float3 m0;
    float3 m1;
    float3 m2;
    float alpha;
    float hide;
    float pad;
    float4 clip;
};
struct Push {
    Ref<Item> items;
    Ref<UiFrame> frames;
    Ref<Frame> f;
    float2 size;
    uint font;
    uint depth;
};

#ifdef WEB
[[vk::binding(0, 2)]] Texture2D<float4> FONT;
[[vk::binding(0, 3)]] Texture2D<float4> SHEET;
#define SHEET_OF(i) SHEET
#else
#define FONT T2[pc.font]
#define SHEET_OF(i) T2[NonUniformResourceIndex(i.sheet)]
#endif

float4 over(float4 a, float4 b) { return a + b * (1 - a.a); }

float pixel(float2 p) { return max((length(ddx(p)) + length(ddy(p))) * .5, 1e-4); }
float letter_edge(Item i, float2 q) {
    return clamp(pixel(q * i.rect.zw) * i.radius * .7, 1e-4, max(.5 - i.edge - i.param, .05));
}

float4 letter(Item i, float2 q) {
    float2 uv = lerp(i.uv.xy, i.uv.zw, q);
    float d = SHEET_OF(i).SampleLevel(S_LINEAR, uv, 0).r + i.param;
    float w = letter_edge(i, q);
    float a = smoothstep(.5 - w, .5 + w, d) * i.color.a;
    float4 c = float4(i.color.rgb * a, a);
    if (i.edge > 0) {
        float e = smoothstep(.5 - i.edge - w, .5 - i.edge + w, d) * i.color2.a * i.color.a;
        c = over(c, float4(i.color2.rgb * e, e));
    }
    float s = smoothstep(0, .62, d);
    return over(c, float4(0, 0, 0, s * s * i.soft * i.color.a));
}

float rounded(float2 q, float2 size, float r) {
    float2 h = size * .5, p = abs(q - h) - h + r;
    return length(max(p, 0)) + min(max(p.x, p.y), 0) - r;
}

float4 picture(Item i, float2 q) {
    float2 uv = lerp(i.uv.xy, i.uv.zw, q / i.rect.zw);
    float4 c = SHEET_OF(i).Sample(S_LINEAR, uv) * i.color;
    float d = rounded(q, i.rect.zw, i.radius), w = pixel(q) * .7;
    float a = c.a * (1 - smoothstep(-w, w, d));
    return float4(c.rgb * a, a);
}

float4 stroke(Item i, float2 q) {
    float2 a = i.uv.xy, b = i.uv.zw - a, p = q - a;
    float t = saturate(dot(p, b) / max(dot(b, b), 1e-6));
    float d = length(p - b * t) - i.param, w = pixel(q) * .7;
    float4 c = lerp(i.color, i.color2, t);
    float k = c.a * (1 - smoothstep(-w, max(i.soft, w), d));
    return float4(c.rgb * k, k);
}

float4 box(Item i, float2 q) {
    float d = rounded(q, i.rect.zw, i.radius), w = pixel(q) * .7;
    float a = 1 - smoothstep(-w, max(i.soft, w), d);
    float inner = 1 - smoothstep(-w, w, d + i.edge);
    float4 c = i.color;
    c.a *= 1 - i.param * saturate(q.y / i.rect.w);
    c = lerp(i.color2, c, i.edge > 0 ? inner : 1);
    return float4(c.rgb, 1) * c.a * a;
}
