#include "common.slang"
#include "mirror_way.slang"

struct On {
    Frame* f;
    Instance* i;
    float* o;
};
[[vk::push_constant]] ConstantBuffer<On> on;

static const float FOCAL = 627, FRAME = 1.0 / 60;
static const float2 MID = float2(644, 362);
static const float3 HALF = float3(.95, .55, 2.2);

struct Pose {
    float3 body, eye;
    float yaw;
    float2 jitter;
};
float3 turned(float3 v, float a) { return float3(v.x * cos(a) + v.z * sin(a), v.y, v.z * cos(a) - v.x * sin(a)); }
struct Rear : Shiny {
    Pose now, old;
    bool on_body(float2 px, bool before, out float3 p, out float3 n) {
        Pose q = before ? old : now;
        float2 s = (px - q.jitter - MID) / FOCAL;
        float3 d = turned(normalize(float3(s.x, -s.y, -1)), -q.yaw) / HALF, o = turned(q.eye - q.body, -q.yaw) / HALF;
        float a = dot(d, d), b = dot(o, d), c = dot(o, o) - 1, root = b * b - a * c;
        p = n = 0;
        if (root < 0) return false;
        float3 at = o + d * ((-b - sqrt(root)) / a);
        p = turned(at * HALF, q.yaw) + q.body;
        n = normalize(turned(at / HALF, q.yaw));
        return true;
    }
    bool at(int2 px, bool before, out float3 p, out float3 n) { return on_body(float2(px) + .5, before, p, n); }
    float2 shown_at(float3 p) {
        float3 v = p - old.eye;
        return MID + old.jitter + FOCAL * float2(v.x, -v.y) / -v.z;
    }
    float missed(float2 px, Met m) {
        float3 p, n, c[3];
        for (int i = 0; i < 3; i++) {
            if (!on_body(px + float2(i == 1, i == 2) * .1, true, p, n)) return 1e3;
            c[i] = astray(p, n, old.eye, m);
        }
        float3 x = (c[1] - c[0]) * 10, y = (c[2] - c[0]) * 10;
        float a = dot(x, x), b = dot(x, y), d = dot(y, y), ex = dot(x, c[0]), ey = dot(y, c[0]);
        return length(float2(d * ex - b * ey, a * ey - b * ex) / (a * d - b * b));
    }
};

[shader("compute")]
[numthreads(1, 1, 1)]
void numbers(uint3 id: SV_DispatchThreadID) {
    uint kind = id.x % 6;
    float s = id.y * .02 - 1, speed = kind == 5 ? 20 : 42.5;
    float3 way = float3(0, 0, -speed * FRAME);
    float yaw = kind == 4 ? .6 * FRAME : 0;
    Rear r;
    r.now = { float3(0, .7, 0), float3(.4, 1.5, 6.2), 0, float2(.31, -.22) };
    r.old = { r.now.body - way, r.now.eye - (kind == 5 ? float3(0) : way), -yaw, float2(-.42, .13) };
    int2 px = int2(MID + float2(-40 + s * 70, 78 + 24 * sin(s * 9)));
    float3 p, n;
    float2 found = float2(0, 1e3);
    if (r.at(px, false, p, n)) {
        float3 d = reflect(normalize(p - r.now.eye), n);
        float far = kind == 1 ? 3 : 40;
        Met now = { kind == 0 ? d : p + d * far, kind == 0 }, then = now;
        if (kind == 3) then.at -= way * .95;
        float3 back = turned(p - r.now.body, -yaw) + r.old.body;
        float2 start = r.shown_at(back);
        Trail t = image_before(r, px, start, r.now.eye, now, r.old.eye, then);
        found = float2(t.off < 1, r.missed(id.x < 6 ? t.at : start, then));
    }
    on.o[(id.x * 101 + id.y) * 2] = found.x;
    on.o[(id.x * 101 + id.y) * 2 + 1] = found.y;
}
