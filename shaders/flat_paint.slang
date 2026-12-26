#include "flat_lit.slang"

struct Push {
    Ref<Flat> f;
    Ref<Sprite> sprites;
    Ref<Layer> layers;
    Ref<float4> values;
    uint behind;
};
PASS(Push);

#ifdef WEB
[[vk::binding(4, 2)]] Texture2D<float4> BEHIND;
[[vk::binding(0, 3)]] Texture2D<float4> COLOR_SHEET;
[[vk::binding(1, 3)]] Texture2D<float4> NORMAL_SHEET;
[[vk::binding(2, 3)]] Texture2D<float4> GLOW_SHEET;
typealias SheetOf = Texture2D<float4>;
#define SHEET(t) t
#define COLOR_OF(s) COLOR_SHEET
#define NORMAL_OF(s) NORMAL_SHEET
#define GLOW_OF(s) GLOW_SHEET
#else
typealias SheetOf = uint;
#define BEHIND T2[pc.behind]
#define SHEET(t) T2[NonUniformResourceIndex(t)]
#define COLOR_OF(s) s.color
#define NORMAL_OF(s) s.normal
#define GLOW_OF(s) s.glow
#endif

struct V {
    float4 pos: SV_Position;
    [[vk::location(0)]] float2 uv: UV;
    [[vk::location(1)]] nointerpolation uint id: ID;
};

struct B {
    float4 pos: SV_Position;
    [[vk::location(0)]] float y: Y;
};
[shader("vertex")]
B back_vs(uint vi: SV_VertexID) {
    float2 q = float2(vi == 1 ? 3 : -1, vi == 2 ? 3 : -1);
    B o;
    o.pos = PLACED(float4(q, 0, 1));
    o.y = q.y * .5 + .5;
    return o;
}
[shader("fragment")]
float4 back_fs(B b): SV_Target {
    float t = saturate(b.y) * 3;
    uint i = min(uint(t), 2);
    float3 c = lerp(FLAT.back[i].rgb, FLAT.back[i + 1].rgb, smoothstep(0, 1, t - i));
    return float4(c + (hash12(b.pos.xy) - .5) * .004 * c, 1);
}

[shader("vertex")]
V vs(uint vi: SV_VertexID) {
    static const float2 Q[6] = { float2(0, 0), float2(1, 0), float2(1, 1), float2(0, 0), float2(1, 1), float2(0, 1) };
    uint id = vi / 6;
    Sprite s = pc.sprites[id];
    float2 q = Q[vi % 6], uv = lerp(s.uv.xy, s.uv.zw, q);
    float2 c = float2(q.x * 2 - 1, 1 - q.y * 2);
    float2 px = abs(s.uv.zw - s.uv.xy);
    float grow = s.outline >> 24 ? s.outline_width : 0;
    if (pc.layers[s.layer].blur > 0) grow = max(grow, 4);
    if (grow > 0 && (s.flags & (S_REPEAT | S_PLAIN | S_DOT)) == 0) {
        float2 g = grow * 2 / max(px, 1);
        uv += (q - .5) * g * (s.uv.zw - s.uv.xy);
        c *= 1 + g;
    }
    float2 p = s.pos + s.ax * c.x + s.ay * c.y;
    if (s.sway != 0) {
        float t = FLAT.time, w = sin(t * 1.7 + s.seed) * .6 + sin(t * 3.1 + s.seed * 2.3) * .3;
        p.x += s.sway * w * saturate(1 - q.y);
    }
    V o;
    o.pos = PLACED(float4((p + FLAT.nudge) / FLAT.half_size * float2(1, -1), 0, 1));
    o.uv = uv;
    o.id = id;
    return o;
}

float level(Sprite s, float2 uv) {
    float2 dx = ddx(uv), dy = ddy(uv);
    float l = .5 * log2(max(max(dot(dx, dx), dot(dy, dy)), 1e-8));
    float blur = pc.layers[s.layer].blur;
    if (blur > 0) {
        float per = length(dx) * FLAT.texels;
        l = max(l, log2(max(blur * per, 1)));
    }
    return max(l, 0);
}
float4 read(SheetOf tex, Sprite s, float2 uv, float lod) {
    float2 size = tex_size(tex);
    if (s.flags & S_REPEAT) {
        uv = s.cell.xy + frac((uv - s.cell.xy) / (s.cell.zw - s.cell.xy)) * (s.cell.zw - s.cell.xy);
    } else {
        uv = clamp(uv, s.cell.xy - 3.5, s.cell.zw + 3.5);
    }
    if (FLAT.pixel) return SHEET(tex).SampleLevel(S_POINT, (floor(uv) + .5) / size, 0);
    return SHEET(tex).SampleLevel(S_LINEAR, uv / size, lod);
}
float2 tex_size(SheetOf id) {
    uint w, h;
    SHEET(id).GetDimensions(w, h);
    return float2(w, h);
}

float4 surface(Sprite s, float2 uv, float lod) {
    if (s.flags & S_PLAIN) return float4(s.tint.rgb * s.tint.a, s.tint.a);
    if (s.flags & S_DOT) {
        float2 q = (uv - s.uv.xy) / (s.uv.zw - s.uv.xy) * 2 - 1;
        float a = saturate(1 - length(q));
        a = FLAT.pixel ? (a > .25 ? 1 : 0) : a * a * (3 - 2 * a);
        a *= s.tint.a;
        return float4(s.tint.rgb * a, a);
    }
    float4 c = read(COLOR_OF(s), s, uv, lod);
    if (s.outline >> 24) {
        float4 o = rgba8(s.outline);
        float w = s.outline_width, m = 0;
        for (int i = 0; i < 8; i++) {
            float a = i * PI / 4;
            m = max(m, read(COLOR_OF(s), s, uv + float2(cos(a), sin(a)) * w, lod).a);
        }
        float3 l = pow(o.rgb, 2.2);
        c += float4(l, 1) * (o.a * m * (1 - c.a));
    }
    return c * float4(s.tint.rgb * s.tint.a, s.tint.a);
}
float4 facing(Sprite s, float2 uv, float lod) {
    if (s.normal == NONE || (s.flags & (S_PLAIN | S_DOT))) return float4(0, 0, 1, 1);
    float4 map = read(NORMAL_OF(s), s, uv, lod);
    float3 n = map.xyz * 2 - 1;
    float2 x = normalize(s.ax + 1e-9), y = normalize(s.ay + 1e-9);
    if (s.uv.z < s.uv.x) x = -x;
    if (s.uv.w < s.uv.y) y = -y;
    return float4(normalize(float3(x * n.x + y * n.y, max(n.z, .05))), map.a);
}
float ripple(Sprite s, float y) {
    if ((s.flags & S_MIRROR) == 0) return 0;
    float m = (y + FLAT.origin.y) / FLAT.texels, t = FLAT.time;
    float by = (sin(m * 9 + t * 2.1) * .6 + sin(m * 21 - t * 3.3) * .4) * pc.layers[s.layer].ripple * FLAT.texels;
    return FLAT.pixel ? round(by) : by;
}
float4 finish(Sprite s, V v, float4 c, float3 light, float3 shine, float lod) {
    Layer l = pc.layers[s.layer];
    c.rgb = c.rgb * light + shine * c.a;
    if (s.glow != NONE) c.rgb += read(GLOW_OF(s), s, v.uv, lod).rgb * s.glow_power * s.tint.a * step(.001, c.a);
    float4 flash = rgba8(s.flash);
    c.rgb = lerp(c.rgb, pow(flash.rgb, 2.2) * 1.4 * c.a, flash.a);
    if (s.dissolve > 0) {
        float2 g = FLAT.pixel ? floor(v.uv) : v.uv;
        float n = value2(g * .22 + s.seed) * .65 + value2(g * .7) * .35, d = n - s.dissolve * 1.05;
        c = d < 0 ? 0 : c;
        c.rgb += c.a * float3(3, 1.1, .3) * saturate(1 - d / .09) * saturate(s.dissolve * 8);
    }
    c *= float4(l.tint.rgb * l.tint.a, l.tint.a);
    c.rgb = lerp(c.rgb, FLAT.haze * c.a, l.haze);
    if (s.flags & S_ADD) c.a = 0;
    return c;
}

#ifdef EFFECT
struct Point {
    float2 uv;
    float2 screen;
    float2 size;
    float4 color;
    float3 glow;
    float3 normal;
    float gloss;
    float time;
    float seed;
    float4 values;
    Sprite sprite;
    float4 look(float2 at) {
        return surface(sprite, lerp(sprite.uv.xy, sprite.uv.zw, at), 0);
    }
    float3 behind(float2 by) {
        return BEHIND.SampleLevel(S_LINEAR, clamp(screen + by, .001, .999), 0).rgb;
    }
};
#endif

[shader("fragment")]
float4 fs(V v): SV_Target {
    Sprite s = pc.sprites[v.id];
    float lod = level(s, v.uv);
    v.uv.x += ripple(s, v.pos.y);
    float4 c = surface(s, v.uv, lod), map = facing(s, v.uv, lod);
    float3 n = map.xyz;
    float gloss = s.gloss * map.w;
#ifdef EFFECT
    Point p;
    p.uv = (v.uv - s.uv.xy) / (s.uv.zw - s.uv.xy);
    p.screen = v.pos.xy / FLAT.size;
    p.size = abs(s.uv.zw - s.uv.xy);
    p.color = c;
    p.glow = 0;
    p.normal = n;
    p.gloss = gloss;
    p.time = FLAT.time;
    p.seed = s.seed;
    p.values = pc.values[s.flags >> 8];
    p.sprite = s;
    effect(p);
    c = p.color;
    n = p.normal;
    gloss = p.gloss;
#endif
    if (c.a < .002) discard;
    float3 light = 1, shine = 0;
    if (FLAT.lit && s.lit > 0) {
        light = lerp(1, received(FLAT, v.pos.xy, n), s.lit);
        if (gloss > 0) shine = gleam(FLAT, v.pos.xy, n, gloss) * s.lit;
    }
    float4 o = finish(s, v, c, light, shine, lod);
#ifdef EFFECT
    o.rgb += p.glow * o.a;
#endif
    return o;
}
[shader("fragment")]
float4 emit_fs(V v): SV_Target {
    Sprite s = pc.sprites[v.id];
    float lod = level(s, v.uv);
    float4 c = surface(s, v.uv, lod);
    if (c.a < .002) discard;
    Layer l = pc.layers[s.layer];
    if (s.flags & S_ADD) return float4(c.rgb * l.ground, 0);
    float3 e = 0;
    if (s.glow != NONE) e = read(GLOW_OF(s), s, v.uv, lod).rgb * s.glow_power * s.tint.a;
    float2 uv = v.pos.xy / FLAT.halo + FLAT.slide;
    if (HARD_OF(FLAT).SampleLevel(S_LINEAR, uv, 0).x > .5 && s.lit > 0)
        e += c.rgb * received(FLAT, uv * FLAT.size, facing(s, v.uv, lod).xyz) * FLAT.bounce * s.lit;
    return float4(e, c.a) * l.ground;
}
[shader("fragment")]
float4 multiply_fs(V v): SV_Target {
    Sprite s = pc.sprites[v.id];
    float4 c = surface(s, v.uv, level(s, v.uv));
    return float4(1 - c.a + c.rgb, 1);
}
