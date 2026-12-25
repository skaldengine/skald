// Gerechneter Rauch, Brand und Explosion: Bilderfolgen von Volumen aus einer Strömungsrechnung, durch die der
// Blick wandert. Ein grobes Gitter je Volumen hält vorher fest, wie viel Sonne und Himmel im Rauch ankommt und wie
// viel ihn das Feuer von innen beleuchtet. Gegenstück: crates/skald-render/src/frame/volumes.rs
#include "cloud_shade.slang"
#include "composite_fire.slang"
#include "lights.slang"
#include "mask.slang"
#include "math.slang"
#include "noise.slang"
#include "pane_side.slang"
#include "rays.slang"

struct Vol {
    float3 pos; // Mitte des Kastens
    float frame;
    float3 half;
    float heat;
    float3 color;
    float density;
    float3 tint;
    uint tex;
    float2 turn; // Kosinus und Sinus der Drehung um y
    uint frames;
    uint loops;
    float2 lean; // so weit neigt der Wind es je Meter Höhe zur Seite, in x und z der Welt
    float2 pad;
    float3 body; // wer gerade hindurchgeht, von der Mitte aus in Koordinaten des Kastens
    float body_r; // 0 = niemand
};
struct VolPush {
    Frame* f;
    Vol* v;
    uint n;
    uint depth;
    uint cells_out;
    uint cells;
    uint pane; // siehe pane_side.slang
};
[[vk::push_constant]] VolPush pc;
static const uint3 CELLS = uint3(32, 40, 32);
static const float SLOTS = 8;

/// In die Koordinaten des Kastens und zurück: gedreht und vom Wind geneigt. Gerade Strahlen bleiben gerade
float3 into(Vol v, float3 d) {
    d.xz -= v.lean * d.y;
    return float3(d.x * v.turn.x - d.z * v.turn.y, d.y, d.x * v.turn.y + d.z * v.turn.x);
}
float3 out_of(Vol v, float3 d) {
    float3 o = float3(d.x * v.turn.x + d.z * v.turn.y, d.y, d.z * v.turn.x - d.x * v.turn.y);
    o.xz += v.lean * d.y;
    return o;
}
/// Ein Leib drängt den Rauch zur Seite: Was dort war, liegt jetzt dicht um ihn herum. p: von der Mitte aus
float3 parted(Vol v, float3 p) {
    if (v.body_r <= 0) return p;
    float3 d = (p - v.body) * float3(1, .5, 1);
    float l = length(d) / v.body_r;
    return l > 2 ? p : v.body + (p - v.body) * sqrt(saturate((l * l - .6) / 3.4)) * 2 / max(l, .05);
}
/// Lichtweg je Meter bei vollem Ruß: Ein großer Brand ist so dicht wie ein kleiner
float thick(Vol v) { return v.density * 9 / v.half.x; }
/// Hitze und Ruß, q: 0 bis 1 im Kasten
float2 stuff(Vol v, float3 q, uint add) {
    if (any(q <= 0) || any(q >= 1)) return 0;
    uint i = uint(v.frame) + add;
    i = v.loops != 0 ? i % v.frames : min(i, v.frames - 1);
    float2 s = T3[NonUniformResourceIndex(v.tex + i)].SampleLevel(S_LINEAR, q, 0).xy;
    // An den Wänden des Kastens läuft alles aus
    float3 e = min(q, 1 - q);
    return s * smoothstep(0, .09, min(e.x, e.z)) * smoothstep(0, .12, 1 - q.y);
}
/// Anteil Licht, der aus Richtung d (in Koordinaten des Kastens) bis q kommt
float passes(Vol v, float3 q, float3 d, float reach, int n) {
    float st = reach / n, sum = 0;
    for (int i = 0; i < n; i++) sum += stuff(v, q + d * (i + .5) * st / (v.half * 2), 0).y;
    return exp(-sum * st * thick(v) * .7);
}
[shader("compute")] [numthreads(4, 4, 4)]
void vol_light(uint3 id: SV_DispatchThreadID) {
    uint k = id.z / CELLS.z;
    if (k >= pc.n) return;
    Frame* f = pc.f;
    Vol v = pc.v[k];
    float3 q = (float3(id.x, id.y, id.z % CELLS.z) + .5) / CELLS;
    float3 l = into(v, f->sun_dir);
    float reach = v.half.x * 1.6;
    float3 at = v.pos + out_of(v, (q * 2 - 1) * v.half);
    float sun = passes(v, q, l, reach, 9) * cloud_shade(f, at);
    if (sun > .01 && shadowed(f, at, f->sun_dir, .05, 200, 1)) sun = 0;
    float sky = passes(v, q, float3(0, 1, 0), reach, 4) * .4;
    float glow = 0;
    static const float3 D[6] = { float3(.8, .5, .3), float3(-.8, .5, -.3), float3(.3, -.2, -.9), float3(-.3, -.2, .9),
        float3(.4, -.9, .1), float3(-.2, -.95, -.2) };
    for (int i = 0; i < 6; i++) {
        if (i < 4) sky += passes(v, q, D[i] * float3(1, abs(D[i].y) / D[i].y, 1), reach, 3) * .15;
        for (int s = 1; s <= 3; s++) {
            float d = s * s * .11;
            glow += stuff(v, q + D[i] * d * v.half.x / (v.half * 2), 0).x / (1 + s * 1.5);
        }
    }
    RW3[pc.cells_out][id] = float4(sun, sky, sqrt(saturate(glow / 5)), 1);
}
float3 cell(uint k, float3 q) {
    float z = clamp(q.z * CELLS.z, .5, CELLS.z - .5) + k * CELLS.z;
    return T3[pc.cells].SampleLevel(S_LINEAR, float3(q.xy, z / (CELLS.z * SLOTS)), 0).xyz;
}

/// Lampen ringsum, an einer Stelle für den ganzen Bildpunkt. In der Nähe des Kastens trifft jede nur einen Teil
float3 lamps_at(Vol v, float3 p, inout uint s) {
    Draw lot = Draw(cell_at(pc.f, p), 3, rnd(s));
    float3 sum = 0;
    uint id;
    float w;
    while (lot.next(pc.f->lamps, id, w)) {
        Light l = pc.f->lights[id];
        if ((l.flags & LF_KEYED) != 0) continue;
        Ray2Lamp r = to_lamp(l, p, any_centre(l));
        float d2 = sq(r.dist);
        sum += r.e * w * d2 / (d2 + sq(v.half.x) * .5);
    }
    return sum;
}

struct Box {
    float4 pos: SV_Position;
    nointerpolation uint k: TEXCOORD0;
    float3 at: TEXCOORD1;
};
[shader("vertex")]
Box vol_vs(uint vi: SV_VertexID) {
    // Nur die hinteren Seiten zählen, damit die Kamera auch darin stehen darf
    static const uint C[36] = { 0, 1, 3, 0, 3, 2, 4, 6, 7, 4, 7, 5, 0, 4, 5, 0, 5, 1, 2, 3, 7, 2, 7, 6, 0, 2, 6, 0, 6,
        4, 1, 5, 7, 1, 7, 3 };
    Vol v = pc.v[vi / 36];
    uint c = C[vi % 36];
    Box o;
    o.k = vi / 36;
    o.at = v.pos + out_of(v, (float3(c & 1, c >> 1 & 1, c >> 2) * 2 - 1) * v.half);
    o.pos = mul(pc.f->vp, float4(o.at, 1));
    return o;
}
[shader("fragment")]
Over vol_fs(Box b) {
    Frame* f = pc.f;
    Vol v = pc.v[b.k];
    float3 d = normalize(b.at - f->cam), o = into(v, f->cam - v.pos), r = into(v, d);
    float3 a0 = (-v.half - o) / r, a1 = (v.half - o) / r;
    float3 lo = min(a0, a1), hi = max(a0, a1);
    float t0 = max(max(lo.x, max(lo.y, lo.z)), .05), t1 = min(hi.x, min(hi.y, hi.z));
    // Jeder Bildpunkt liegt auf einer vorderen und einer hinteren Seite, gerechnet wird einmal
    if (dot(b.at - f->cam, d) < (t0 + t1) * .5) discard;
    float z = T2[pc.depth].Load(int3(b.pos.xy, 0)).x;
    float along = abs(dot(d, float3(f->view[2].xyz)));
    t1 = min(t1, z <= 0 ? 1e5 : f->near / z / max(along, .05));
    // Steht Glas im Rauch, zählt in jedem Durchgang nur seine Seite davon
    if ((pc.pane & 3) != 0) {
        float g = abs(T2[pc.pane >> 2].Load(int3(b.pos.xy, 0)).x) / max(along, .05);
        if ((pc.pane & 3) == 2)
            t1 = g > 0 ? min(t1, g) : t1;
        else
            t0 = g > 0 ? max(t0, g) : t1;
    }
    if (t1 <= t0) discard;
    int n = int(lerp(40, 14, saturate((t0 / v.half.x - 4) / 40)));
    float st = min(v.half.x * 2.6, t1 - t0 + v.half.x * .4) / n, j = blue2(f, uint2(b.pos.xy), f->number & 7).x;
    float s = dot(d, f->sun_dir), size = v.half.x;
    // Zwei Keulen: nach vorn gestreut und ein wenig zurück. Ringsum gleich hell wäre 1
    float phase = .55 * .64 / pow(1.36 - 1.2 * s, 1.5) + .45 * .84 / pow(1.16 + .8 * s, 1.5);
    // Feuer ist auf dem fertigen Bild gleich hell, so wie das alte in composite_fire.slang
    float fire_k = .62 / max(f->exposure, .01);
    float3 warm = fire_color(.75, v.tint) * .16 * v.heat * fire_k;
    float3 c = 0;
    float tr = 1, dist = 0, seen = 0;
    for (float t = t0 + j * st; t < t1 && tr > .02; t += st) {
        float3 p = parted(v, o + r * t), q = p / v.half * .5 + .5;
        float2 m = lerp(stuff(v, q, 0), stuff(v, q, 1), frac(v.frame));
        if (m.x + m.y < .004) continue;
        // Feine Fransen, die das grobe Volumen nicht auflöst. Sie steigen mit
        float3 g = p / size * 5.5 - float3(0, v.frame * .10, 0);
        float nz = vnoise(g) * .6 + vnoise(g * 2.3 + 7) * .4;
        float soot = saturate(m.y * 1.25 - min((1 - m.y) * .42, m.y * .95) * nz);
        float hot = saturate(m.x * (.55 + 1.0 * nz) * v.heat);
        float3 l = cell(b.k, q);
        float part = 1 - exp(-soot * thick(v) * st);
        float3 in_light = f->sun_color * l.x * phase * .24 + f->ambient * l.y * .9 + warm * l.z * l.z;
        c += tr * (v.color * in_light * part + fire_color(hot, v.tint) * (st / size * 2.6 * v.heat * fire_k));
        dist += tr * part * t;
        seen += tr * part;
        tr *= (1 - part) * exp(-hot * st / size * 1.2);
    }
    if (tr > .998) discard;
    float at = seen > 0 ? dist / seen : t0;
    uint seed = pcg(uint(b.pos.x) + pcg(uint(b.pos.y) + pcg(f->number)));
    if (seen > .02) c += v.color * lamps_at(v, f->cam + d * at, seed) * seen * .2;
    float4 clip = mul(f->vp, float4(f->cam + d * at, 1));
    float4 air = T3[f->fog_tex].SampleLevel(S_LINEAR,
        float3(clip.xy / clip.w * .5 + .5, pow(saturate(clip.w / f->fog_far), 1 / 2.2)), 0);
    return over(f, float4(c * air.a + air.rgb * (1 - tr), 1 - tr));
}
