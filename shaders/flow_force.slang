// Strömungsgitter, zweiter Schritt: Was die Luft bewegt. Hitze steigt, kleine Wirbel behalten ihre Kraft, der Wind drückt
// herein, wer hindurchgeht, nimmt sie mit, und Druckwellen schieben sie weg.
#include "flow_types.slang"
#include "math.slang"
#include "noise.slang"

/// Wirbel in der Mitte jeder Zelle, in w ihre Stärke. a: Luft, b: neu
[shader("compute")] [numthreads(4, 4, 4)]
void flow_spin(uint3 id: SV_DispatchThreadID) {
    FlowGrid g = *pc.g;
    if (any(id >= g.n)) return;
    float3 n = float3(g.n), p = float3(id) + .5, x = float3(1, 0, 0), y = float3(0, 1, 0), z = float3(0, 0, 1);
    float3 w = float3(flow_w(pc.a, n, p + y) - flow_w(pc.a, n, p - y) - flow_v(pc.a, n, p + z) + flow_v(pc.a, n, p - z),
        flow_u(pc.a, n, p + z) - flow_u(pc.a, n, p - z) - flow_w(pc.a, n, p + x) + flow_w(pc.a, n, p - x),
        flow_v(pc.a, n, p + x) - flow_v(pc.a, n, p - x) - flow_u(pc.a, n, p + y) + flow_u(pc.a, n, p - y));
    w *= .5 / g.cell;
    RW3[pc.b][id] = float4(w, length(w));
}

float strength(float3 n, float3 p) { return T3[pc.b].SampleLevel(S_LINEAR, p / n, 0).w; }
/// Kraft, die Wirbel dort wieder anfacht, wo das grobe Gitter sie verschluckt, dazu die Unruhe einer Flamme
float3 lively(FlowGrid g, float3 n, float3 p, float hot) {
    float4 w = T3[pc.b].SampleLevel(S_LINEAR, p / n, 0);
    float3 to = float3(strength(n, p + float3(1, 0, 0)) - strength(n, p - float3(1, 0, 0)),
        strength(n, p + float3(0, 1, 0)) - strength(n, p - float3(0, 1, 0)),
        strength(n, p + float3(0, 0, 1)) - strength(n, p - float3(0, 0, 1)));
    float3 a = cross(to / max(length(to), 1e-3), w.xyz) * (g.swirl * 7 * g.cell);
    if (hot > .05) {
        float3 q = (g.lo + p * g.cell - pc.f->origin) / (g.cell * 7) + float3(0, -pc.f->time * 2, pc.f->time * .7);
        a += (float3(vnoise(q), vnoise(q + 31.7), vnoise(q + 67.3)) - .5) * (min(hot, 1) * g.swirl * 14);
    }
    return a;
}
/// Luft, die Druckwellen gerade vor sich herschieben. Null, wo keine ist
float3 blast(FlowGrid g, float3 p) {
    float3 w = g.lo + p * g.cell, v = 0;
    for (uint i = 0; i < g.gusts_n; i++) {
        FlowGust e = g.gusts[i];
        float3 d = w - e.pos;
        float l = length(d);
        if (l > e.front || e.front <= 0) continue;
        v += d * (e.power * (1 - l / e.radius) * lerp(.35, 1, l / e.front) / max(l, .1));
    }
    return v;
}
float blast_share(FlowGrid g) { return saturate(g.dt * 12); }
/// Wer hindurchgeht, nimmt Luft mit. a: Achse
float dragged(FlowGrid g, float3 p, float v, float3 a) {
    float3 w = g.lo + p * g.cell;
    for (uint i = 0; i < g.treads_n; i++) {
        Tread t = g.treads[i];
        float3 d = w - t.pos;
        // Füße: ein stehender Leib. Flügel und Wagen: eine Kugel
        if (t.gust == 0) d.y -= clamp(d.y, 0, 1.6);
        float k = saturate(1.3 - length(d) / max(t.radius, g.cell));
        v = lerp(v, dot(t.vel, a), k * (t.gust == 0 ? .8 : .3));
    }
    return v;
}

/// a: Luft, b: Wirbel, c: Hitze und Rauch, d: Luft neu
[shader("compute")] [numthreads(4, 4, 4)]
void flow_push(uint3 id: SV_DispatchThreadID) {
    FlowGrid g = *pc.g;
    if (any(id >= g.n)) return;
    float3 n = float3(g.n), p = float3(id) + .5;
    float3 px = p - float3(.5, 0, 0), py = p - float3(0, .5, 0), pz = p - float3(0, 0, .5);
    float4 old = T3[pc.a].Load(int4(int3(id), 0));
    float3 v = old.xyz;
    float2 s = T3[pc.c].SampleLevel(S_LINEAR, py / n, 0).xy;
    float mid = T3[pc.c].Load(int4(int3(id), 0)).x;
    v.x += lively(g, n, px, mid).x * g.dt;
    v.y += (lively(g, n, py, mid).y + g.rise * 20 * s.x - min(s.y, 2) * .35) * g.dt;
    v.z += lively(g, n, pz, mid).z * g.dt;
    // An den Seiten herrscht der Wind
    float rim = min(min(p.x, n.x - p.x), min(p.z, n.z - p.z));
    v.xz = lerp(v.xz, g.wind.xz, saturate(1 - rim / 4) * saturate(g.dt * 5));
    if (g.treads_n > 0)
        v = float3(dragged(g, px, v.x, float3(1, 0, 0)), dragged(g, py, v.y, float3(0, 1, 0)),
            dragged(g, pz, v.z, float3(0, 0, 1)));
    if (g.gusts_n > 0) {
        float k = blast_share(g);
        float3 b = float3(blast(g, px).x, blast(g, py).y, blast(g, pz).z);
        v = lerp(v, b, select(b != 0, float3(k), float3(0)));
    }
    uint wall = g.walls[flow_at(g.n, int3(id))] & 7;
    if ((wall & 1) != 0) v.x = 0;
    if ((wall & 2) != 0) v.y = 0;
    if ((wall & 4) != 0) v.z = 0;
    RW3[pc.d][id] = float4(clamp(v, -60, 60), old.w);
}

/// Wie viel in jede Zelle mehr hineinströmt, als sie sich ausdehnt. Dazu der Druck von vorhin als erste Vermutung.
/// Druck und Quellen in m/s. a: Luft, c: Hitze, in w die Ausdehnung
[shader("compute")] [numthreads(4, 4, 4)]
void flow_gap(uint3 id: SV_DispatchThreadID) {
    FlowGrid g = *pc.g;
    if (any(id >= g.n)) return;
    int3 c = int3(id);
    uint i = flow_at(g.n, c), all = g.n.x * g.n.y * g.n.z;
    float* press = g.press;
    // Die letzte Schicht gehört schon zur Luft draußen
    if (any(id + 1 >= g.n)) {
        press[i] = 0;
        press[all + i] = 0;
        return;
    }
    float4 v = T3[pc.a].Load(int4(c, 0));
    float d = T3[pc.a].Load(int4(c + int3(1, 0, 0), 0)).x - v.x + T3[pc.a].Load(int4(c + int3(0, 1, 0), 0)).y - v.y
        + T3[pc.a].Load(int4(c + int3(0, 0, 1), 0)).z - v.z;
    d -= T3[pc.c].Load(int4(c, 0)).w * g.cell;
    if (g.gusts_n > 0) {
        // Eine Druckwelle darf die Luft auseinanderschieben, sonst nähme der Druck sie gleich wieder zurück
        float3 p = float3(c);
        float w = blast(g, p + float3(1, .5, .5)).x - blast(g, p + float3(0, .5, .5)).x;
        w += blast(g, p + float3(.5, 1, .5)).y - blast(g, p + float3(.5, 0, .5)).y;
        w += blast(g, p + float3(.5, .5, 1)).z - blast(g, p + float3(.5, .5, 0)).z;
        d -= w * blast_share(g);
    }
    press[i] = v.w * .9;
    press[all + i] = d;
}
