#pragma once
#include "glass_path.slang"

groupshared uint OTHERS;

extension Walk {
    [mutating]
    void leave() {
        InterlockedOr(OTHERS, 1);
        r.any = false;
        done = true;
    }
    [mutating]
    void through_pane(float tmin, float first) {
        Next h = {};
        if (first > 0) h = next(f, o, d, tmin, first, false, SHOWN);
        if (!h.any) h = next(f, o, d, tmin, max(tmax - gone, 0), false, SHOWN);
        if (!h.any || !h.clear) {
            r.keep = thr;
            r.off = off;
            r.blur = cone * max(tmax - gone, 0) / max(tmax, .05) * f->res.y * .8;
            done = true;
            return;
        }
        gone += h.t;
        Side a = face_at(f, h, o, d, gone * px);
        if (a.g.kind != G_PANE) {
            leave();
            return;
        }
        float3 din = d, past = a.p + d * (1e-4 + gone * 2e-6), on = a.p - d * (2e-4 + gone * 1e-5);
        bool head = !r.any;
        if (head) {
            r.first = a;
            r.any = true;
        }
        float cover = (1 - (1 - a.lead) * (1 - a.dirt.x * .8)) * a.keep, c = saturate(-dot(d, a.n));
        if (cover > .004) {
            float3 alb = lerp(float3(.42, .39, .34), a.lead_col, a.lead / max(a.lead + a.dirt.x, 1e-3));
            r.ask.add(f, thr * cover * alb, on, a.n, s);
            thr *= 1 - cover;
        }
        r.c += thr * a.emissive * a.keep;
        cone += sq(a.rough) * .9;
        mirror(a, on, din, pane(a, on, past, c, head), head);
        if (r.bent && !(a.drop > .5 && lens())) leave();
    }
};

Sight through_panes(Frame* f, float2 uv, float3 d, float tmin, float first, float tmax, inout uint s) {
    Walk w = {};
    w.f = f;
    w.uv = uv;
    w.o = f->cam;
    w.d = d;
    w.thr = 1;
    w.tmax = tmax;
    w.px = 2 * pixel_size(f);
    w.band = 3;
    w.s = s;
    if (!saves(f, T_GLASS_FIRST)) first = 0;
    bool early = saves(f, T_GLASS_WEIGHT);
    [loop] for (int k = 0; k < 16 && !w.done; k++) {
        w.r.ask.now = d;
        w.through_pane(k == 0 ? tmin : 0, k == 0 ? first : 0);
        float least = early ? min(.02 + .006 * k, .08) : .008;
        if (!w.done && max(w.thr.r, max(w.thr.g, w.thr.b)) < least) {
            if (early) w.r.c += w.thr * behind(f, uv, 48);
            w.done = true;
        }
    }
    s = w.s;
    w.r.mirror[1].w *= w.sum;
    if (!w.done) w.r.c += w.thr * behind(f, uv, 48);
    return w.r;
}
