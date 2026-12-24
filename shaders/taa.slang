// Zeitliche Kantenglättung und Hochskalieren: aus kleiner Renderauflösung wird ein scharfes Vollbild.
#include "bicubic.slang"
#include "view.slang"

struct Push {
    Frame* f;
    uint color, depth, motion, hist, out_, mask, old_depth, old_lock, lock;
    uint fresh; // 1 = kein altes Bild, 2 = nur die alte Tiefe fehlt
};
[[vk::push_constant]] Push pc;

/// Tonwerte stauchen und zurück: Ein heller Punkt soll beim Mitteln nicht alles überstrahlen
float3 tm(float3 c) { return c / (1 + max(c.r, max(c.g, c.b))); }
float3 itm(float3 c) { return c / max(1 - max(c.r, max(c.g, c.b)), 1e-3); }
/// Helligkeit und zwei Farbdifferenzen, und zurück
float3 ycc(float3 c) {
    return float3(dot(c, float3(.25, .5, .25)), dot(c, float3(.5, 0, -.5)), dot(c, float3(-.25, .5, -.25)));
}
float3 rgb(float3 c) { return float3(c.x + c.y - c.z, c.x + c.z, c.x - c.y - c.z); }
/// Lanczos mit zwei Bögen, genähert. r2: Abstand zum Quadrat in Bögen
float lanczos2(float r2) {
    r2 = min(r2, 4);
    float a = .4 * r2 - 1, b = .25 * r2 - 1;
    return (25. / 16 * a * a - 9. / 16) * b * b;
}
/// War hier vorhin etwas Näheres als das, was jetzt da ist? Dann gehört das alte Bild nicht hierher.
/// Nur wenn alle vier Nachbarn es sagen: Ein Halm, den der Versatz mal trifft und mal nicht, verdeckt nichts.
bool uncovered(Frame* f, float2 uv, float2 pu, float z) {
    float4 was = T2[pc.old_depth].GatherRed(S_POINT, pu);
    float far = min(min(was.x, was.y), min(was.z, was.w));
    float3 p = z > 0 ? world_of(f, uv + f->jitter * f->res_inv, z) : f->cam + ray_dir(f, uv) * 1e5;
    float w = mul(f->vp_prev, float4(p, 1)).w;
    return far > 0 && f->near / far < w * .96 - .08;
}
/// Ist der mittlere Punkt ein dünner Grat (Halm, Draht, Funke)? Kein Viertel seiner Nachbarn sieht aus wie er
bool ridge(float n[9]) {
    float c = n[4], lo = 1, hi = 0;
    uint like = 16;
    for (int i = 0; i < 9; i++) {
        if (i == 4) continue;
        float d = max(n[i], c) / max(min(n[i], c), 1e-4);
        if (d < 1.12) like |= 1u << i;
        else { lo = min(lo, n[i]); hi = max(hi, n[i]); }
    }
    if (c <= hi && c >= lo) return false;
    const uint quads[4] = {27, 54, 216, 432};
    for (int i = 0; i < 4; i++) if ((like & quads[i]) == quads[i]) return false;
    return true;
}

/// Ein Punkt des kleinen Bildes: Farbe gestaucht als Helligkeit und Farbdifferenzen, Maske, Tiefe
struct Dot {
    float3 c;
    float2 mask;
    float z;
};
/// Größer wird die Umgebung einer Kachel nie: acht Punkte, einer für den Versatz und je einer ringsum
static const uint WIDE = 11;
groupshared Dot DOTS[WIDE * WIDE];
Dot dot_at(Frame* f, int2 q) {
    q = clamp(q, int2(0), int2(f->res) - 1);
    Dot o;
    o.c = ycc(tm(T2[pc.color].Load(int3(q, 0)).rgb));
    o.mask = T2[pc.mask].Load(int3(q, 0)).xy;
    o.z = T2[pc.depth].Load(int3(q, 0)).x;
    return o;
}
/// Punkt im kleinen Bild, der einem Punkt der Ausgabe am nächsten liegt
int2 nearest(Frame* f, uint2 px) { return int2(floor((float2(px) + .5) / f->out_res * f->res + f->jitter)); }

[shader("compute")] [numthreads(8, 8, 1)]
void taa(uint3 id: SV_DispatchThreadID, uint3 tile: SV_GroupID, uint index: SV_GroupIndex) {
    Frame* f = pc.f;
    bool pooled = saves(f, T_UPSCALE_GROUP);
    // Linke obere Ecke der Umgebung und so viel davon, wie diese Vergrößerung braucht
    int2 first = nearest(f, tile.xy * 8) - 1;
    uint2 size = min(uint2(floor(7 * f->res / f->out_res)) + 4, uint2(WIDE));
    if (pooled)
        for (uint i = index; i < size.x * size.y; i += 64)
            DOTS[i] = dot_at(f, first + int2(i % size.x, i / size.x));
    GroupMemoryBarrierWithGroupSync();
    if (any(float2(id.xy) >= f->out_res)) return;
    float2 uv = (float2(id.xy) + .5) / f->out_res;
    float2 sp = uv * f->res;
    int2 c = nearest(f, id.xy);
    // Proben liegen durch den Jitter versetzt, Gewicht nach Abstand zum Zielpixel
    float3 sum = 0, m1 = 0, m2 = 0, lo = 1e9, hi = -1e9;
    float ws = 0, wn = 0, best = 0, bz = -1, lums[9];
    int2 bp = c;
    float scale = f->out_res.x / f->res.x, k = min(scale * 1.1, 1.9);
    float2 mask = 0;
    for (int y = -1; y <= 1; y++)
        for (int x = -1; x <= 1; x++) {
            int2 q = clamp(c + int2(x, y), int2(0), int2(f->res) - 1);
            Dot o;
            if (pooled) {
                uint2 at = min(uint2(c + int2(x, y) - first), size - 1);
                o = DOTS[at.y * size.x + at.x];
            } else
                o = dot_at(f, q);
            float3 s = o.c;
            float2 d = (float2(q) + .5 - f->jitter) - sp;
            float w = lanczos2(dot(d, d) * k * k);
            if (f->reference == 2) w = all(abs(d) <= .5) ? 1 : 0; // Vergleichsbild: Mittel über den Bildpunkt
            sum += s * w;
            ws += w;
            best = max(best, w);
            float g = exp(-dot(d, d) * 1.4);
            m1 += s * g;
            m2 += s * s * g;
            wn += g;
            lo = min(lo, s);
            hi = max(hi, s);
            lums[y * 3 + x + 4] = s.x;
            mask = max(mask, o.mask * (all(abs(d) < 1) ? 1 : 0));
            if (o.z > bz) {
                bz = o.z;
                bp = q;
            }
        }
    m1 /= wn;
    m2 /= wn;
    // Weit weg von jeder Probe taugt der scharfe Kern nicht
    float3 cur = ws > .05 ? clamp(sum / ws, lo, hi) : m1;
    float3 sd = sqrt(max(m2 - m1 * m1, 0));
    float2 pu = uv + T2[pc.motion].Load(int3(bp, 0)).xy;
    bool ok = !(pc.fresh & 1) && all(pu > 0) && all(pu < 1);
    if (f->reference == 2) {
        float4 h = ok ? T2[pc.hist].Load(int3(id.xy, 0)) : 0;
        float n = h.a + ws;
        float3 r = n > 0 ? itm(rgb(lerp(ycc(tm(h.rgb)), sum / max(ws, 1), ws / n))) : 0;
        RW[pc.out_][id.xy] = float4(r, n);
        return;
    }
    if (ok && pc.fresh == 0) ok = !uncovered(f, uv, pu, bz);
    float4 h = ok ? max(bicubic(T2[pc.hist], pu, f->out_res), 0) : 0;
    float2 lock = ok ? T2[pc.old_lock].SampleLevel(S_LINEAR, pu, 0).xy : 0;
    float3 hc = ycc(tm(h.rgb));
    float spd = length((pu - uv) * f->out_res);
    // Dünnes, das nicht jedes Bild trifft, bleibt eine Runde des Versatzes lang stehen. Es zählt erst beim zweiten
    // Mal. Ändert sich ringsum die Helligkeit, etwa weil ein Schatten kommt, gilt es sofort nicht mehr.
    float round = .5 / (8 * scale * scale + 2);
    lock.x = max(lock.x - round, 0) * (1 - mask.x);
    if (abs(m1.x - lock.y) > .4 * max(m1.x, lock.y)) lock.x = 0;
    if (best > .45 && ridge(lums)) {
        lock.y = lock.x > 0 ? lerp(lock.y, m1.x, .2) : m1.x;
        lock.x = min(lock.x + .5, 1);
    }
    float hold = saturate(lock.x * 2 - 1) * saturate(1 - spd / 20);
    // Verlauf auf die Farbnachbarschaft begrenzen (Kegel statt harter Schnitt)
    float g = lerp(1.5, 1.0, saturate(max(spd / 12, mask.x * 2)));
    float3 a = max(m1 - sd * g, lo), b = min(m1 + sd * g, hi);
    float3 cen = (a + b) * .5, ext = (b - a) * .5 + 1e-4;
    float3 v = hc - cen;
    float mx = max(abs(v.x / ext.x), max(abs(v.y / ext.y), abs(v.z / ext.z)));
    if (mx > 1) hc = lerp(cen + v / mx, hc, hold);
    float n = min(h.a, lerp(lerp(24, 10, saturate(spd / 30)), 5, saturate(max(mask.x, mask.y) * 1.5)));
    float al = ok ? saturate(best / (n * .55 + best)) : 1;
    al = max(al, mx > 1 ? .07 * best * (1 - hold) : 0);
    // Funken und Rauch haben keine Bewegung im Bild: Dort zählt vor allem das neue Bild
    al = max(al, mask.x * .5);
    cur = lerp(cur, m1, saturate((al - .4) * 1.6) * saturate(1.2 - best));
    float3 r = itm(rgb(lerp(hc, cur, al)));
    RW[pc.out_][id.xy] = float4(select(isfinite(r), max(r, 0), float3(0)), min(n + best, 40));
    RW[pc.lock][id.xy] = float4(lock, 0, 0);
}
