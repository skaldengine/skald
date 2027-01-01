#define RASTER
#include "ambient.slang"
#include "brdf.slang"
#include "cloud_shade.slang"
#include "ground_maps.slang"
#include "mask.slang"
#include "math.slang"
#include "raster_air.slang"
#include "raster_mirror.slang"
#include "raster_water_types.slang"
#include "sky.slang"
#include "sun_shadow.slang"
#include "view.slang"

struct Push {
    Ref<Frame> f;
    Ref<Pool> pools;
    Ref<Bank> banks;
    Ref<Piece> pieces;
    float4 frame;
    uint eye_pool;
    uint mirror;
    uint waves;
    uint depth;
    uint face;
    uint front;
    uint before;
};
PASS(Push);

static const float WATER_FAR = 1e4;

#ifdef WEB
[[vk::binding(0, 2)]] StructuredBuffer<Pool> POOLS;
[[vk::binding(1, 2)]] StructuredBuffer<Bank> BANKS;
[[vk::binding(2, 2)]] StructuredBuffer<Piece> PIECES;
[[vk::binding(3, 2)]] Texture2D<float4> WAVES;
[[vk::binding(4, 2)]] Texture2D<float> DEPTH;
[[vk::binding(5, 2)]] Texture2D<float4> FACE;
[[vk::binding(6, 2)]] Texture2D<float> FRONT;
[[vk::binding(7, 2)]] Texture2D<float4> BEFORE;
Pool pool_at(uint i) { return POOLS[i]; }
Bank bank_at(uint i) { return BANKS[i]; }
Piece piece_at(uint i) { return PIECES[i]; }
float4 tile_at(float2 uv, float level) { return WAVES.SampleLevel(S_REPEAT, uv, level); }
float front_at(int2 px) { return DEPTH.Load(int3(px, 0)); }
float4 face_at(int2 px) { return FACE.Load(int3(px, 0)); }
float water_front(int2 px) { return FRONT.Load(int3(px, 0)); }
float3 before_at(float2 uv) { return BEFORE.SampleLevel(S_LINEAR, uv, 0).rgb; }
#else
Pool pool_at(uint i) { return pc.pools[i]; }
Bank bank_at(uint i) { return pc.banks[i]; }
Piece piece_at(uint i) { return pc.pieces[i]; }
float4 tile_at(float2 uv, float level) { return T2[pc.waves].SampleLevel(S_REPEAT, uv, level); }
float front_at(int2 px) { return T2[pc.depth].Load(int3(px, 0)).x; }
float4 face_at(int2 px) { return T2[pc.face].Load(int3(px, 0)); }
float water_front(int2 px) { return T2[pc.front].Load(int3(px, 0)).x; }
float3 before_at(float2 uv) { return T2[pc.before].SampleLevel(S_LINEAR, uv, 0).rgb; }
#endif

static const float WIDE = 9, NARROW = 3.4, CALM = 47, TEXELS = 256;
static const float2 AHEAD = float2(1, 0), ASIDE = float2(.848, .53);
static const float2 LEFT = float2(.77, .638), RIGHT = float2(.6, -.8);
static const uint2 QUAD[6] = { uint2(0, 0), uint2(1, 0), uint2(1, 1), uint2(0, 0), uint2(1, 1), uint2(0, 1) };

struct Sheet {
    float4 pos: SV_Position;
    [[vk::location(0)]] float3 world: WORLD;
    [[vk::location(1)]] float4 flow: FLOW;
    [[vk::location(2)]] float3 normal: NORMAL;
    [[vk::location(3)]] float2 uv: UV;
    [[vk::location(4)]] nointerpolation uint pool: POOL;
    [[vk::location(5)]] float rim: RIM;
};

[shader("vertex")]
Sheet face_vs(uint vi: SV_VertexID, uint ii: SV_InstanceID) {
    Scene f = scene(pc.f);
    Piece a = piece_at(ii);
    uint q = vi / CORNERS;
    uint2 c = uint2(q % SIDE, q / SIDE) + QUAD[vi % CORNERS];
    Sheet o;
    o.pool = a.pool;
    if (a.rows == 0) {
        float2 p = a.at + a.size * float2(c) / SIDE;
        o.world = float3(p.x, pool_at(a.pool).level, p.y);
        o.flow = 0;
        o.normal = float3(0, 1, 0);
        o.uv = p;
        o.rim = 1;
    } else {
        Bank b = bank_at(min(a.first + c.y * a.rows * (SIDE + 1), a.last) + c.x);
        o.world = b.pos;
        o.flow = float4(b.flow, b.steep, b.turb);
        o.normal = b.normal;
        o.uv = b.uv;
        o.rim = b.rim;
    }
    o.pos = PLACED(mul(f.vp, float4(o.world, 1)));
    return o;
}

float2 turned(float2 p, float2 to) { return float2(dot(p, to), dot(p, float2(-to.y, to.x))); }
float2 back(float2 p, float2 to) { return to * p.x + float2(-to.y, to.x) * p.y; }
float4 ripples(float2 p, float2 to_p, float2 q, float2 to_q, float px) {
    float4 a = tile_at(turned(p, to_p) / WIDE, log2(max(px * TEXELS / WIDE, 1)));
    float4 b = tile_at(turned(q, to_q) / NARROW, log2(max(px * TEXELS / NARROW, 1)));
    float gust = .5 + 1.15 * tile_at(p.yx / CALM, log2(max(px * TEXELS / CALM, 1))).z;
    return float4((back(a.xy, to_p) + back(b.xy, to_q) * .8) * gust, (a.z + b.z) * .5, a.w);
}
float froth(float amount, float noise, float wide) {
    float lost = .24 * smoothstep(.05, 1.2, wide);
    float cover = smoothstep(1.02 - amount - lost, 1.5 - amount * .62 + lost, noise + .1);
    return cover * sqrt(sqrt(cover)) * saturate(amount * 2);
}

[shader("fragment")]
float4 face_fs(Sheet v): SV_Target {
    Scene f = scene(pc.f);
    int2 px = int2(v.pos.xy);
    float bed = front_at(px);
    if (bed > v.pos.z) discard;
    Pool w = pool_at(v.pool);
    if (w.bound > 0 && water_at(f, v.world.xz) < w.level - .5) discard;
    float3 d = v.world - f.cam;
    float dist = max(length(d), 1e-3), steep = saturate(v.flow.z), speed = length(v.flow.xy);
    float down = abs(d.y) / dist, wide = dist * pixel_size(f) / max(max(down, steep), .12);
    float t = f.time, strong = w.waves * .16 + .02 * saturate(air(f).rain * 2);
    float4 r;
    if (speed > .03) {
        float2 p = float2(v.uv.x, v.uv.y - t * w.speed * 4.5), way = v.flow.xy / speed;
        r = ripples(p.yx, LEFT, p.yx * float2(1.13, 1) + 5, RIGHT, wide);
        r.xy = way * r.x + float2(-way.y, way.x) * r.y;
        strong *= 1 + min(speed, 4) * .4 + v.flow.w;
    } else {
        r = ripples(v.world.xz - float2(.62, .21) * t, AHEAD, v.world.xz + float2(.17, .43) * t, ASIDE, wide);
    }
    if (v.rim < min(r.z, 1) * .55) discard;
    float2 slope = r.xy * strong * (1 - steep * .7);
    float3 n = normalize(normalize(v.normal) + float3(-slope.x, 0, -slope.y));
    float way = bed > 0 ? f.near / bed - f.near / v.pos.z : 1e3;
    float shore = smoothstep(.16, 0, way * dist * v.pos.z / f.near * down) * smoothstep(.3, .55, r.z);
    shore *= .1 + min(speed, 2) * .34 + w.waves * .3;
    float fast = smoothstep(.06, .45, steep + (r.z - .5) * .2) * 1.15 + smoothstep(1.2, 3.5, speed) * .35;
    fast = (fast + v.flow.w * 1.1) * smoothstep(.1, 1, v.rim);
    float foam = froth(saturate((shore + fast) * w.foam), r.z, wide);
    return float4(oct_enc(n), foam, float(v.pool) + 1);
}

struct Seen {
    float3 d, p, n;
    float dist, way, down, foam;
    uint pool;
    bool wet, under;
};

[shader("vertex")]
float4 paint_vs(uint vi: SV_VertexID): SV_Position {
    return PLACED(float4(lerp(pc.frame.xy, pc.frame.zw, float2(QUAD[vi % CORNERS])), 0, 1));
}

Seen seen_at(Scene f, int2 px, float2 uv) {
    Seen s;
    float4 face = face_at(px);
    s.wet = face.w > .5;
    s.under = pc.eye_pool != NONE;
    s.pool = s.under ? pc.eye_pool : uint(face.w + .5) - 1;
    s.d = ray_dir(f, uv);
    s.n = float3(0, 1, 0);
    s.dist = s.foam = 0;
    float cosine = max(dot(s.d, -float3(f.view[2].xyz)), 1e-3), bed = front_at(px);
    s.way = bed > 0 ? f.near / bed / cosine : SKY_FAR;
    if (s.wet) {
        s.dist = f.near / water_front(px) / cosine;
        s.n = oct_dec(face.xy);
        s.foam = face.z;
    }
    s.p = s.under ? f.cam : f.cam + s.d * s.dist;
    s.way = clamp(s.under ? min(s.way, s.wet ? s.dist : WATER_FAR) : s.way - s.dist, 0, WATER_FAR);
    s.down = s.under ? 1 : s.way * abs(s.d.y);
    return s;
}
float3 swallowed(Pool w, Seen s) {
    return exp(-w.absorb * (s.under ? s.way : s.way + s.down * .7));
}
float3 haze(Scene f, Pool w, Seen s, float3 sun, float3 sky) {
    float3 lost = w.absorb + w.murk * .6;
    float toward = .25 + 1.9 * pow(saturate(dot(s.d, f.sun_dir) * .5 + .5), 6);
    float3 above = exp(-w.absorb * max(w.level - f.cam.y, 0));
    float3 light = (sun * (toward * .3 * saturate(f.sun_dir.y * 3)) + sky * .75) * above;
    float3 tone = w.color / max(lum(w.color), .02) * .5 + w.color * 2;
    return light * tone * w.murk * (1 - exp(-lost * s.way)) / max(lost, 1e-4);
}
float biggest(float3 c) { return max(c.x, max(c.y, c.z)); }

[shader("fragment")]
Over tint_fs(float4 pos: SV_Position) {
    Scene f = scene(pc.f);
    Seen s = seen_at(f, int2(pos.xy), pos.xy * f.res_inv);
    if (!s.wet && !s.under) discard;
    float3 t = swallowed(pool_at(s.pool), s);
    Over o;
    o.color = float4(lerp(float3(1), t / max(biggest(t), 1e-6), smoothstep(0, .035, s.down)), 1);
    o.mask = 1;
    return o;
}

float3 reflected(Scene f, Seen s, Pool w, uint2 px) {
    float far = smoothstep(10, 200, s.dist), rough = .06 + (.12 + .3 * far) * saturate(w.waves);
    float3 q = reflect(s.d, s.n);
    if (q.y < .01) q = normalize(float3(q.x, .01 + abs(q.y) * .2, q.z));
    float3 c = sky_map(f, q, clamp(log2(max(sq(rough), 1e-3) * 90), 0, 6)) * (1 - indoor_at(f, s.p));
    if (pc.mirror == 0) return c;
    float4 m = mirror_at(f, s.p, normalize(lerp(s.n, float3(0, 1, 0), .5)), min(rough, .2), px);
    return lerp(c, m.rgb, m.a);
}
float glint(float3 n, float3 v, float3 l, float a) {
    float3 h = normalize(v + l);
    float nl = saturate(dot(n, l)), nv = max(dot(n, v), .02);
    return nl * d_ggx(saturate(dot(n, h)), a) * v_smith(nv, nl, a) * (.02 + .98 * pow(1 - saturate(dot(v, h)), 5));
}

[shader("fragment")]
Over paint_fs(float4 pos: SV_Position) {
    Scene f = scene(pc.f);
    int2 px = int2(pos.xy);
    float2 uv = pos.xy * f.res_inv;
    Seen s = seen_at(f, px, uv);
    if (!s.wet && !s.under) discard;
    Pool w = pool_at(s.pool);
    float3 v = -s.d, t = swallowed(w, s), sky = ambient_down(f, s.p);
    float murk = exp(-w.murk * (s.under ? s.way * .8 : s.way + s.down * .7)), keep = biggest(t) * murk;
    float3 sun = f.sun_color * (sun_shadow(f, s.p, float3(0, 1, 0), pos.xy) * cloud_shade(f, s.p));
    float along = pow(saturate(dot(s.d, f.sun_dir)), 4);
    float3 c = w.color * (sun * (.18 + .48 * along) + sky) * (.4 + .6 * t) * (1 - murk);
    if (s.under) {
        c = haze(f, w, s, sun, sky);
    } else {
        if (dot(s.n, v) < .03) s.n = normalize(s.n + v * (.03 - dot(s.n, v)));
        float bent = .02 + .98 * pow(1 - saturate(dot(s.n, v)), 5), cover = s.foam * .88;
        c = lerp(c, reflected(f, s, w, uint2(px)), bent);
        c += min(sun * glint(s.n, v, f.sun_dir, .045 + .1 * smoothstep(5, 120, s.dist)), 45 / max(f.exposure, 1e-3));
        float3 white = float3(.7, .77, .79) * (sun * (saturate(dot(s.n, f.sun_dir)) * .7 + .3) / PI + sky);
        c = lerp(c, white, cover);
        float edge = smoothstep(0, .035, s.down);
        c *= edge;
        keep = lerp(1, keep * (1 - bent) * (1 - cover), edge);
    }
    float full = max(1 - keep, 1e-3);
    if (!s.under) c = through_air(f, uv, c / full, s.d, s.dist, false) * full;
    Over o;
    o.color = float4(select(c >= 0, min(c, F16_MOST), float3(0)), full);
    o.mask = float4(.35 * (1 - s.foam) * full, 0, 0, .35 * (1 - s.foam) * full);
    return o;
}
