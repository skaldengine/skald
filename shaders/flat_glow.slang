// Leuchtendes beleuchtet seine Umgebung: Kristalle, Glut und angestrahlte Wände werfen Licht um Ecken, und Ecken
// bleiben dunkel. Dazu läuft das Licht in Stufen: nahe Strahlen dicht und kurz, ferne wenige und lang.
#include "flat_types.slang"

struct Push {
    Flat* f;
    /// Leuchtendes mit seinen Verkleinerungen, die nächste Stufe, das Ergebnis dieser
    uint emit, far, dst, level;
    uint3 out_rw;
    uint last;
    /// Größe des Leuchtbilds, Punkte je Meter
    float2 size;
    float per;
    uint near;
    uint src_rw, dst_rw;
    float2 dst_size;
};
[[vk::push_constant]] Push pc;

/// Länge der ersten Strahlen in Punkten des Leuchtbilds
static const float BASE = 1.5;

/// Dichte: was fest ist, verdeckt ganz. Leuchtendes dazwischen strahlt auf jedem Meter etwas ab
[shader("compute")] [numthreads(8, 8, 1)]
void pack(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    float2 uv = (id.xy + .5) / pc.size;
    float hard = T2[pc.f->mask].SampleLevel(S_LINEAR, uv + pc.f->slide, 0).x;
    float3 c = T2[pc.far].SampleLevel(S_LINEAR, uv, 0).rgb;
    RW[pc.dst_rw][id.xy] = float4(min(c, 30), hard > .5 ? 1 : 0);
}
[shader("compute")] [numthreads(8, 8, 1)]
void shrink(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.dst_size)) return;
    float4 c = 0;
    for (uint i = 0; i < 4; i++) c += rw_load(pc.src_rw, min(id.xy * 2 + uint2(i & 1, i >> 1), uint2(pc.size) - 1));
    RW[pc.dst_rw][id.xy] = c / 4;
}

float2 way(uint d, uint n) {
    float a = (d + .5) / n * 2 * PI;
    return float2(cos(a), sin(a));
}
/// Ein Stück Strahl. a: so viel kommt am Ende noch durch
float4 march(float2 from, float2 dir, float len, uint mip) {
    float step = exp2(mip), t = 0;
    float4 o = float4(0, 0, 0, 1);
    for (int i = 0; i < 64 && t < len; i++, t += step) {
        float2 p = from + dir * (t + step * .5);
        if (any(p < 0) || any(p >= pc.size)) break;
        float4 e = T2[pc.emit].SampleLevel(S_LINEAR, p / pc.size, mip);
        float through = e.a >= .99 ? 0 : pow(1 - e.a, step);
        // Festes strahlt von seiner Oberfläche ab, Leuchtendes in der Luft über seine Dicke
        float3 light = e.rgb * lerp(step / pc.per * 2.5, 1, e.a);
        o.rgb += o.a * light;
        o.a *= through;
        if (o.a < .01) break;
    }
    return o;
}
/// Eine Stufe: Jede Richtung hat ihr eigenes kleines Bild
[shader("compute")] [numthreads(8, 8, 1)]
void cascade(uint3 id: SV_DispatchThreadID) {
    uint n = pc.level, side = 2u << n, dirs = side * side;
    uint2 grid = uint2(ceil(pc.size / (1u << n)));
    uint2 tile = id.xy / grid, probe = id.xy % grid;
    if (any(tile >= side)) return;
    uint d = tile.y * side + tile.x;
    float2 at = (probe + .5) * (1u << n), dir = way(d, dirs);
    float a = BASE * (exp2(2.0 * n) - 1) / 3, b = BASE * (exp2(2.0 * n + 2) - 1) / 3;
    float4 o = march(at + dir * a, dir, b - a, n);
    float open = o.a;
    if (n < pc.last && o.a > .01) {
        // Vier feinere Richtungen der nächsten Stufe, zwischen ihren Stellen gemittelt
        uint side2 = side * 2;
        float2 grid2 = ceil(pc.size / (2u << n)), whole = grid2 * side2;
        float2 q = clamp(at / (2u << n), .5, grid2 - .5);
        float4 far = 0;
        for (uint i = 0; i < 4; i++) {
            uint e = d * 4 + i;
            float2 at = (float2(e % side2, e / side2) * grid2 + q) / float2(pc.dst_size);
            far += T2[pc.far].SampleLevel(S_LINEAR, at, 0);
        }
        o.rgb += o.a * far.rgb / 4;
        if (n < pc.near) open *= far.a / 4;
    }
    RW[pc.dst_rw][id.xy] = float4(o.rgb, open);
}

struct Sum {
    float4 l0, lx, ly;
};
Sum gather(float2 p) {
    float2 grid = ceil(pc.size);
    Sum s;
    s.l0 = s.lx = s.ly = 0;
    for (uint d = 0; d < 4; d++) {
        float2 dir = way(d, 4), q = clamp(p, .5, grid - .5);
        float4 c = T2[pc.far].SampleLevel(S_LINEAR, (float2(d & 1, d >> 1) * grid + q) / pc.dst_size, 0);
        // y zählt hier nach unten
        s.l0 += c / 4;
        s.lx += float4(c.rgb * dir.x, 0) / 4;
        s.ly -= float4(c.rgb * dir.y, 0) / 4;
    }
    return s;
}
bool is_hard(float2 p) { return T2[pc.f->mask].SampleLevel(S_LINEAR, p / pc.size + pc.f->slide, 0).x > .5; }

/// Licht je Stelle. In Festem gilt, was von draußen ein Stück weit hineinreicht
[shader("compute")] [numthreads(8, 8, 1)]
void collect(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    float2 p = id.xy + .5;
    Sum s;
    if (!is_hard(p)) {
        s = gather(p);
    } else {
        float n = 0, reach = max(pc.f->soak * pc.per, 1.5);
        s.l0 = s.lx = s.ly = 0;
        for (int i = 0; i < 20; i++) {
            float a = i * 2.399963, r = sqrt((i + .5) / 20);
            float2 q = p + float2(cos(a), sin(a)) * r * reach;
            if (is_hard(q)) continue;
            Sum t = gather(q);
            float w = 1 - r;
            s.l0 += t.l0 * w;
            s.lx += t.lx * w;
            s.ly += t.ly * w;
            n += 1;
        }
        // Die halbe Umgebung frei, wie direkt an einer Kante: volles Licht
        float k = 1 / 3.0;
        s.l0 *= k; s.lx *= k; s.ly *= k;
        s.l0.a = min(s.l0.a, 1);
    }
    RW[pc.out_rw.x][id.xy] = s.l0;
    RW[pc.out_rw.y][id.xy] = s.lx;
    RW[pc.out_rw.z][id.xy] = s.ly;
}

/// Zum Licht der Lampen dazu
struct V { float4 pos: SV_Position; [[vk::location(0)]] float2 uv: UV; };
[shader("vertex")]
V add_vs(uint vi: SV_VertexID) {
    float2 q = float2(vi == 1 ? 3 : -1, vi == 2 ? 3 : -1);
    V o;
    o.pos = float4(q, 0, 1);
    o.uv = q * .5 + .5;
    return o;
}
struct L {
    [[vk::location(0)]] float4 l0: SV_Target0;
    [[vk::location(1)]] float4 lx: SV_Target1;
    [[vk::location(2)]] float4 ly: SV_Target2;
};
[shader("fragment")]
L add_fs(V v) {
    L o;
    float2 uv = v.uv - pc.f->slide;
    float4 c = T2[pc.out_rw.x].SampleLevel(S_LINEAR, uv, 0);
    o.l0 = float4(c.rgb * PI, 0);
    // Wie offen es hier ist, steht im vierten Wert
    o.lx = float4(T2[pc.out_rw.y].SampleLevel(S_LINEAR, uv, 0).rgb * PI, c.a);
    o.ly = float4(T2[pc.out_rw.z].SampleLevel(S_LINEAR, uv, 0).rgb * PI, 0);
    return o;
}
