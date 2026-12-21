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
    V o = quad(f, a.pos, a.vel, a.size, Q[vi % 6], a.kind == 1 || a.kind == 3 ? .022 : 0);
    o.color = a.color; if (a.kind == 0 || a.kind == 2) o.color.rgb *= light_at(f, a.pos); o.k = float2(a.kind, frac(a.size * 977 + float(vi / 6) * .377)); return o;
}
[shader("fragment")]
float4 fs(V v): SV_Target {
    Frame* f = pc.f; float r = length(v.uv); if (r > 1) discard;
    float z = T2[pc.depth].Load(int3(v.pos.xy, 0)).x; float sd = z <= 0 ? 1e4 : f->near / z; float a;
    if (v.k.x == 0 && v.k.y > 0) { a = smoothstep(1, .1, r) * (.35 + .9 * fbm3(float3(v.uv * 1.7 + v.k.y * 40, f->time * .5), 3)); a *= saturate((sd - v.w) * 5); }
    else { a = smoothstep(1, .35, r); if (sd < v.w) discard; }
    a = saturate(a * v.color.a); bool add = v.k.x == 1 || v.k.x == 3; if (add) a = pow(a, 1.5);
    return float4(v.color.rgb * a, add ? 0 : a);
}

