// Strömung um Hindernisse: ein 40-m-Fenster vor der Kamera, darin zweidimensionale, inkompressible Strömung mit Wassertiefe.
// Hindernisse findet ein Strahl je Zelle, deshalb wirken Felsen, Baumstämme und Figuren ohne jede Angabe in der Szene.
// Dazu Gischt: Tropfen und Schwaden, die dort entstehen, wo Wasser auf Stein trifft.
#include "common.slang"
struct Spray { float3 pos; float life; float3 vel; float size; float sun; float kind; float age; float seed; };
struct Push {
    Frame* f; Fall* falls; Spray* spray;
    float2 corner; float cell; float dt; float2 shift; uint falls_n; uint fresh;
    uint a, b, c, d; uint flow_map; uint n; float2 pad;
};
[[vk::push_constant]] Push pc;
static const int R = 512;
#define LOADT(t, q) T2[t].Load(int3(clamp(q, int2(0), int2(R - 1)), 0))
float2 at_cell(float2 p) { return (p + .5) * pc.cell + pc.corner; }
float4 lin(uint t, float2 p) { return T2[t].SampleLevel(S_LINEAR, (p + .5) / float(R), 0); }
/// Catmull-Rom: Wirbel überleben das Mitwandern länger als mit einfachem Mitteln
float4 cubic(uint t, float2 q) {
    float2 p = q + .5, c = floor(p - .5) + .5, f = p - c; float2 w0 = f * (-.5 + f * (1 - .5 * f)), w1 = 1 + f * f * (-2.5 + 1.5 * f), w2 = f * (.5 + f * (2 - 1.5 * f)), w3 = f * f * (-.5 + .5 * f), w = w1 + w2, o = w2 / w;
    float2 a = (c - 1) / R, b = (c + o) / R, d = (c + 2) / R;
    #define S(u, v) T2[t].SampleLevel(S_LINEAR, float2(u, v), 0)
    float4 r = S(b.x, a.y) * w.x * w0.y + S(a.x, b.y) * w0.x * w.y + S(b.x, b.y) * w.x * w.y + S(d.x, b.y) * w3.x * w.y + S(b.x, d.y) * w.x * w3.y;
    return r / (w.x * w0.y + w0.x * w.y + w.x * w.y + w3.x * w.y + w.x * w3.y);
}

/// Untergrund: Wassertiefe (0 = Fels oder Ufer), Zielströmung, Wasserspiegel. a: alt, b: neu
float ray_down(float3 o, float t, uint mask) {
    RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q; RayDesc r; r.Origin = o; r.Direction = float3(0, -1, 0); r.TMin = 0; r.TMax = t;
    q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, mask, r); WALK(q, pc.f) return q.CommittedStatus() == COMMITTED_NOTHING ? t : q.CommittedRayT();
}
/// Tiefe bis zum Grund, 0 im Stein. Was über dem Wasser hängt, zählt nicht: Eintritte und Austritte bis zum Spiegel werden gezählt
float bed(float3 w, float y) {
    float von = y + 2.6; int innen = 0;
    for (int k = 0; k < 6; k++) {
        RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q; RayDesc r; r.Origin = float3(w.x, von, w.z); r.Direction = float3(0, -1, 0); r.TMin = 0; r.TMax = von - y + 3.4;
        q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, 8, r); WALK(q, pc.f) if (q.CommittedStatus() == COMMITTED_NOTHING) return innen > 0 ? 0 : 3.4;
        float tief = y - (von - q.CommittedRayT()); if (tief > -.02) return innen > 0 ? 0 : max(tief, 0);
        innen = max(innen + (q.CommittedTriangleFrontFace() ? 1 : -1), 0); von = y - tief - .004;
    }
    return 0;
}
[shader("compute")] [numthreads(8, 8, 1)]
void ground(uint3 id: SV_DispatchThreadID) {
    int2 p = int2(id.xy), o = p + int2(round(pc.shift)); bool neu = pc.fresh != 0 || any(o < 0) || any(o >= R);
    // Je Bild ein Viertel der Zellen, der Rest wandert mit
    if (!neu && (((p.x & 1) + (p.y & 1) * 2) != int(pc.f->number & 3))) { RW[pc.b][p] = LOADT(pc.a, o); return; }
    float2 w = at_cell(float2(p)); float y = water_at(pc.f, w); if (y < -9000) { RW[pc.b][p] = float4(0, 0, 0, y); return; }
    float2 uv = (w - pc.f->water_area.xy) * pc.f->water_area.z; float2 v = T2[pc.flow_map].SampleLevel(S_LINEAR, uv, 0).xy;
    float t = bed(float3(w.x, 0, w.y), y), g = ray_down(float3(w.x, y + .3, w.y), 1.2, 16) - .3; t = min(t, g < .85 ? g : 9);
    RW[pc.b][p] = float4(t < .025 ? 0 : min(t, 1.6), v, y);
}
/// Mitwandern, Antrieb durch das Gefälle, Reibung am Grund, Wirbelverstärkung. a: Untergrund, b: Strömung alt, c: Druck alt, d: neu
[shader("compute")] [numthreads(8, 8, 1)]
void advect(uint3 id: SV_DispatchThreadID) {
    int2 p = int2(id.xy); float2 sh = round(pc.shift); float4 g = LOADT(pc.a, p); float2 ziel = g.yz; float dt = pc.dt;
    if (g.x <= 0) { RW[pc.d][p] = 0; return; }
    float2 o = float2(p) + sh; if (pc.fresh != 0 || any(o < 2) || any(o > R - 3)) { RW[pc.d][p] = float4(ziel, 0, 0); return; }
    float2 v0 = lin(pc.b, o).xy; float2 q = o - v0 * dt / pc.cell; q = o - lin(pc.b, (o + q) * .5).xy * dt / pc.cell; float4 s = cubic(pc.b, q); float4 l = lin(pc.b, q); float2 v = s.xy; float foam = max(l.z, 0);
    // Wirbel, die das Raster verschluckt, zurückgeben
    int2 c = int2(o);
    #define CURL(k) ((LOADT(pc.b, (k) + int2(1, 0)).y - LOADT(pc.b, (k) - int2(1, 0)).y - LOADT(pc.b, (k) + int2(0, 1)).x + LOADT(pc.b, (k) - int2(0, 1)).x) * .5 / pc.cell)
    float w = CURL(c); float2 gr = float2(abs(CURL(c + int2(1, 0))) - abs(CURL(c - int2(1, 0))), abs(CURL(c + int2(0, 1))) - abs(CURL(c - int2(0, 1)))); gr /= length(gr) + 1e-3; v += float2(gr.y, -gr.x) * w * .35 * pc.cell * dt * 8;
    v += (ziel - v) * (1 - exp(-dt / 2.4)); v *= 1 - saturate(dt * .10 / (g.x + .03));
    foam *= exp(-dt * .6);
    for (uint k = 0; k < pc.falls_n; k++) {
        // Aufschlag eines Wasserfalls: drückt das Becken nach allen Seiten weg
        Fall a = pc.falls[k]; float2 r = at_cell(float2(p)) - a.base.xz - a.dir * .6; float2 e = float2(dot(r, float2(-a.dir.y, a.dir.x)) / (a.width * .5 + .8), dot(r, a.dir) / 1.5); float h = exp(-dot(e, e) * 1.4);
        float puls = vnoise(float3(r * 1.3, pc.f->time * 2.3 + float(k) * 9)); v += (normalize(r + a.dir * 1.2 + 1e-3) * a.speed * .30 * (.4 + 1.2 * puls) - v) * saturate(h * dt * 6); foam += h * dt * 9 * puls;
    }
    float2 rand = min(o, R - 1 - o); float f = saturate(1 - min(rand.x, rand.y) / 14); v = lerp(v, ziel, f); v = clamp(v, -6, 6);
    RW[pc.d][p] = float4(select(isfinite(v), v, ziel), min(foam, 2), l.w);
}
/// Quellen des Drucks. a: Untergrund, b: Strömung, c: Druck alt, d: Druck neu (x: Druck, y: Quelle)
float face(float a, float b) { return a <= 0 || b <= 0 ? 0 : (a + b) * .5; }
[shader("compute")] [numthreads(8, 8, 1)]
void divergence(uint3 id: SV_DispatchThreadID) {
    int2 p = int2(id.xy); float h = LOADT(pc.a, p).x; if (h <= 0) { RW[pc.d][p] = 0; return; } float4 v = LOADT(pc.b, p);
    #define FL(o, k) (face(h, LOADT(pc.a, p + o).x) * (v.k + LOADT(pc.b, p + o).k) * .5)
    float q = FL(int2(1, 0), x) - FL(int2(-1, 0), x) + FL(int2(0, 1), y) - FL(int2(0, -1), y); int2 o = p + int2(round(pc.shift)); float old = pc.fresh != 0 || any(o < 0) || any(o >= R) ? 0 : LOADT(pc.c, o).x;
    RW[pc.d][p] = float4(old * .96, q * pc.cell, 0, 0);
}
/// Druck ausgleichen, an Hindernissen ohne Durchfluss. a: Untergrund, c: alt, d: neu
[shader("compute")] [numthreads(8, 8, 1)]
void relax(uint3 id: SV_DispatchThreadID) {
    int2 p = int2(id.xy); float h = LOADT(pc.a, p).x; if (h <= 0 || any(p < 1) || any(p > R - 2)) { RW[pc.d][p] = 0; return; } float2 c = LOADT(pc.c, p).xy; float s = 0, w = 0;
    #define NB(o) { float k = face(h, LOADT(pc.a, p + o).x); s += k * LOADT(pc.c, p + o).x; w += k; }
    NB(int2(1, 0)) NB(int2(-1, 0)) NB(int2(0, 1)) NB(int2(0, -1)) RW[pc.d][p] = float4(w > 0 ? lerp(c.x, (s - c.y) / w, 1.0) : 0, c.y, 0, 0);
}
/// Druck abziehen, Schaum und Wasserhöhe bestimmen. a: Untergrund, b: Strömung, c: Druck, d: Strömung neu. pad.x: Aufprall
[shader("compute")] [numthreads(8, 8, 1)]
void project_flow(uint3 id: SV_DispatchThreadID) {
    int2 p = int2(id.xy); float4 g = LOADT(pc.a, p), v = LOADT(pc.b, p); float q = LOADT(pc.c, p).x; uint aus = uint(pc.pad.x);
    if (g.x <= 0) { // Im Stein die Werte vom Rand fortsetzen, damit weiches Lesen dort nicht einbricht
        float e = 0, n = 0; for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) { int2 k = p + int2(x, y); if (LOADT(pc.a, k).x > 0) { e += LOADT(pc.b, k).w; n++; } } RW[pc.d][p] = float4(0, 0, 0, n > 0 ? e / n : 0); RW[aus][p] = 0; return;
    }
    #define PR(o) (LOADT(pc.a, p + o).x > 0 ? LOADT(pc.c, p + o).x : q)
    float2 gr = float2(PR(int2(1, 0)) - PR(int2(-1, 0)), PR(int2(0, 1)) - PR(int2(0, -1))) * .5 / pc.cell; float2 u = v.xy - gr;
    // Kein Fluss in den Stein hinein
    float4 nb = float4(LOADT(pc.a, p + int2(1, 0)).x, LOADT(pc.a, p - int2(1, 0)).x, LOADT(pc.a, p + int2(0, 1)).x, LOADT(pc.a, p - int2(0, 1)).x); bool4 zu = nb <= 0; float2 vor = u;
    if (zu.x) u.x = min(u.x, 0); if (zu.y) u.x = max(u.x, 0); if (zu.z) u.y = min(u.y, 0); if (zu.w) u.y = max(u.y, 0);
    float druck = clamp(q / pc.dt, -6, 6), hoch = clamp(druck / 9.81, -.16, .30), sp = length(g.yz) + .15; float eta = pc.fresh != 0 ? hoch : lerp(v.w, hoch, saturate(pc.dt * 7));
    float wir = abs(LOADT(pc.b, p + int2(1, 0)).y - LOADT(pc.b, p - int2(1, 0)).y - LOADT(pc.b, p + int2(0, 1)).x + LOADT(pc.b, p - int2(0, 1)).x) * .5 / pc.cell;
    float stoss = length(vor - u) + (any(zu) ? max(druck, 0) * .35 : 0), foam = v.z; stoss *= smoothstep(.25, 1.0, length(v.xy) + sp * .5);
    foam += pc.dt * (stoss * 4.5 + smoothstep(2, 7, wir) * 1.1 + smoothstep(.20, .05, g.x) * smoothstep(.7, 1.8, length(u)) * .5);
    RW[pc.d][p] = float4(u, min(foam, 2), eta); RW[aus][p] = float4(any(zu) ? min(stoss, .7) * smoothstep(.35, 1.1, stoss) : 0, 0, 0, 0);
}

// ---------------------------------------------------------------- Gischt
/// Tropfen fliegen als Wurf mit Luftwiderstand, Schwaden steigen und lösen sich auf. a: Aufprall mit Stufen, c: Untergrund
[shader("compute")] [numthreads(64, 1, 1)]
void spray_step(uint3 id: SV_DispatchThreadID) {
    if (id.x >= pc.n) return; Spray s = pc.spray[id.x]; float dt = pc.dt; uint r = pcg(id.x * 7919 + pcg(pc.f->number * 31 + uint(pc.pad.y)));
    if (pc.fresh == 1) s.life = 0;
    if (s.life > 0) {
        bool dunst = s.kind > .5; s.age += dt; s.life -= dt;
        if (dunst) { float3 wind = float3(.5, .0, .22) * pc.f->wind + (float3(vnoise(s.pos * .5 + pc.f->time * .3), vnoise(s.pos * .5 + 9), vnoise(s.pos * .5 + 17)) - .5) * 1.6; s.vel = lerp(s.vel, wind, saturate(dt * 1.1)); }
        else { s.vel.y -= 9.81 * dt; s.vel *= 1 - saturate(dt * length(s.vel) * .0009 / s.size); }
        s.pos += s.vel * dt; float y = water_at(pc.f, s.pos.xz); if (!dunst && y > -9000 && s.pos.y < y - .02) s.life = 0;
    }
    if (s.life <= 0) {
        s = {}; s.seed = rnd(r); bool dunst = id.x % 10 == 0; float3 n = 0; float kraft = 0;
        if (pc.falls_n > 0 && id.x % 4 != 1) {
            Fall a = pc.falls[min(uint(rnd(r) * pc.falls_n), pc.falls_n - 1)]; float d = length(a.base - pc.f->cam); float u = (rnd(r) + rnd(r) - 1) * .5, h = a.top.y - a.base.y; float3 seite = float3(-a.dir.y, 0, a.dir.x), vorn = float3(a.dir.x, 0, a.dir.y);
            if (d < 70 && rnd(r) < saturate(1.2 - d / 80) * (dunst ? saturate(a.width / 6) : 1)) {
                float t0 = rnd(r) < .55 ? 0 : rnd(r) * .7; float3 o = lerp(a.top, a.base, float3(pow(t0, .35), t0, pow(t0, .35))) + seite * u * a.width * 1.1 + vorn * (.1 + .5 * rnd(r)); o.y -= .25;
                // Fällt der Strahl auf Fels, spritzt es dort. Sonst unten im Becken
                float lang = o.y - a.base.y; float3 z = a.base + seite * u * a.width * 1.1 + vorn * (rnd(r) * 1.2 - .1); float3 dd = z - o; float dl = length(dd); dd /= max(dl, .01);
                RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q; RayDesc ry; ry.Origin = o; ry.Direction = dd; ry.TMin = .05; ry.TMax = dl; q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, 8, ry); WALK(q, pc.f)
                bool fels = q.CommittedStatus() != COMMITTED_NOTHING; float t = fels ? q.CommittedRayT() - .06 : dl; s.pos = o + dd * t; kraft = min(sqrt(2 * 9.8 * max(a.top.y - s.pos.y, .1)), 11); n = normalize(vorn * (.35 + .9 * rnd(r)) + seite * (rnd(r) - .5) * 2.4 + float3(0, fels ? .35 : .9, 0)); if (!fels) s.pos.y += .05;
                if (fels && s.pos.y > a.base.y + .4) dunst = dunst && rnd(r) < .4;
            }
        } else {
            // Steine im Fluss: Stelle über die Stufen des Aufprallbildes auswürfeln
            float ges = T2[pc.a].Load(int3(0, 0, 9)).x; int2 c = 0;
            if (rnd(r) < saturate(ges * 6e3 * dt)) {
                for (int m = 8; m >= 0; m--) { c *= 2; float4 w = float4(T2[pc.a].Load(int3(c, m)).x, T2[pc.a].Load(int3(c + int2(1, 0), m)).x, T2[pc.a].Load(int3(c + int2(0, 1), m)).x, T2[pc.a].Load(int3(c + int2(1, 1), m)).x); float z = rnd(r) * (w.x + w.y + w.z + w.w); if (z > w.x + w.y + w.z) c += int2(1, 1); else if (z > w.x + w.y) c += int2(0, 1); else if (z > w.x) c += int2(1, 0); }
                float st = T2[pc.a].Load(int3(c, 0)).x; float4 g = LOADT(pc.c, c); if (st > .02 && g.x > 0) { float2 xz = at_cell(float2(c) + float2(rnd(r), rnd(r)) - .5); s.pos = float3(xz.x, g.w + .03, xz.y); kraft = 1.3 + st * 2.4; float a = rnd(r) * 6.283; n = normalize(float3(cos(a) * .5 - g.y * .25, 1, sin(a) * .5 - g.z * .25)); dunst = false; }
            }
        }
        if (kraft > 0) {
            if (dunst) { s.kind = 1; float z = rnd(r); s.vel = n * kraft * (.10 + .55 * z * z) + float3(rnd(r) - .5, rnd(r) * .8, rnd(r) - .5) * 1.6; s.size = .14 + .42 * sq(rnd(r)); z = rnd(r); s.life = .7 + 3.2 * z * z; }
            else { float z = rnd(r); s.vel = n * kraft * (.18 + .42 * rnd(r)); s.size = lerp(.0035, .013, z * z * z); s.life = .5 + 1.4 * rnd(r); }
            s.age = 0;
        }
    }
    if (s.life > 0 && ((id.x + pc.f->number) % 4 == 0 || s.age <= dt)) s.sun = shadowed(pc.f, s.pos, pc.f->sun_dir, .05, 200, 1) ? 0 : 1;
    pc.spray[id.x] = s;
}

struct V { float4 pos: SV_Position; [[vk::location(0)]] float2 uv: UV; [[vk::location(1)]] nointerpolation float4 color: COLOR; [[vk::location(2)]] nointerpolation float2 k: KIND; [[vk::location(3)]] float w: W; };
static const float2 Q[6] = { float2(-1, -1), float2(1, -1), float2(1, 1), float2(-1, -1), float2(1, 1), float2(-1, 1) };
[shader("vertex")]
V spray_vs(uint vi: SV_VertexID) {
    Frame* f = pc.f; Spray s = pc.spray[vi / 6]; V o; o.pos = float4(0, 0, -1, 1); o.uv = 0; o.color = 0; o.k = 0; o.w = 1; if (s.life <= 0) return o;
    float2 q = Q[vi % 6]; float3 v = f->cam - s.pos; float d = length(v); v /= d; float3 up = float3(f->view[1].xyz), rt = float3(f->view[0].xyz); bool dunst = s.kind > .5; float a, size = s.size;
    float ph = pow(saturate(dot(-v, f->sun_dir)), 6);
    if (dunst) {
        size *= 1 + s.age * 1.9; float w = s.seed * 6.28 + s.age * (s.seed - .5); float2 c = float2(cos(w), sin(w)); q = float2(q.x * c.x - q.y * c.y, q.x * c.y + q.y * c.x); a = .055 * smoothstep(0, .25, s.age) * smoothstep(0, .9, s.life) / (1 + s.age * .7) * smoothstep(.4, 2, d);
        o.color.rgb = f->ambient * .95 + f->sun_color * s.sun * (.10 + .30 * ph);
    } else {
        float px = size * f->lod_px / d * 2; size *= min(1, 2.2 / px); px = min(px, 2.2); float l = length(s.vel); a = saturate(px / 1.0) * .85; size *= max(1, 1.0 / max(px, .01)); a *= smoothstep(.6, 2.2, d) * smoothstep(0, .1, s.life);
        float3 dir = s.vel / max(l, .01), sd = cross(dir, v); if (dot(sd, sd) > 1e-5) { rt = normalize(sd); up = dir * (1 + l * .006 / size); }
        o.color.rgb = f->ambient * 1.1 + f->sun_color * s.sun * (.14 + .30 * ph);
    }
    o.pos = mul(f->vp, float4(s.pos + (rt * q.x + up * q.y) * size, 1)); o.uv = Q[vi % 6]; o.w = o.pos.w; o.color.a = a; o.k = float2(s.kind, s.seed); return o;
}
[shader("fragment")]
float4 spray_fs(V v): SV_Target {
    Frame* f = pc.f; float r = length(v.uv); if (r > 1) discard; float z = T2[pc.a].Load(int3(v.pos.xy, 0)).x; float sd = z <= 0 ? 1e4 : f->near / z, a;
    if (v.k.x > .5) { float n = fbm3(float3(v.uv * 1.5 + v.k.y * 40, f->time * .35 + v.k.y * 9), 3); a = smoothstep(1, .15, r) * smoothstep(.22, .75, n + .28 * (1 - r)); a *= saturate((sd - v.w) * 2.2); }
    else { a = smoothstep(1, .25, r); if (sd < v.w) discard; }
    a = saturate(a * v.color.a); return float4(v.color.rgb * a, a);
}
