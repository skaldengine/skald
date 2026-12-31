#include "common.slang"
#include "mirror_way.slang"
#include "taa_color.slang"

struct On {
    Frame* f;
    Instance* i;
    float* o;
};
[[vk::push_constant]] ConstantBuffer<On> on;

static const float DARK = .08, BRIGHT = .105;

struct Shown {
    float2 dir;
    bool thin;
    float at(float2 p) {
        float d = dot(p, dir);
        return (thin ? abs(d) < .3 : d > 0) ? BRIGHT : DARK;
    }
    float whole(float2 p) {
        float sum = 0;
        for (int i = 0; i < 81; i++) sum += at(p + (float2(i % 9, i / 9) - 4) / 9);
        return sum / 81;
    }
    float traced(float2 p, bool more) {
        float2 k = across(3 * at(p), 3 * at(p + float2(1, 0)), 3 * at(p - float2(1, 0)), 3 * at(p + float2(0, 1)),
            3 * at(p - float2(0, 1)));
        if (!more || all(k == 0)) return at(p);
        return (at(p) + at(p + k * BESIDE) + at(p - k * BESIDE)) / 3;
    }
};

[shader("compute")]
[numthreads(1, 1, 1)]
void numbers(uint3 id: SV_DispatchThreadID) {
    float turn = float3(.09, .5, 1.3)[id.x % 3];
    Shown w = { float2(sin(turn), cos(turn)), id.x > 2 };
    float s = id.y;
    float2 jitter = frac(s * float2(.7549, .5698)) - .5;
    float2 sp = float2(s * .37 - 18, 0);
    sp -= w.dir * (dot(sp, w.dir) + (frac(s * .618) - .5));
    int2 c = int2(floor(sp + jitter));
    float plain = 0, all_ = 0, drawn = 0, sum = 0, lo = 1, hi = 0, v[9];
    for (int i = 0; i < 9; i++) {
        float2 p = float2(c + int2(i % 3, i / 3) - 1) + .5 - jitter;
        v[i] = w.traced(p, true);
        float one = w.traced(p, false), share = lanczos2(dot(p - sp, p - sp) * 2.7);
        plain += one * share;
        all_ += share;
        lo = min(lo, one);
        hi = max(hi, one);
    }
    Edge e = edge_in(v);
    for (int i = 0; i < 9; i++) {
        float2 p = float2(c + int2(i % 3, i / 3) - 1) + .5 - jitter;
        float share = along(p - sp, e.dir);
        drawn += v[i] * share;
        sum += share;
    }
    float goal = w.whole(sp);
    plain = clamp(plain / all_, lo, hi);
    on.o[(id.x * 101 + id.y) * 2] = plain - goal;
    on.o[(id.x * 101 + id.y) * 2 + 1] = lerp(plain, drawn / sum, e.much) - goal;
}
