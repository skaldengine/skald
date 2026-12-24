// Strömungsgitter, erster Schritt: Luft, Hitze, Rauch und Brennbares ziehen mit der Strömung, Quellen geben nach, und
// was heiß genug ist, verbrennt.
#include "flow_types.slang"
#include "math.slang"
#include "noise.slang"

/// Weg durch die Zellen, der vor Wänden endet. a: Anfang, d: Weg, beides in Zellen
float3 flow_walk(FlowGrid g, float3 a, float3 d) {
    float far = max(abs(d.x), max(abs(d.y), abs(d.z)));
    if (far < 1e-4) return a;
    if (far > 8) {
        d *= 8 / far;
        far = 8;
    }
    int n = int(ceil(far));
    float3 s = d / n, p = a;
    int3 c = int3(floor(a));
    for (int k = 0; k < n; k++) {
        float3 q = p + s;
        int3 e = int3(floor(q));
        if (any(e != c)) {
            // Draußen ist nichts mehr im Weg
            if (!flow_in(g.n, e)) return q + s * (n - 1 - k);
            // Höchstens eine Zelle je Achse, eine nach der anderen
            if (e.x != c.x) {
                bool up = e.x > c.x;
                if ((flow_open(g, c) & (up ? OPEN_E : OPEN_W)) == 0) {
                    q.x = c.x + (up ? .98 : .02);
                    s.x = 0;
                } else
                    c.x = e.x;
            }
            if (e.y != c.y) {
                bool up = e.y > c.y;
                if ((flow_open(g, c) & (up ? OPEN_U : OPEN_D)) == 0) {
                    q.y = c.y + (up ? .98 : .02);
                    s.y = 0;
                } else
                    c.y = e.y;
            }
            if (e.z != c.z) {
                bool up = e.z > c.z;
                if ((flow_open(g, c) & (up ? OPEN_S : OPEN_N)) == 0) {
                    q.z = c.z + (up ? .98 : .02);
                    s.z = 0;
                } else
                    c.z = e.z;
            }
        }
        p = q;
    }
    return p;
}
/// Ort im Gitter von vorhin
float3 before(FlowGrid g, float3 p) { return (g.lo + p * g.cell - g.was) / g.was_cell; }
/// Luft von vorhin. Von draußen kommt der Wind
float3 air_was(FlowGrid g, float3 p) {
    float3 q = before(g, p), n = float3(g.n);
    if (any(q < 0) || any(q > n)) return g.wind;
    return flow_vel(pc.a, n, q);
}
/// Luft, die zu diesem Ort gezogen ist
float3 air_to(FlowGrid g, float3 p) { return air_was(g, flow_walk(g, p, air_was(g, p) * (-g.dt / g.cell))); }

float4 stuff_was(FlowGrid g, float3 p) {
    float3 q = before(g, p), n = float3(g.n);
    if (any(q < 0) || any(q > n)) return 0;
    return T3[pc.c].SampleLevel(S_LINEAR, q / n, 0);
}
/// Scharf lesen (Catmull-Rom aus sieben Proben), damit feine Schwaden nicht nach wenigen Bildern verwaschen sind
float4 stuff_sharp(FlowGrid g, float3 p) {
    float3 q = before(g, p), n = float3(g.n);
    if (any(q < 1.5) || any(q > n - 1.5)) return stuff_was(g, p);
    float3 m = floor(q - .5) + .5, f = q - m;
    float3 w0 = f * (-.5 + f * (1 - .5 * f)), w1 = 1 + f * f * (-2.5 + 1.5 * f);
    float3 w2 = f * (.5 + f * (2 - 1.5 * f)), w3 = f * f * (-.5 + .5 * f);
    float3 w = w1 + w2, c = (m + w2 / w) / n, a = (m - 1) / n, b = (m + 2) / n;
#define READ(x, y, z) T3[pc.c].SampleLevel(S_LINEAR, float3(x, y, z), 0)
    float4 mid = READ(c.x, c.y, c.z);
    float4 sum = mid * (w.x * w.y * w.z);
    float all = w.x * w.y * w.z;
    float4 top = mid;
#define SIDE(x, y, z, k) \
    { \
        float4 v = READ(x, y, z); \
        sum += v * (k); \
        all += k; \
        top = max(top, v); \
    }
    SIDE(a.x, c.y, c.z, w0.x * w.y * w.z);
    SIDE(b.x, c.y, c.z, w3.x * w.y * w.z);
    SIDE(c.x, a.y, c.z, w.x * w0.y * w.z);
    SIDE(c.x, b.y, c.z, w.x * w3.y * w.z);
    SIDE(c.x, c.y, a.z, w.x * w.y * w0.z);
    SIDE(c.x, c.y, b.z, w.x * w.y * w3.z);
#undef SIDE
#undef READ
    // Darüber hinaus schwänge es
    return clamp(sum / all, 0, top);
}
/// Abstand zum Rand einer Quelle, innen negativ
float source_gap(FlowSource e, float3 p) {
    float3 v = p - e.pos, d = abs(v + 2 * cross(e.back.xyz, cross(e.back.xyz, v) + e.back.w * v));
    if (e.ball != 0) return (length(d / e.half_) - 1) * min(e.half_.x, min(e.half_.y, e.half_.z));
    float3 q = d - e.half_;
    return length(max(q, 0)) + min(max(q.x, max(q.y, q.z)), 0);
}
/// Was die Quellen dazugeben. v: Luft, s: Hitze, Rauch, Brennbares
void feed(FlowGrid g, float3 p, inout float3 v, inout float4 s) {
    float3 o = p - pc.f->origin;
    for (uint i = 0; i < g.sources_n; i++) {
        FlowSource e = g.sources[i];
        float w = saturate(.5 - source_gap(e, p) / g.cell);
        if (w <= 0) continue;
        if (e.ragged > 0) {
            float3 q = o * e.grain + float3(e.seed, -pc.f->time * 2.2, e.seed * .37);
            w *= lerp(1, saturate(vnoise(q) * 2.6 - .7), e.ragged);
        }
        s.x = max(s.x, lerp(s.x, e.heat, saturate(w * g.dt * 14)));
        s.y += e.soot * w * g.dt;
        s.z += e.fuel * w * g.dt;
        v = lerp(v, e.vel, saturate(w * g.dt * 8));
    }
    s = min(s, float4(2.5, 6, 5, 0));
}
/// a: Luft und Druck, c: Hitze, Rauch, Brennbares, beides von vorhin. b, d: dasselbe neu, in d.w die Ausdehnung
[shader("compute")] [numthreads(4, 4, 4)]
void flow_move(uint3 id: SV_DispatchThreadID) {
    FlowGrid g = *pc.g;
    if (any(id >= g.n)) return;
    float3 p = float3(id) + .5, v = 0;
    float4 s = 0;
    float press = 0;
    if (g.fresh != 1) {
        v = float3(air_to(g, p - float3(.5, 0, 0)).x, air_to(g, p - float3(0, .5, 0)).y,
            air_to(g, p - float3(0, 0, .5)).z);
        float3 q = flow_walk(g, p, air_was(g, p) * (-g.dt / g.cell));
        float3 at = flow_snug(g, q);
        s = all(at == q) ? stuff_sharp(g, q) : stuff_was(g, at);
        float3 old = before(g, p), n = float3(g.n);
        if (all(old >= 0) && all(old <= n)) press = T3[pc.a].SampleLevel(S_LINEAR, old / n, 0).w;
    }
    s.w = 0;
    feed(g, g.lo + p * g.cell, v, s);
    // Brennbares verbrennt, wo es heiß ist. Davon wird es heißer, rußiger und größer
    float b = s.z * (1 - exp(-g.dt * g.burn)) * smoothstep(.04, .2, s.x);
    s.z -= b;
    s.x += b * 1.3;
    s.y += b * g.soot;
    s.w = b * g.swell / g.dt;
    // Heißes strahlt mehr ab als Warmes: Die Flamme vergeht, der warme Rauch steigt noch lange
    s.x /= 1 + g.cool * g.dt * s.x;
    s.y *= exp(-g.fade * g.dt);
    bool good = all(isfinite(v)) && all(isfinite(s)) && isfinite(press);
    RW3[pc.b][id] = good ? float4(clamp(v, -60, 60), press) : float4(0);
    RW3[pc.d][id] = good ? s : float4(0);
}
