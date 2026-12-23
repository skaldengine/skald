// Licht einer 2D-Szene. Erst misst jede Lampe rundum, wie weit sie sieht, dann malt sie ihr Licht in drei Bilder:
// was von vorn, von der Seite und von oben kommt. Ein Bild mit Normalen setzt sich daraus sein Licht zusammen, egal wie
// viele Lampen brennen und wie viele Bilder übereinanderliegen.
#include "flat_types.slang"

struct Push {
    Flat* f;
    Glim* glims;
    float4* walls;
    float2* solid;
    uint* depth;
    uint lamp_count, wall_count;
};
[[vk::push_constant]] Push pc;

/// So weit neben dem Bild wirft noch etwas Schatten hinein, wie in crates/skald-core/src/flat/light.rs
static const float REACH = 14;

/// Richtung als Winkel. Genau auf der Lampe gibt es keine, dort dürfte atan2 alles liefern, auch NaN
float turn_of(float2 v) { return any(v != 0) ? atan2(v.y, v.x) : 0; }
/// Schnitt des Strahls aus dem Ursprung mit einer Kante, 1e9 ohne
float meet(float2 dir, float2 a, float2 b) {
    float2 e = b - a;
    float d = dir.x * e.y - dir.y * e.x;
    if (abs(d) < 1e-9) return 1e9;
    float t = (a.x * e.y - a.y * e.x) / d, u = (a.x * dir.y - a.y * dir.x) / d;
    return t > 0 && u >= -1e-4 && u <= 1.0001 ? t : 1e9;
}

/// Eine Gruppe je Lampe leert ihre Zeile
[shader("compute")] [numthreads(64, 1, 1)]
void clear(uint3 id: SV_DispatchThreadID) {
    if (id.x < pc.lamp_count * RAYS) pc.depth[id.x] = asuint(1e9);
}

/// Die Strahlen der Sonne liegen fest in der Welt, sonst zitterten ihre Schatten, sobald die Kamera zieht. So weit
/// rückt ihr Raster, als Anteil eines Strahls. `pos` der Sonne ist die Bildmitte, r: halbe Breite aller Strahlen
float sun_shift(Glim g, float r) { return frac(dot(g.pos.xy, float2(-g.dir.y, g.dir.x)) * RAYS / (2 * r)); }
/// x: Kante, y: Lampe
[shader("compute")] [numthreads(32, 1, 1)]
void cast(uint3 id: SV_DispatchThreadID) {
    if (id.x >= pc.wall_count || id.y >= pc.lamp_count) return;
    Glim g = pc.glims[id.y];
    if ((g.flags & G_SHADOW) == 0) return;
    float4 w = pc.walls[id.x];
    uint row = id.y * RAYS;
    if (g.flags & G_SUN) {
        // Statt Winkel: Abstand quer zu den Strahlen. Tiefe: entlang der Strahlen
        float2 d = g.dir, s = float2(-d.y, d.x);
        float r = length(pc.f->half_size) * 1.5;
        float2 a = float2(dot(w.xy, s), dot(w.xy, d)), b = float2(dot(w.zw, s), dot(w.zw, d));
        if (a.x > b.x) { float2 t = a; a = b; b = t; }
        float shift = sun_shift(g, r) - .5;
        int from = int(ceil((a.x / r * .5 + .5) * RAYS + shift));
        int to = int(floor((b.x / r * .5 + .5) * RAYS + shift));
        from = max(from, 0); to = min(to, int(RAYS) - 1);
        for (int i = from; i <= to; i++) {
            float x = ((i - shift) / RAYS * 2 - 1) * r;
            float t = saturate((x - a.x) / max(b.x - a.x, 1e-6));
            // Tiefe ab weit hinter dem Bild, damit sie nie negativ wird
            InterlockedMin(pc.depth[row + i], asuint(lerp(a.y, b.y, t) + 1000));
        }
        return;
    }
    float2 a = w.xy - g.pos.xy, b = w.zw - g.pos.xy;
    float2 e = b - a;
    float near = length(a + e * saturate(-dot(a, e) / max(dot(e, e), 1e-9)));
    if (near > g.range) return;
    float a0 = turn_of(a), a1 = turn_of(b), da = a1 - a0;
    if (da > PI) da -= 2 * PI;
    if (da < -PI) da += 2 * PI;
    if (da < 0) { a0 += da; da = -da; }
    float s = a0 / (2 * PI) * RAYS - .5;
    int from = int(ceil(s)), to = int(floor(s + da / (2 * PI) * RAYS));
    for (int i = from; i <= to; i++) {
        float ang = (i + .5) / RAYS * 2 * PI;
        InterlockedMin(pc.depth[row + uint((i + int(RAYS) * 2) % int(RAYS))],
            asuint(meet(float2(cos(ang), sin(ang)), a, b)));
    }
}

struct M { float4 pos: SV_Position; };
/// Feste Flächen
[shader("vertex")]
M solid_vs(uint vi: SV_VertexID) {
    M o;
    o.pos = float4(pc.solid[vi] / pc.f->half_size * float2(1, -1), 0, 1);
    return o;
}
[shader("fragment")]
float4 solid_fs(M m): SV_Target { return 1; }

struct V {
    float4 pos: SV_Position;
    [[vk::location(0)]] float2 at: AT;
    [[vk::location(1)]] nointerpolation uint id: ID;
};
[shader("vertex")]
V lamp_vs(uint vi: SV_VertexID, uint id: SV_InstanceID) {
    static const float2 Q[6] = { float2(-1, -1), float2(1, -1), float2(1, 1),
                                 float2(-1, -1), float2(1, 1), float2(-1, 1) };
    Glim g = pc.glims[id];
    V o;
    o.at = g.flags & G_SUN ? Q[vi] * pc.f->half_size : g.pos.xy + Q[vi] * g.range;
    o.pos = float4(o.at / pc.f->half_size * float2(1, -1), 0, 1);
    o.id = id;
    return o;
}

/// Tiefe an einer Stelle des Rundblicks, 0 bis 1
float seen(uint row, float u) {
    uint i = uint(frac(u) * RAYS) % RAYS;
    return asfloat(pc.depth[row + i]);
}
/// Anteil des Lichts, das hier ankommt. `u`: Richtung, `d`: Abstand, `wide`: so breit wirkt die Quelle je Meter,
/// `into`: so weit hinter der ersten Kante liegt die Stelle, `by`: in diesem Abstand steht, was sie verdeckt
float shade(uint row, float u, float d, float r, bool sun, out float into, out float by) {
    float first = seen(row, u);
    into = max(d - first, 0);
    by = 0;
    // Suche nach Hindernissen dort, wo die Quelle sie noch umspülen könnte
    float span = sun ? r * .15 : atan(r / max(d, .05)) / (2 * PI) * 3;
    float sum = 0, n = 0;
    for (int i = -4; i <= 4; i++) {
        float b = seen(row, u + span * i / 4);
        if (b < d - .01) { sum += b; n++; }
    }
    if (n == 0) return 1;
    float b = sum / n;
    by = b;
    float w = sun ? r * (d - b) * .004 : r * (1 / max(b, .05) - 1 / d) / (2 * PI);
    w = clamp(w, .6 / RAYS, .08);
    float lit = 0;
    for (int j = -6; j <= 6; j++) {
        // Zwischen zwei Richtungen mitteln, sonst sieht man ihre Stufen
        float x = (u + w * j / 6) * RAYS - .5, k = frac(x);
        float a0 = seen(row, (floor(x) + .5) / RAYS), a1 = seen(row, (floor(x) + 1.5) / RAYS);
        lit += lerp(a0 > d - .01 ? 1 : 0, a1 > d - .01 ? 1 : 0, k);
    }
    return lit / 13;
}

struct L {
    [[vk::location(0)]] float4 l0: SV_Target0;
    [[vk::location(1)]] float4 lx: SV_Target1;
    [[vk::location(2)]] float4 ly: SV_Target2;
};
[shader("fragment")]
L lamp_fs(V v) {
    Glim g = pc.glims[v.id];
    bool sun = (g.flags & G_SUN) != 0;
    float2 to = g.pos.xy - v.at;
    float d = max(length(to), 1e-3), power = 1, u = 0, along = d;
    float3 dir;
    if (sun) {
        dir = normalize(float3(-g.dir, max(g.pos.z, .05)));
        float2 s = float2(-g.dir.y, g.dir.x);
        float r = length(pc.f->half_size) * 1.5;
        u = dot(v.at, s) / r * .5 + .5 + sun_shift(g, r) / RAYS;
        along = dot(v.at, g.dir) + 1000;
    } else {
        float x = d / g.range;
        if (x >= 1) discard;
        float z = g.pos.z, q = 1 - x * x;
        power = q * q / (1 + d * d / max(z * z, .01));
        dir = normalize(float3(to, z + 1e-5));
        if (g.cone.y > -1.5) {
            float c = dot(-to / d, g.dir);
            power *= smoothstep(g.cone.y, g.cone.x, c);
        }
        u = turn_of(-to) / (2 * PI);
    }
    float open = 1;
    if (g.flags & G_SHADOW) {
        float into, by;
        open = shade(v.id * RAYS, u, along, g.radius, sun, into, by);
        // Weit neben dem Bild rechnet niemand mehr Kanten mit. Ihr Schatten verblasst vorher, statt auf einmal zu gehen
        float2 off = abs(sun ? v.at + g.dir * (by - along) : g.pos.xy - to / d * by) - pc.f->half_size;
        open = lerp(1, open, saturate((REACH - max(off.x, off.y)) / 4));
        float2 uv = v.pos.xy / pc.f->size;
        float hard = T2[pc.f->mask].SampleLevel(S_LINEAR, flat_uv(pc.f, v.at), 0).x;
        // In Festem versickert das Licht, statt an der Kante aufzuhören
        float sunk = exp(-into / max(pc.f->soak, 1e-3) * 2.5);
        // Kein Rand davor, aber im Festen: Der Rand liegt weit draußen
        if (sun) sunk *= smoothstep(-.3, -.05, along - seen(v.id * RAYS, u));
        open = lerp(open, sunk, hard);
    }
    float3 c = g.color * power * open;
    L o;
    o.l0 = float4(c * dir.z, lum(c) * g.air);
    o.lx = float4(c * dir.x, 0);
    o.ly = float4(c * dir.y, 0);
    return o;
}
