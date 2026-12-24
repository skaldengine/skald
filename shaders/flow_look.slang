// Rauch und Feuer aus den Strömungsgittern zeichnen: Der Blick wandert hindurch, meist für jeden vierten Bildpunkt, und
// das Ergebnis legt sich so über das Bild, dass Kanten davor scharf bleiben.
#include "composite_fire.slang"
#include "flow_types.slang"
#include "mask.slang"
#include "math.slang"
#include "noise.slang"
#include "view.slang"

/// Der Bildpunkt, für den ein Punkt des kleinen Bildes steht. Er wechselt mit jedem Bild
int2 stands_for(int2 q) {
    if (pc.every == 1) return q;
    uint k = pc.f->number & 3;
    return min(q * int(pc.every) + int2(k & 1, (k >> 1) ^ (k & 1)), int2(pc.f->res) - 1);
}
/// Abstand der Fläche an einem Bildpunkt entlang der Blickachse
float depth_at(int2 px) {
    float z = T2[pc.depth].Load(int3(px, 0)).x;
    return z <= 0 ? 1e5 : pc.f->near / z;
}
/// Rauschen, das mit der Luft zieht: zwei Lagen im Wechsel, jede beginnt neu, wenn man sie gerade nicht sieht.
/// p: Ort, v: Luft, k: Wellen je Meter
float torn(float3 p, float3 v, float k) {
    float t = pc.f->time * 1.4, a = frac(t), b = frac(t + .5), w = abs(a * 2 - 1);
    float3 q = (p - v * (a / 1.4)) * k + floor(t) * 7.3, r = (p - v * (b / 1.4)) * k + floor(t + .5) * 7.3 + 19.7;
    float x = vnoise(q) * .6 + vnoise(q * 2.3 + 7) * .4, y = vnoise(r) * .6 + vnoise(r * 2.3 + 7) * .4;
    // Gemischt wäre es matter als jedes für sich
    return saturate((lerp(x, y, w) - .5) / sqrt(sq(w) + sq(1 - w)) + .5);
}
/// Ein Gitter von t0 bis t1. d: Blick, j: Zufall. Farbe, dahinter wie viel hindurchkommt
float4 through(FlowGrid g, float3 d, float t0, float t1, float j) {
    Frame* f = pc.f;
    float3 n = float3(g.n), o = f->cam - g.lo;
    float wide = g.n.x * g.cell * .5, thick = g.density * 3;
    int most = int(lerp(60, 18, saturate((t0 / wide - 3) / 30)) * pc.fine);
    float st = max((t1 - t0) / most, g.cell * .6);
    float s = dot(d, f->sun_dir), fire_k = .62 / max(f->exposure, .01);
    float phase = .55 * .64 / pow(1.36 - 1.2 * s, 1.5) + .45 * .84 / pow(1.16 + .8 * s, 1.5);
    float3 c = 0;
    float tr = 1, dist = 0, seen = 0;
    for (float t = t0 + j * st; t < t1 && tr > .015; t += st) {
        float3 w = o + d * t, p = w / g.cell;
        float3 v = T3[NonUniformResourceIndex(g.vel)].SampleLevel(S_LINEAR, p / n, 0).xyz;
        // Zwischen zwei Rechenschritten zieht der Rauch in seiner Richtung weiter
        p = flow_snug(g, p - v * (g.owed / g.cell));
        float2 m = T3[NonUniformResourceIndex(g.stuff)].SampleLevel(S_LINEAR, p / n, 0).xy;
        if (m.x + m.y < .004) continue;
        // An den Wänden des Kastens läuft alles aus
        float3 q = p / n, e = min(q, 1 - q);
        m *= smoothstep(0, .08, min(e.x, e.z)) * smoothstep(0, .16, 1 - q.y);
        float nz = torn(w + g.lo - f->origin, v, .16 / g.cell);
        float soot = saturate(m.y * 1.25 - min(max(1 - m.y, 0) * .42, m.y * .95) * nz) * max(m.y, 1) * g.share;
        float hot = saturate((m.x - .12) * 1.15) * (.5 + 1.0 * nz) * g.heat;
        float4 l = T3[NonUniformResourceIndex(g.light)].SampleLevel(S_LINEAR, p / n, 0);
        float part = 1 - exp(-soot * thick * st);
        float3 in_light = f->sun_color * (l.a * phase * .24) + l.rgb;
        c += tr * (g.color * in_light * part + fire_color(saturate(hot), g.tint) * (st / wide * 3 * g.share * fire_k));
        dist += tr * part * t;
        seen += tr * part;
        tr *= (1 - part) * exp(-saturate(hot) * g.share * st / wide * 1.2);
    }
    if (tr > .999) return float4(c, 1);
    // Der Nebel davor
    float at = seen > .01 ? dist / seen : (t0 + t1) * .5;
    float4 clip = mul(f->vp, float4(f->cam + d * at, 1));
    float4 air = T3[f->fog_tex].SampleLevel(S_LINEAR,
        float3(clip.xy / clip.w * .5 + .5, pow(saturate(clip.w / f->fog_far), 1 / 2.2)), 0);
    return float4(c * air.a + air.rgb * (1 - tr), tr);
}
/// Alle Gitter in das kleine Bild b: Farbe, in w die Deckkraft
[shader("compute")] [numthreads(8, 8, 1)]
void flow_view(uint3 id: SV_DispatchThreadID) {
    if (any(id.xy >= pc.size)) return;
    Frame* f = pc.f;
    int2 px = stands_for(int2(id.xy));
    float3 d = ray_dir(f, (float2(px) + .5) / f->res);
    float along = max(abs(dot(d, float3(f->view[2].xyz))), .05);
    float t0 = .05, t1 = depth_at(px) / along;
    // Steht Glas im Rauch, zählt in jedem Durchgang nur seine Seite davon
    if ((pc.pane & 3) != 0) {
        float z = abs(T2[pc.pane >> 2].Load(int3(px, 0)).x) / along;
        if ((pc.pane & 3) == 2)
            t1 = z > 0 ? min(t1, z) : t1;
        else
            t0 = z > 0 ? max(t0, z) : t1;
    }
    float j = blue2(f, id.xy, f->number & 7).x;
    float3 c = 0;
    float tr = 1;
    for (uint k = 0; k < pc.n && tr > .015; k++) {
        FlowGrid g = pc.g[k];
        float3 a = (g.lo - f->cam) / d, b = (g.lo + float3(g.n) * g.cell - f->cam) / d;
        float3 lo = min(a, b), hi = max(a, b);
        float from = max(t0, max(lo.x, max(lo.y, lo.z))), to = min(t1, min(hi.x, min(hi.y, hi.z)));
        if (to <= from) continue;
        float4 one = through(g, d, from, to, j);
        c += tr * one.rgb;
        tr *= one.a;
    }
    RW[pc.b][id.xy] = all(isfinite(c)) ? float4(min(c, F16_MOST), 1 - tr) : float4(0);
}

[shader("vertex")]
float4 flow_vs(uint vi: SV_VertexID): SV_Position {
    return float4(float2(vi << 1 & 2, vi & 2) * 2 - 1, 0, 1);
}
/// a: das kleine Bild. Von seinen Nachbarn zählen die, hinter denen dieselbe Fläche steht
[shader("fragment")]
Over flow_fs(float4 pos: SV_Position) {
    int2 px = int2(pos.xy);
    float4 c = 0;
    if (pc.every == 1) {
        c = T2[pc.a].Load(int3(px, 0));
    } else {
        float2 h = pos.xy / float(pc.every) - .5;
        int2 b = int2(floor(h));
        float2 r = h - float2(b);
        float z = depth_at(px), all = 0;
        for (int k = 0; k < 4; k++) {
            int2 o = int2(k & 1, k >> 1), q = clamp(b + o, int2(0), int2(pc.size) - 1);
            float y = depth_at(stands_for(q));
            float2 u = select(o == 1, r, 1 - r);
            float w = (u.x * u.y + .02) / (.03 + abs(y - z) / max(min(y, z), .1));
            c += T2[pc.a].Load(int3(q, 0)) * w;
            all += w;
        }
        c /= all;
    }
    if (c.a <= .0015 && lum(c.rgb) * pc.f->exposure <= .0015) discard;
    return over(pc.f, c);
}
