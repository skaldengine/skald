#define MADE_UP_TREE
#include "portrait_types.slang"

struct Shape {
    float3 half;
    bool solid;
    float gust;
    float beat;
};
static Shape SHAPE;
static float BALL;

bool hits(float3 o, float3 d, out float t) {
    float3 a = (-SHAPE.half - o) / d, b = (SHAPE.half - o) / d, lo = min(a, b), hi = max(a, b);
    t = max(lo.x, max(lo.y, lo.z));
    if (SHAPE.solid) return t <= min(hi.x, min(hi.y, hi.z));
    float3 p = o / SHAPE.half, q = d / SHAPE.half;
    float m = dot(q, q), n = dot(p, q), left = n * n - m * (dot(p, p) - 1);
    t = (-n - sqrt(max(left, 0))) / m;
    return left >= 0;
}
float2 dot_at(uint pic, int2 at, float mip) {
    float edge = PORTRAIT_EDGE / exp2(mip);
    if (any(at < 0) || any(float2(at) >= edge)) return 0;
    float3 z = portrait_dir(pic) + float3(1e-5, 2e-5, 3e-5), x, y;
    basis(normalize(z), x, y);
    float2 sum = 0;
    for (uint k = 0; k < 9; k++) {
        float2 q = (float2(at) + (float2(k % 3, k / 3) + .5) / 3) / edge * 2 - 1;
        float t;
        if (hits((x * q.x + y * q.y + z) * BALL, -z, t)) sum += float2(1, saturate(1 - t / (2 * BALL)));
    }
    return sum / 9;
}
float2 level_at(float2 uv, float mip) {
    float2 all = uv * float(PORTRAIT_SIDE), cell = floor(all);
    float2 q = (all - cell) * PORTRAIT_EDGE / exp2(mip) - .5, k = q - floor(q);
    uint pic = uint(cell.y) * PORTRAIT_SIDE + uint(cell.x);
    int2 a = int2(floor(q));
    float2 low = lerp(dot_at(pic, a, mip), dot_at(pic, a + int2(1, 0), mip), k.x);
    return lerp(low, lerp(dot_at(pic, a + int2(0, 1), mip), dot_at(pic, a + 1, mip), k.x), k.y);
}
float2 seen_at(float2 uv, float mip) {
    float low = floor(mip), k = mip - low;
    float2 a = level_at(uv, low);
    return k > 0 ? lerp(a, level_at(uv, low + 1), k) : a;
}

#include "geometry_corner.slang"
float portrait_cover(View<Portrait> p, float2 uv, float mip) { return seen_at(uv, mip).x; }
float portrait_deep(View<Portrait> p, float2 uv, float mip) { return seen_at(uv, mip).y; }
float3 portrait_bent(Scene f, InstanceView i, float3 w, float3 foot, float tall, float t) {
    return sway_by(f, w, foot, tall, SHAPE.gust, SHAPE.beat);
}
#include "portrait_card.slang"

struct Made {
    Instance i;
    Mesh m;
    Portrait p;
};
struct On {
    Frame* f;
    Made* made;
    float* o;
};
[[vk::push_constant]] ConstantBuffer<On> on;

static const float2 SLOPE = float2(1.205, 2.144);
static const float NEAR = .05;

float2 pixel_of(float4 p) { return (p.xy / p.w * .5 + .5) * on.f->res; }
float side(float2 a, float2 b) { return a.x * b.y - a.y * b.x; }
float area(float2 c[4]) { return abs(side(c[1] - c[0], c[2] - c[0])) * .5 + abs(side(c[1] - c[3], c[2] - c[3])) * .5; }
bool inside(float2 c[4], float2 q) {
    float turn = sign(side(c[1] - c[0], c[2] - c[0]));
    return side(c[1] - c[0], q - c[0]) * turn >= 0 && side(c[3] - c[1], q - c[1]) * turn >= 0
        && side(c[2] - c[3], q - c[3]) * turn >= 0 && side(c[0] - c[2], q - c[2]) * turn >= 0;
}
void whole_ball(float d, float r, float3 mid, float3 to, out float2 c[4]) {
    float3 x, y;
    basis(to, x, y);
    float wide = (d - r) * r / sqrt(d * d - r * r) * 1.01;
    for (uint t = 0; t < 4; t++) {
        float2 q = float2(t & 1, t >> 1 & 1) * 2 - 1;
        c[t] = pixel_of(mul(on.f->vp, float4(mid + to * r + (x * q.x + y * q.y) * wide, 1)));
    }
}
bool is_lit(float2 px) {
    Instance* i = &on.made->i;
    Portrait* p = &on.made->p;
    float3 w;
    uint3 near = portrait_near(to_model(i, on.f->cam - xform(i.m0, i.m1, i.m2, p.ball.xyz)), w);
    for (uint n = 0; n < 3; n++)
        if (portrait_shot(on.f, i, p, near[n], px).cover >= .1) return true;
    return false;
}

[shader("compute")]
[numthreads(1, 1, 1)]
void numbers(uint3 id: SV_DispatchThreadID) {
    float s = id.y * .01;
    SHAPE.half = (id.x & 1) == 0 ? float3(3.5, 12.5, 4) : float3(6.5, 6, 6);
    SHAPE.solid = (id.y & 1) != 0;
    SHAPE.gust = SHAPE.beat = id.y & 1;
    if ((id.y & 2) != 0) SHAPE.beat = -1;
    float ball = length(SHAPE.half), up = id.x < 2 ? .06 : .75, size = .8 + .4 * s;
    BALL = ball * PORTRAIT_WIDE;
    float turn = id.y * .37, tilt = id.y * .61;
    Frame* f = on.f;
    f->res = float2(1288, 724);
    f->res_inv = 1 / f->res;
    f->near = NEAR;
    f->lod_px = 947;
    f->lod = 1;
    f->wind = 1;
    f->origin = 0;
    float dist = 2 * ball * size * f->lod_px / (20 + 2 * id.y);
    float3 ahead = float3(cos(tilt) * cos(up), -sin(up), sin(tilt) * cos(up)), right, high;
    right = normalize(cross(ahead, float3(.02, 1, .03)));
    high = cross(right, ahead);
    float3 mid = float3(40, 3 + SHAPE.half.y * size, -70), cam = mid - (ahead + right * .3 + high * .1) * dist;
    f->cam = cam;
    float4x4 vp = { float4(right, -dot(right, cam)) * SLOPE.x, float4(high, -dot(high, cam)) * SLOPE.y,
        float4(0, 0, 0, NEAR), float4(ahead, -dot(ahead, cam)) };
    float3 across = right * NEAR / SLOPE.x, along = high * NEAR / SLOPE.y, front = ahead * NEAR;
    float4x4 back = { float4(across.x, along.x, cam.x, front.x), float4(across.y, along.y, cam.y, front.y),
        float4(across.z, along.z, cam.z, front.z), float4(0, 0, 1, 0) };
    f->vp = vp;
    f->inv_vp = back;
    Made* m = on.made;
    float2 way = float2(cos(turn), sin(turn)) * size;
    m->i.m0 = float4(way.x, 0, way.y, mid.x);
    m->i.m1 = float4(0, size, 0, mid.y - SHAPE.half.y * size);
    m->i.m2 = float4(-way.y, 0, way.x, mid.z);
    m->i.scale = size;
    m->i.mesh = 0;
    m->p.ball = m->m.sphere = float4(0, SHAPE.half.y, 0, ball);
    m->p.low = float4(-SHAPE.half, 0);
    m->p.high = float4(SHAPE.half, 0);
    f->meshes = &m->m;

    float2 old[4], now[4];
    float d = length(cam - mid), r = BALL * size;
    if (portrait_sways(f, &m->i, d)) r += .3 * f->wind;
    whole_ball(d, r, mid, (cam - mid) / d, old);
    for (uint t = 0; t < 4; t++) now[t] = pixel_of(portrait_corner(f, &m->i, &m->p, t));
    uint lit = 0, lost = 0;
    for (uint k = 0; k < 256; k++) {
        float2 q = (float2(k % 16, k / 16) + .5) / 16;
        float2 px = lerp(lerp(old[0], old[1], q.x), lerp(old[2], old[3], q.x), q.y);
        bool there = is_lit(px), within = inside(now, px);
        lit += uint(there && within);
        lost += uint(there && !within);
    }
    for (uint k = 0; k < 128; k++) {
        uint corner = k >> 5;
        float2 a = now[corner == 0 ? 0 : corner == 1 ? 1 : corner == 2 ? 3 : 2];
        float2 b = now[corner == 0 ? 1 : corner == 1 ? 3 : corner == 2 ? 2 : 0];
        float2 px = lerp(a, b, ((k & 31) + .5) / 32), out_ = normalize(px - (now[0] + now[3]) * .5);
        for (uint n = 0; n < 2; n++) {
            float2 at = px + out_ * (n == 0 ? .05 : 1.5);
            lost += uint(inside(old, at) && is_lit(at));
        }
    }
    on.o[(id.x * 101 + id.y) * 2] = area(now) / area(old);
    on.o[(id.x * 101 + id.y) * 2 + 1] = lit == 0 ? -1 : float(lost);
}
