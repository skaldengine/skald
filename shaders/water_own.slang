// Der Shader eines Spiels auf Wasser. Nur in der Fassung mit OWN_WATER, siehe crates/skald-render/src/own.
#pragma once
#include "own_pool.slang"
#include "water_dress.slang"
#include "water_foam.slang"
#include "water_relief.slang"
#include "water_spot.slang"

/// fall: wie sehr es hier stürzt. Rückgabe: frischer und alter Schaum, bei stillem Wasser zählt nur der erste
float2 own_water(Frame* f, Spot s, Water* w, Relief re, float fall, inout float3 n, inout Dress o) {
    float2 wash;
    if (s.live)
        wash = saturate((s.wash + re.wash + float2(re.crest * .9 + saturate(re.ring * 1.2 - .3), re.crest)) * w->foam);
    else
        wash = foam_amount(s, re, w->foam, f->time);
    if (pc.s->own == 0) return wash;
    float4 h = f->own[pc.s->own + uint(s.id + .5) - 1];
    if (h.x == 0) return wash;
    own::Point p = {};
    p.world = s.p;
    p.normal = s.n;
    p.view = -s.d;
    p.eye = f->cam;
    p.color = 1;
    p.distance = s.dist;
    p.time = f->time;
    own_soil(p, f, float3(s.pxm, 0, 0), float3(0, 0, s.pxm));
    float was = saturate(wash.x + (s.live ? wash.y * .5 : 0));
    own::Water q;
    q.color = o.color;
    q.clear = w->clear;
    q.normal = n;
    q.foam = was;
    q.foam_color = 1;
    q.mirror = 1;
    q.glow = 0;
    q.depth = s.thick;
    q.flow = float3(s.flow.x, 0, s.flow.y);
    q.fall = fall;
    own_water_of(f, uint(h.x), uint(h.y), q, p);
    float l = length(q.normal), k = max(w->clear, .05) / clamp(q.clear, .005, 1e3);
    if (l > 1e-4 && l < 1e6) n = q.normal / l;
    float now = saturate(q.foam);
    if (now < was)
        wash *= now / was;
    else
        wash += now - was;
    o.color = clamp(q.color, 0, 10);
    o.murk *= k;
    o.absorb *= k;
    o.mirror = saturate(q.mirror);
    o.froth = clamp(q.foam_color, 0, 10);
    o.glow = clamp(q.glow, 0, 6e4);
    return wash;
}
