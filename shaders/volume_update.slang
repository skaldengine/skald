// Lichtfeld nachmessen: je Probe einige Strahlen in alle Richtungen, die am Ende den Lichtspeicher fragen.
#include "cache_light.slang"

struct Push {
    Frame* f;
    float4* store; // zwei je Probe: Licht und wie viel davon gilt, Richtung und Zahl der Messungen
    uint level, rays;
    int3 mid; // Mitte des Würfels in Zellen, jetzt und beim letzten Mal
    int3 mid_old;
    uint out_a, out_b;
    uint fresh; // 1 = alles neu, bei volume_show 2 = leeren
};
[[vk::push_constant]] Push pc;

int3 wrap(int3 i) { return ((i % VOL_SIZE) + VOL_SIZE) % VOL_SIZE; }

[shader("compute")] [numthreads(4, 4, 4)]
void volume_update(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    float size = f->indirect->vol[pc.level].w;
    int3 i = pc.mid - VOL_SIZE / 2 + int3(id), at = wrap(i);
    float3 p = (float3(i) + .5) * size + f->origin;
    uint s = seed_of(id.xy + id.z * 131, f->number, 11 + pc.level);
    bool fresh = pc.fresh != 0 || any(i < pc.mid_old - VOL_SIZE / 2) || any(i >= pc.mid_old + VOL_SIZE / 2);
    uint rays = fresh ? pc.rays * 3 : pc.rays;
    float3 sum = 0, to = 0;
    float in_rock = 0, turn = rnd(s);
    for (uint k = 0; k < rays; k++) {
        // Gleichmäßig über die Kugel, jedes Bild anders gedreht
        float z = 1 - 2 * (k + rnd(s)) / rays, a = 2 * PI * (k * .618034 + turn), r = sqrt(max(1 - z * z, 0));
        float3 d = float3(r * cos(a), z, r * sin(a));
        Hit h;
        float3 c = limit(bounce_from(f, p, d, s, h), f, 30);
        if (!h.sky && h.back) {
            in_rock++;
            continue;
        }
        if (any(!isfinite(c))) continue;
        c = max(c, 0);
        sum += c;
        to += d * lum(c);
    }
    float good = max(rays - in_rock, 1), l = lum(sum) / good;
    float sure = 1 - smoothstep(.2, .5, in_rock / rays);
    // Mit `sure` malgenommen: So mischt die Karte beim Lesen richtig
    float4 a = float4(sum / good, 1) * sure, b = float4(l > 0 ? to / good / l * sure : float3(0), 1);
    uint n = (at.z * VOL_SIZE.y + at.y) * VOL_SIZE.x + at.x;
    if (!fresh) {
        float4 a0 = pc.store[n * 2], b0 = pc.store[n * 2 + 1];
        float w = max(1 / (b0.a + 1), max(pc.level == 0 ? .10 : .20, f->indirect->fresh * .6));
        float la = lum(a.rgb), l0 = lum(a0.rgb), sum_l = lerp(l0, la, w);
        // Richtungen zählen nach ihrer Helligkeit
        b.rgb = sum_l > 0 ? lerp(b0.rgb * l0, b.rgb * la, w) / sum_l : b.rgb;
        a = lerp(a0, a, w);
        b.a = min(b0.a + 1, 64);
    }
    pc.store[n * 2] = a;
    pc.store[n * 2 + 1] = b;
}
/// Das Gemessene in die Bilder schreiben, aus denen alle lesen
[shader("compute")] [numthreads(4, 4, 4)]
void volume_show(uint3 id: SV_DispatchThreadID) {
    uint n = (id.z * VOL_SIZE.y + id.y) * VOL_SIZE.x + id.x;
    float4 a = 0, b = 0;
    if (pc.fresh != 2) {
        a = pc.store[n * 2];
        b = float4(pc.store[n * 2 + 1].rgb, 1);
    }
    RW3[pc.out_a][id] = a;
    RW3[pc.out_b][id] = b;
}
