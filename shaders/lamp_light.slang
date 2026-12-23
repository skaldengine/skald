// Licht der Lampen auf einem Bildpunkt: Wahl der Nachbarn einbeziehen, einen Schattenstrahl schicken, beleuchten.
#pragma once
#include "contact.slang"
#include "glass_light.slang"
#include "lamp_face.slang"
#include "rays.slang"

/// Zwischenbilder und Vorräte, vom Einstieg gesetzt
struct Sheets {
    uint depth, normal, material, albedo, vis;
    uint2* visible; // Liste der gezeichneten Cluster
    Reservoir* now;
    Reservoir* last;
    bool plain;
};

/// Zwei Nachbarn fragen. Jedes Los zählt so viel, wie es bei beiden zusammen wahrscheinlich war
void ask_neighbours(Frame* f, Sheets q, int2 px, LampSurf s, float3 ng, inout Reservoir r, inout uint seed) {
    static const uint N = 2;
    float mc = float(r.light >> 16), pc_c = worth(f, s, r.light & 0xffff, r.u);
    float dist = length(f->cam - s.p), mis = 0, sum = 0, won = 0;
    uint total = r.light >> 16, asked = 0;
    Reservoir best = r;
    Reservoir other[2];
    LampSurf there[2];
    for (uint k = 0; k < N; k++) {
        float a = (rnd(seed) + k) * PI, l = sqrt(rnd(seed)) * 22 + 2;
        int2 o = px + int2(round(float2(cos(a), sin(a)) * l));
        if (any(o < 0) || any(float2(o) >= f->res)) continue;
        float z = T2[q.depth].Load(int3(o, 0)).x;
        if (z <= 0) continue;
        float3 p = world_of(f, (float2(o) + .5) * f->res_inv, z), n;
        if (abs(dot(ng, p - s.p)) > dist * .01 + .01) continue;
        LampSurf g = read_face(f, o, p, q.normal, q.material, q.albedo, n);
        if (dot(g.n, s.n) < .8) continue;
        g.channels = channels_at(f, q.vis, q.visible, o);
        there[asked] = g;
        other[asked++] = q.now[o.y * uint(f->res.x) + o.x];
    }
    if (asked == 0) return;
    for (uint k = 0; k < asked; k++) {
        Reservoir o = other[k];
        uint lamp = o.light & 0xffff;
        float mo = float(o.light >> 16);
        // Sein Los hier und dort
        float here = o.w > 0 ? worth(f, s, lamp, o.u) : 0, home = o.w > 0 ? worth(f, there[k], lamp, o.u) : 0;
        if (here > 0 && home > 0) {
            float g = here * dim(r.dark, lamp);
            float w = mo * home / (mo * home + mc / asked * here) / asked * g * o.w;
            sum += w;
            if (rnd(seed) * sum < w) {
                best = o;
                won = g;
            }
        }
        // Das eigene Los dort
        float mine = r.w > 0 ? worth(f, there[k], r.light & 0xffff, r.u) : 0;
        mis += pc_c > 0 ? (mc / asked * pc_c) / (mo * mine + mc / asked * pc_c) / asked : 0;
        total += uint(mo);
    }
    float g = pc_c * dim(r.dark, r.light & 0xffff), w = mis * g * r.w;
    sum += w;
    if (rnd(seed) * sum < w || won <= 0) {
        best = r;
        won = g;
    }
    best.dark = r.dark;
    best.w = won > 0 ? sum / won : 0;
    best.light = (best.light & 0xffff) | min(total, 255) << 16;
    r = best;
}

/// bl: blaues Rauschen für die Stelle auf der Lampe. o: angehobener Startpunkt
void lamp_light(Frame* f, Sheets q, int2 px, LampSurf s, float3 ng, float3 o, float2 bl, inout uint seed,
    inout float3 diff, inout float3 spec) {
    uint at = px.y * uint(f->res.x) + px.x;
    Reservoir r = q.now[at];
    if (!q.plain && r.light >> 16 > 1) ask_neighbours(f, q, px, s, ng, r, seed);
    uint lamp = r.light & 0xffff;
    if (r.w > 0 && lamp != NO_LAMP) {
        Light l = f->lights[lamp];
        Ray2Lamp y = to_lamp(l, s.p, any_spot(l) ? bl : spot_of(r.u));
        float3 d, g;
        lamp_on(s, l, y, d, g);
        if (lum(d) + lum(g) > 0) {
            float3 from = s.leaf && dot(ng, y.dir) < 0 ? s.p - (o - s.p) : o;
            bool hidden = (l.flags & LF_BARE) == 0
                && (shadowed(f, from, y.dir, .0005, y.free, 1) || touched(f, q.depth, s.p, ng, y.dir, y.free, bl.x));
            if (!hidden) {
                float3 w = r.w * through(f, from, y.dir, y.free);
                diff += d * w;
                spec += g * w;
            } else if (!any_spot(l))
                r.w = 0;
            r.dark = learn(r.dark, lamp, hidden);
        }
    }
    q.last[at] = r;
}
