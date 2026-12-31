#include "common.slang"
#include "noise.slang"
#include "roof_rule.slang"

static const float FLOOR = .14, LONG = 4.8;
struct On {
    float* unused;
    float* other;
    float* o;
};
[[vk::push_constant]] ConstantBuffer<On> on;

struct Pile : IColumn {
    float4 all[16];
    int n;
    [mutating] void put(float lo, float hi, float kind = 0) { all[n++] = float4(lo, hi, kind, 0); }
    [mutating] void ground(float thick) { put(-thick, 0); }
    Met below(float y, bool plants) {
        Met l = { NOTHING };
        for (int i = 0; i < n; i++) {
            bool plant = all[i].z == 1, land = all[i].z == 2;
            if (plant && !plants) continue;
            for (int side = 0; side < (land ? 1 : 2); side++) {
                float at = side == 0 ? all[i].y : all[i].x;
                if (at <= y && at > l.y) l = { at, plant, side == 0, land };
            }
        }
        return l;
    }
}

bool every(float x, float step, float wide) { return abs(x - round(x / step) * step) < wide * .5; }

[shader("compute")]
[numthreads(1, 1, 1)]
void numbers(uint3 id: SV_DispatchThreadID) {
    float x = (id.y + .5) / 101 * LONG, y = FLOOR;
    Pile p;
    p.n = 0;
    p.put(12, 12.02, 1);
    if (id.x != 3) p.put(9, 9.1, 1);
    if (id.x != 3) p.put(6, 6.02, 1);
    if (id.x == 0) {
        float roof = 4.8 - x * .9 * (2.7 / LONG);
        p.put(roof - .3, roof);
        if (every(x, .8, .09)) p.put(roof - .5, roof - .28);
        if (every(x, .2, .1)) p.put(roof - .75, roof - .55);
        p.put(.1, FLOOR);
        p.ground(.3);
    } else if (id.x == 1) {
        p.put(5, 5.2);
        if (every(x, .8, .12)) p.put(4.7, 5.05);
        p.put(4.5, 4.55);
        if (every(x, .6, .1)) p.put(2.5, 2.75);
        p.put(2.7, 2.8);
        p.put(.1, FLOOR);
        p.put(0, 0, 2);
    } else if (id.x == 2) {
        float eave = lerp(1.3, 2.3, x / LONG);
        p.put(eave - .04, eave);
        if (x > 3.6) {
            for (int k = 0; k < 8; k++) p.put(k * .2, k * .2 + .21);
        }
        if (x < 1.2) p.put(.4, .5);
        p.put(0, 0, 2);
        y = .02;
    } else if (id.x == 3) {
        p.put(7, 7.1, 1);
        if (x < 1.6) p.ground(.3);
        else if (x < 3.2) p.ground(1.2);
        else p.put(0, 0, 2);
        if (x > 3.2 && every(x, 1.6, .2)) p.put(-1.1, -1.1, 2);
        y = .02;
    } else {
        p.put(3, 3.3);
        p.put(2, 2.02, 1);
        p.ground(.3);
        y = .02;
    }
    on.o[(id.x * 101 + id.y) * 2] = roof_covers(roof_of(p, 90), .5, y, true);
    on.o[(id.x * 101 + id.y) * 2 + 1] = 0;
}
