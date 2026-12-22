// Schneefall (berechnet sich allein aus der Zeit), Funken, Schneestaub, Atem.
#include "common.slang"
struct Particle { float3 pos; float size; float4 color; float3 vel; float kind; };
struct Push { Frame* f; Particle* p; uint depth; uint count; };
[[vk::push_constant]] Push pc;
struct V { float4 pos: SV_Position; [[vk::location(0)]] float2 uv: UV; [[vk::location(1)]] nointerpolation float4 color: COLOR; [[vk::location(2)]] nointerpolation float2 k: KIND; [[vk::location(3)]] float w: W; };
static const float2 Q[6] = { float2(-1, -1), float2(1, -1), float2(1, 1), float2(-1, -1), float2(1, 1), float2(-1, 1) };

float3 light_at(Frame* f, float3 p) {
    float3 c = f->ambient * .9 + f->sun_color * .10;
    for (uint k = 0; k < min(f->light_count, 6u); k++) { Light l = f->lights[k]; float d2 = dot(l.pos - p, l.pos - p); c += l.color * sq(saturate(1 - sq(d2 / (l.range * l.range)))) / (d2 + l.radius * l.radius + .2) * .22; }
    return c;
}
V quad(Frame* f, float3 p, float3 vel, float size, float2 q, float stretch) {
    float3 v = f->cam - p; float d = length(v); v /= d;
    float3 up = float3(f->view[1].xyz), rt = float3(f->view[0].xyz); float l = length(vel);
    if (stretch > 0 && l > .01) { float3 dir = vel / l; float3 s = cross(dir, v); if (dot(s, s) > 1e-5) { rt = normalize(s); up = dir * (1 + l * stretch / size); } }
    V o; o.pos = mul(f->vp, float4(p + (rt * q.x + up * q.y) * size, 1)); o.uv = q; o.w = o.pos.w; o.color = 1; o.k = 0; return o;
}
[shader("vertex")]
V flakes_vs(uint vi: SV_VertexID) {
    Frame* f = pc.f; uint n = vi / 6; uint s = pcg(n * 7919 + 13); float3 r = float3(rnd(s), rnd(s), rnd(s)); float sz = rnd(s), ph = rnd(s) * 6.28;
    float near = n % 5 == 0 ? .30 : 1; float3 box = float3(22, 11, 22) * near; float t = f->time;
    float3 p = r * box + float3(f->wind * .9 * t, -(.55 + .45 * sz) * t, f->wind * .4 * t); p.xz += .16 * float2(sin(t * 1.1 + ph), cos(t * .9 + ph * 1.7));
    p = f->cam + (frac((p - f->cam) / box) - .5) * box;
    float d = length(p - f->cam); float size = lerp(.0022, .0062, sz * sz); float px = size * f->lod_px / d * 2; float fade = saturate(px / 1.1); size *= max(1, 1.1 / max(px, .01));
    V o = quad(f, p, float3(f->wind * .9, -.8, f->wind * .4), size, Q[vi % 6], .006);
    fade *= smoothstep(.0, .5, d - .25) * smoothstep(box.x * .5, box.x * .36, d) * f->snowfall;
    if (hash1(float(n) * .37) > f->snowfall) fade = 0;
    o.color = float4(light_at(f, p) * .85, fade * .85); o.k = float2(0, 0); return o;
}
[shader("vertex")]
V particles_vs(uint vi: SV_VertexID) {
    Frame* f = pc.f; Particle a = pc.p[vi / 6];
    float2 eck = Q[vi % 6]; if (a.kind == 4) eck = float2(eck.x * .8, eck.y * 1.5 + .8);
    V o = quad(f, a.pos, a.vel, a.size, eck, a.kind == 1 || a.kind == 3 ? .022 : a.kind == 5 ? .012 : 0);
    o.color = a.color; if (a.kind == 0 || a.kind == 2 || a.kind == 5) o.color.rgb *= light_at(f, a.pos); o.uv = Q[vi % 6]; o.k = float2(a.kind, frac(a.size * 977 + float(vi / 6) * .377)); return o;
}
/// Leuchtende Bänder: Klingenspur, Blitz, Druckring, Warnkreis
struct Band { float3 pos; float kind; float4 color; float2 uv; float seed; float pad; };
struct B { float4 pos: SV_Position; [[vk::location(0)]] float2 uv: UV; [[vk::location(1)]] float4 color: COLOR; [[vk::location(2)]] nointerpolation float kind: KIND; [[vk::location(3)]] float w: W; [[vk::location(4)]] float seed: SEED; };
[shader("vertex")]
B ribbons_vs(uint vi: SV_VertexID) { Band a = ((Band*)pc.p)[vi]; B o; o.pos = mul(pc.f->vp, float4(a.pos, 1)); o.uv = a.uv; o.color = a.color; o.kind = a.kind; o.w = o.pos.w; o.seed = a.seed; return o; }
[shader("fragment")]
float4 ribbons_fs(B v): SV_Target {
    Frame* f = pc.f; float z = T2[pc.depth].Load(int3(v.pos.xy, 0)).x; float sd = z <= 0 ? 1e4 : f->near / z, a = 0, x = v.uv.x, y = v.uv.y, t = f->time; float3 c = v.color.rgb;
    if (v.kind < .5) {
        // Klinge: außen scharf und heiß, nach innen und mit dem Alter zerfasert
        float n = fbm3(float3(v.seed * 2.2, y * 3.4 - t * 1.4, t * 1.8), 4), kante = pow(y, 2.2); float rest = kante * 1.25 + n * .9 - .62 - x * 1.25; a = smoothstep(0, .45, rest) * (1 - x) * smoothstep(1, .985, y);
        float heiss = smoothstep(.80, .97, y) * pow(1 - x, 4); c = lerp(c, lum(c) * 1.6 + c, heiss); a = max(a, heiss * smoothstep(1, .985, y)); a *= saturate((sd - v.w) * 6 + .3);
    } else if (v.kind < 1.5) {
        float k = abs(y); float kern = smoothstep(.20, .10, k), schein = exp(-k * k * 9) * .16; a = kern + schein; c = lerp(c, lum(c).xxx * 1.4 + c * .6, kern); a *= smoothstep(1, .7, k) + kern; if (sd < v.w - .05) discard;
    } else if (v.kind < 2.5) {
        float n = fbm3(float3(v.seed * .9, y * 1.6 + x * 3, t * 1.5), 3); a = pow(y, 3.0) * smoothstep(.15, .75, n + y * .35) + .25 * smoothstep(.90, .99, y); a *= saturate((sd - v.w + .25) * 5);
    } else if (v.kind < 3.5) {
        // Warnkreis: fester Rand, die Füllung wächst bis zum Einschlag
        float n = vnoise(float3(cos(v.seed) * y * 5, sin(v.seed) * y * 5, t * 1.2)); float rand = smoothstep(.93, .97, y) * smoothstep(1, .985, y), front = smoothstep(.10, 0, abs(y - x)) * step(y, x + .1); a = rand * .9 + front * .55 + step(y, x) * (.07 + .16 * n * n) + .03; a *= saturate((sd - v.w + .25) * 5);
    } else { float n = fbm3(float3(v.seed * 1.1, y * 2.2 - t * 3, t), 3); a = pow(1 - y, 4.5) * smoothstep(.25, .8, n + .3 * (1 - y)) * .8; a *= saturate((sd - v.w) * 4 + .2); }
    // Bodenringe blenden dicht vor der Kamera aus, sonst schneidet die nahe Ebene eine gerade Kante hinein
    if (v.kind > 1.5) a *= smoothstep(.6, 3.2, v.w);
    a = saturate(a) * v.color.a; return float4(c * a, 0);
}
[shader("fragment")]
float4 fs(V v): SV_Target {
    Frame* f = pc.f; float r = length(v.uv); if (r > 1) discard;
    float z = T2[pc.depth].Load(int3(v.pos.xy, 0)).x; float sd = z <= 0 ? 1e4 : f->near / z; float a;
    if (v.k.x == 0 && v.k.y > 0) {
        // Schwade: der Rand franst aus, innen Knäuel statt einer glatten Kugel
        float n = fbm3(float3(v.uv * 1.7 + v.k.y * 40, f->time * .5), 4), g = fbm3(float3(v.uv * .9 - v.k.y * 23, f->time * .3 + 7), 3);
        a = smoothstep(1, .12, r + 1.1 * (g - .5)) * smoothstep(1, .72, r) * smoothstep(.12, .8, n + .32 * (1 - r)) * 1.35; a *= saturate((sd - v.w) * 5) * smoothstep(.3, 1.6, v.w); }
    else if (v.k.x == 4) {
        // Flamme: Zungen, die nach oben schmaler werden und von oben her aufreißen
        float2 u = v.uv; float h = u.y * .5 + .5, s0 = v.k.y * 40; u.x += (vnoise(float3(s0, h * 1.8 - f->time * 2.6, 3)) - .5) * .9 * h;
        float n = fbm3(float3(u.x * 1.9 + s0, h * 1.7 - f->time * 2.4, f->time * .7 + s0), 4), form = abs(u.x) * lerp(1.25, 3.2, h) + sq(max(h - .1, 0)) * .85 + smoothstep(.16, 0, h) * .8;
        float hitze = saturate(n * 1.55 + .42 - form - (1 - v.color.a) * .7); a = smoothstep(.02, .42, hitze) * saturate((sd - v.w) * 4 + .15) * smoothstep(.8, 2.8, v.w);
        float3 c = v.color.rgb * (.10 + 1.25 * hitze * hitze); c = lerp(c, lum(c) * .9 + c * .6, smoothstep(.55, .95, hitze) * .6); return float4(c * a, a * .25);
    }
    else { a = smoothstep(1, .35, r); if (v.k.x == 5) a *= .7; if (sd < v.w) discard; }
    a = saturate(a * v.color.a); bool add = v.k.x == 1 || v.k.x == 3; if (add) a = pow(a, 1.5);
    return float4(v.color.rgb * a, add ? 0 : a);
}

