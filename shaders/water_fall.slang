// Stürzendes Wasser: ein Volumen hinter der gezeichneten Hülle. Der Strahl geht hindurch, Wasser sammelt Licht und
// verdeckt, was dahinter liegt.
#pragma once
#include "noise.slang"
#include "rays.slang"
#include "trace.slang"
#include "water_dress.slang"
#include "water_spot.slang"

/// Dichte. q: quer in Metern, Laufzeit, Tiefe hinter der Hülle in Metern; e: 1 = Rand; h: gefallene Meter; lauf: wie
/// weit das Muster gewandert ist; fern: 0 = nah und fein, 1 = weit weg
float fall_rho(float3 q, float e, float h, float lauf, float seed, float fern) {
    bool fein = fern < .1;
    float auf = smoothstep(.2, 7, h), y = q.y - lauf;
    q.x += (vnoise(float3(q.x * .55, y * .16, seed)) - .5) * .9 * auf;
    // Der Fall teilt sich an der Kante in Stränge, die bis unten bestehen bleiben
    float strang = smoothstep(.22, .62,
        vnoise(float3(q.x * .95 + seed * 7, q.y * .035, seed)) * .75
            + vnoise(float3(q.x * 2.7 + seed * 3, q.y * .06, seed + 5)) * .25);
    float gross = vnoise(float3(q.x * 1.5, y * .42, q.z * 1.6 + seed)); // Pakete, die gemeinsam fallen
    // Vorn steil, hinten lang auslaufend: Koordinate mit sich selbst verschoben
    float v = y + gross * 1.9;
    float mitte = vnoise(float3(q.x * 3.6, v * .95, q.z * 3.4 + 9));
    float klein = vnoise(float3(q.x * 9.5, v * 2.1, q.z * 8 + 3));
    klein = lerp(klein, .5, fern * .85);
    mitte = lerp(mitte, .5, fern * .35);
    float faden = fein
        ? vnoise(float3(q.x * 31, v * 1.5, q.z * 14 + 21)) * .6 + vnoise(float3(q.x * 64, v * 3.6, q.z * 25)) * .4
        : .5;
    faden = lerp(faden, .5, saturate(fern * 10));
    // Der Vorhang wird nach unten dicker und löst sich von der Wand
    float w0 = lerp(.16, .52, smoothstep(0, 2.5, h)) + (vnoise(float3(q.x * .8, y * .25, seed + 31)) - .5) * .5 * auf;
    float dick = lerp(.07, .36, auf) * (.55 + .75 * strang);
    float schicht = exp(-sq((q.z - w0) / dick));
    float rand = 1 - smoothstep(.72, 1.12, abs(e) + (gross - .5) * .55 * auf + (mitte - .5) * .35);
    float n = gross * .34 + mitte * .30 + klein * .20 + faden * .16;
    n = (n - .5) * 1.75 + .5;
    float weit = lerp(.24, .56 - .20 * strang, auf);
    float d = smoothstep(weit - .10 * fern, weit + lerp(.30, .46, fern), n) * schicht * rand
        * lerp(1, .22 + .95 * strang, auf);
    return d * lerp(7, 6, auf);
}

/// Wie weit ist es bis zum nächsten Stein? tmax, wenn keiner da ist
float free_way(Frame* f, float3 o, float3 d, float tmax) {
    RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
    RayDesc r;
    r.Origin = o;
    r.Direction = d;
    r.TMin = .02;
    r.TMax = tmax;
    q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, 8, r);
    WALK(q, f)
    return q.CommittedStatus() == COMMITTED_NOTHING ? tmax : q.CommittedRayT();
}

/// Ein Fall an einem Bildpunkt: seine Richtungen und sein Takt
struct Curtain {
    float3 across, down, out_;
    float h; // gefallene Meter
    float shift; // wie weit das Muster gewandert ist
    float stretch; // Laufzeit je Meter
    float seed;
};
Curtain curtain_at(Spot s, float speed, float t) {
    float2 fd = normalize(s.flow + 1e-4);
    float fs = sqrt(max(1 - s.steep * s.steep, 0));
    float tempo = speed * 4.5;
    Curtain c;
    c.across = float3(-fd.y, 0, fd.x);
    c.down = float3(fd.x * fs, -s.steep, fd.y * fs);
    c.out_ = float3(fd.x * s.steep, fs, fd.y * s.steep);
    c.h = s.place.z;
    c.shift = t * tempo;
    c.stretch = tempo / max(s.speed, .5);
    c.seed = s.id * 1.7;
    return c;
}

/// Steine im Fall: darunter reißt der Vorhang auf, darüber staut und spritzt er. Ergebnis: Lücke, Prall
float2 stones_in_fall(Frame* f, Spot s, Curtain c) {
    float2 suv = s.place.xy;
    float3 mitte = s.p - c.out_ * .42 + c.across * (vnoise(float3(suv.x * 3, suv.y * .8 - c.shift, 4)) - .5) * .35;
    float auf = free_way(f, mitte, -c.down, 3.2);
    float ab = free_way(f, mitte, c.down, .9);
    float luecke = smoothstep(3.2, .2, auf) * step(.05, auf) * lerp(1, .3, smoothstep(30, 65, s.dist));
    return float2(luecke, smoothstep(.9, .05, ab));
}

/// Licht aus dem Volumen. sun: Sonnenlicht an der Hülle, lamps: Lampen und Feuer, tr: wie viel vom Hintergrund bleibt
float3 march_fall(Frame* f, Spot s, Curtain c, float2 stones, float3 sun, float3 lamps, out float tr) {
    float3 ld = float3(dot(f->sun_dir, c.across), dot(f->sun_dir, c.down) * c.stretch, -dot(f->sun_dir, c.out_)) * .16;
    float dw = -dot(s.d, c.out_);
    float len = min(1.15 / max(abs(dw), .28), 3.2);
    float vor = dw > 0 ? 0 : -len;
    len = min(len, max(length(s.bed - s.p) - vor, 0));
    if (vor < 0) len = min(len, s.dist);
    float fern = smoothstep(20, 60, s.dist);
    int M = int4(8, 10, 14, 20)[f->water - 1];
    float ds = len / M;
    tr = 1;
    float3 ls = 0, env = ambient_foam(f, s.p, -s.d);
    float ph = .55 + 1.5 * pow(saturate(dot(s.d, f->sun_dir)), 5);
    for (int k = 0; k < M && tr > .02; k++) {
        float a = vor + (k + blue2(f, uint2(s.px), 5).x) * ds;
        float3 q = float3(s.place.x + dot(s.d, c.across) * a, s.place.y + dot(s.d, c.down) * a * c.stretch, a * dw);
        float e = s.edge + dot(s.d, c.across) * a / s.half;
        float hh = max(c.h + dot(s.d, c.down) * a, 0);
        float rho = fall_rho(q, e, hh, c.shift, c.seed, fern) * (1 - .82 * stones.x) * (1 + 2.2 * stones.y);
        if (rho < .01) continue;
        float davor = fall_rho(q + ld, e, hh, c.shift, c.seed, max(fern, .1));
        float sh = lerp(.10, 1, exp(-davor * .62)), aus = 1 - exp(-rho * ds * 1.7);
        ls += tr * aus * (sun * sh * ph * .25 + (env + lamps) * lerp(.26, .92, exp(-davor * .5)));
        tr *= 1 - aus;
    }
    return ls;
}

/// c: Farbe der Oberfläche, under: was dahinter liegt, look: Farbe des Schaums, k: wie sehr es ein Fall ist
float3 falling_water(Frame* f, Spot s, Water* w, float3 c, float3 under, float3 sun, Dress look, float k,
    inout uint r, float2 bl) {
    Curtain v = curtain_at(s, w->speed, f->time);
    float2 stones = stones_in_fall(f, s, v);
    // Lampen und Feuer: ein ausgewähltes Licht je Bildpunkt, wie beim Schaum. Ohne das steht ein Fall in Höhlen und
    // bei Nacht schwarz da
    float3 lamps = 0;
    Light l;
    float3 ld, e;
    float di;
    if (pick_light(f, s.p, -s.d, r, l, ld, di, e, bl)) lamps = min(e / PI * .38, 3);
    float tr;
    float3 weiss = dyed(look, march_fall(f, s, v, stones, sun, lamps, tr) * float3(.88, .92, .94));
    // An der Kante ist das Wasser noch glatt und durchsichtig, erst im Fall wird es weiß
    float unruhe = (vnoise(float3(s.place.x * 2.2, s.place.y * .6 - v.shift, 8)) - .5) * 1.6;
    float glas = smoothstep(1.3, .05, v.h + unruhe) * smoothstep(1.02, .90, abs(s.edge));
    float3 hinten = lerp(under * lerp(1, .82, smoothstep(1.1, .7, abs(s.edge)) * .6), c, glas);
    return lerp(c, lerp(hinten * tr + weiss, c, glas * .55), k);
}
