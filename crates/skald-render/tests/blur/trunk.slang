float min(float a, float b) { return a < b ? a : b; }
float max(float a, float b) { return a > b ? a : b; }
float saturate(float a) { return min(max(a, 0.), 1.); }
float lerp(float a, float b, float t) { return a + (b - a) * t; }
float3 lerp(float3 a, float3 b, float t) { return a + (b - a) * t; }
float floor(float a) { float b = float(int(a)); return b > a ? b - 1 : b; }
float length(float2 a) {
    float d = dot(a, a), r = max(d, 1.);
    if (d < 1e-12) return 0;
    for (int i = 0; i < 14; i++) r = .5 * (r + d / r);
    return r;
}
#include "../../../../shaders/blur_mix.slang"

static const float WIDE = 26, INNER = .67;
float rolled(inout uint dice) {
    dice = dice * 1664525 + 1013904223;
    return float(dice >> 8) / 16777216.;
}
float middle(float y) { return .12 * y; }
bool trunk(float2 p) { return max(p.x - middle(p.y), middle(p.y) - p.x) < WIDE; }

struct Picture : IMoving {
    float2 front, back;
    float2 jitter;
    float texel(float a, float by) { return (floor(a * INNER + by) + .5 - by) / INNER; }
    float light(float2 p) {
        float c = 0;
        for (int k = 0; k < 4; k++) c += trunk(p + float2(k * .25 - .375, 0)) ? .03 : .155;
        return c;
    }
    float colored(float2 at) {
        float x = floor(at.x - .5), part = at.x - .5 - x, y = floor(at.y) + .5;
        return lerp(light(float2(x + .5, y)), light(float2(x + 1.5, y)), part);
    }
    Seen of(float c, bool near) { return { float3(c), near ? 8. : 40., near ? front : back }; }
    Seen look(float2 at) { return of(colored(at), trunk(float2(texel(at.x, jitter.x), texel(at.y, jitter.y)))); }
    Seen nearest(float2 px) {
        bool near = false;
        for (int k = 0; k < 4; k++) {
            float2 q = px + float2((k & 1) - .5, (k >> 1) - .5) / INNER;
            near = near || trunk(float2(texel(q.x, jitter.x), texel(q.y, jitter.y)));
        }
        return of(colored(px), near);
    }
    float truth(float2 px) {
        float c = 0;
        for (int k = 0; k < 64; k++) c += trunk(px - front * ((k + .5) / 32 - 1)) ? .12 : .62;
        return c / 64;
    }
}
float cone(float d, float v) { return saturate(1 - d / max(v, .5)); }
float older(Picture p, float2 px, Seen me, float2 most, uint count, float offset) {
    float mine = length(me.streak), w = float(count) / (40 * max(mine, .5)) * 2, sum = me.color.x * w;
    float2 own = mine > .5 ? me.streak : most;
    for (uint i = 0; i < count; i++) {
        float2 way = ((i & 1) != 0 ? own : most) * ((float(i) + .5 + (offset - .5) * .95) / float(count) * 2 - 1);
        Seen s = p.look(px + way);
        float d = length(way), v = length(s.streak);
        float k = before(s.far, me.far) * cone(d, v) + before(me.far, s.far) * cone(d, mine)
            + disc(d, v) * disc(d, mine) * 2;
        sum += s.color.x * k;
        w += k;
    }
    return sum / w;
}
void compare(float2 front, float2 back, uint count) {
    uint dice = 7;
    Picture p = { front, back, 0 };
    float2 most = length(front) > length(back) ? front : back;
    float reach = WIDE + length(front) + 4, off[2] = { 0, 0 }, steady = 0, seams = 0, all = 0, edge = 0;
    for (int y = 0; y < 6; y++)
        for (float x = -reach; x < reach; x += 1) {
            float2 px = float2(floor(middle(y * 7 + .5) + x) + .5, y * 7 + .5);
            float real = p.truth(px), mean = 0;
            for (int n = 0; n < 4; n++) {
                p.jitter = float2(rolled(dice), rolled(dice)) - .5;
                float at = rolled(dice), now = blurred(p, px, p.nearest(px), most, count, at).x;
                mean += now * .25;
                off[0] += length(float2(now - real, 0)) * .25;
                off[1] += length(float2(older(p, px, p.look(px), most, count, at) - real, 0)) * .25;
            }
            float left = length(float2(mean - real, 0));
            steady += left;
            all += 1;
            if (length(float2(length(float2(px.x - middle(px.y), 0)) - WIDE, 0)) < 1.5) {
                seams += left;
                edge += 1;
            }
        }
    printf("%f %f %f %f\n", off[0] / all * 255, off[1] / all * 255, steady / all * 255, seams / edge * 255);
}
void main() {
    compare(float2(22, 0), float2(1, 0), 16);
    compare(float2(22, 0), float2(5, 0), 16);
    compare(float2(22, 0), float2(5, 0), 8);
    compare(float2(10, 0), float2(1, 0), 16);
    compare(float2(.3, 0), float2(22, 0), 16);
}
