// Gemeinsame Basis aller Shader. Aufbau muss zu crates/skald-render/src/gpu_types.rs passen.
#ifndef SKALD_COMMON
#define SKALD_COMMON

[[vk::binding(0, 0)]] Texture2D<float4> T2[];
[[vk::binding(0, 0)]] Texture3D<float4> T3[];
[[vk::binding(0, 0)]] Texture2D<uint> TU[];
[[vk::binding(1, 0)]] RWTexture2D<float4> RW[];
[[vk::binding(1, 0)]] RWTexture3D<float4> RW3[];
[[vk::binding(2, 0)]] SamplerState SMP[];
[[vk::binding(3, 0)]] RaytracingAccelerationStructure TLAS[];

#define S_ANISO SMP[0]
#define S_LINEAR SMP[1]
#define S_POINT SMP[2]
#define S_MIN SMP[3]
#define S_REPEAT SMP[4]

static const float PI = 3.14159265;
static const uint NONE = 0xffffffff;

struct Vertex { float3 pos; uint normal; uint tangent; float2 uv; uint color; };
struct Cluster { float4 sphere; uint cone; uint vert_off; uint tri_off; uint counts; float4 lod_sphere; float4 parent_sphere; float lod_error; float parent_error; };
/// Zusammenfassung von 64 Clustern, damit weit entfernte Objekte fast nichts kosten.
struct Chunk { float4 sphere; float min_error; float max_parent; uint first; uint count; };
struct SkinnedVertex { float3 pos; uint normal; float3 prev; uint tangent; };

struct Mesh {
    Vertex* verts;
    Cluster* clusters;
    uint* cverts;
    uint* ctris;
    uint* rt_idx;
    uint* rt_mat;
    uint* materials;
    Chunk* chunks;
    float4 sphere;
    uint cluster_count;
    uint chunk_count;
    float rt_error;
    uint pad;
};

struct Instance {
    float4 m0, m1, m2;   // Objekt → Welt, zeilenweise
    float4 p0, p1, p2;   // dasselbe im letzten Frame
    SkinnedVertex* skinned;
    uint mesh;
    uint flags;
    float scale;
    float snow;          // automatische Schneeauflage 0..1
    float glow;          // Runen, Glut
    float variation;
    float4 tint;
    float lod_bias;
    float dissolve;
    uint* materials;     // eigene Farben statt der Tabelle des Netzes, meist die des Netzes
    float4 origin;       // Figuren: Standort und Größe
    uint rt_first;       // erstes Dreieck des benutzten Raytracing-Netzes
    float lod_error;     // Figuren: erlaubter Fehler für alle Cluster gemeinsam, passend zu den verformten Ecken
    uint2 pad;
};
static const uint I_TERRAIN = 1;
static const uint I_NO_SHADOW = 2;
static const uint I_WIND = 4;
static const uint I_CUT = 8;    // hat ausgeschnittenes Material
static const uint I_HOLES = 16; // alles daran kann Löcher bekommen

struct Layer { uint base, norm, orm; float tile; float4 tint; float rough; float metal; float bump; float pom; };
struct Material {
    Layer a, b;
    Layer c;             // nur Gelände: Fels an Steilhängen, tile 0 = keiner
    float3 emissive;
    uint flags;
    float3 mean;         // mittlere Farbe für Raytracing
    float mean_rough;
    float mean_metal;
    float sss;
    float folds;         // Knitterfalten im Stoff
    float sparkle;
    float blend_sharp;
    float snow_scale;
    float glow_mask;
    float wear;          // Schmutz, Wasserläufe, abgeriebene Kanten
    float moss;          // Moos und Flechten
};
static const uint M_UV_A = 1;
static const uint M_UV_B = 2;
static const uint M_LAYER_B = 4;
static const uint M_TWO_SIDED = 8;
static const uint M_TERRAIN = 16;
static const uint M_RUNES = 32;
static const uint M_GEM = 64;
static const uint M_NO_SNOW = 128;
static const uint M_CLOTH = 256;
static const uint M_EMBER = 512;
static const uint M_GRAIN = 1024;
static const uint M_MOUNTAIN = 2048;
static const uint M_CUT = 4096;        // Blatt: Deckkraft statt Höhe im Alphakanal, Licht scheint durch
static const float LEAF = .45;         // Kennung im vierten Materialkanal

struct Light { float3 pos; float radius; float3 color; float range; float3 dir; float cone; };

/// Feuer als Volumen: Farbe wird mit der Flammenfarbe gemischt, heat = 0 ist aus
struct Fire { float3 pos; float scale; float3 tint; float heat; };
/// Dunst: Ellipsoid, das den Volumennebel verdichtet. rise = Auftrieb der Schwaden
/// Was Pflanzen beiseite drückt (gust = 0) oder mit seinem Luftzug zaust (gust > 0)
struct Tread { float3 pos; float radius; float3 vel; float gust; };
struct Mist { float3 pos; float density; float3 size; float rise; };

/// Wasserfall: Mitte der Kante, Mitte des Aufschlags, Fallrichtung in der Ebene
struct Fall { float3 top; float width; float3 base; float speed; float2 dir; float2 pad; };

struct Frame {
    Instance* instances;
    Mesh* meshes;
    Material* materials;
    Light* lights;
    float4x4 vp;          // mit Jitter
    float4x4 vp_clean;
    float4x4 vp_prev;
    float4x4 inv_vp;      // mit Jitter
    float4x4 inv_vp_prev;
    float4x4 view;
    float4 frustum[5];
    float3 cam; float time;
    float3 cam_prev; uint number;
    float2 res; float2 res_inv;
    float2 out_res; float2 jitter;
    float3 sun_dir; float sun_radius;
    float3 sun_color; float exposure;
    float3 fog_color; float fog_density;
    float3 sky_zenith; float sky_intensity;
    float3 sky_horizon; float aurora;
    Fire* fires; uint fires_n; float see_through;
    float2 trail_center; float trail_size; float trail_depth;
    float near; float lod_px; float wind; float mip_bias;
    uint light_count; uint instance_count; uint blue_noise; uint trail_tex;
    uint snow_base; uint snow_norm; uint snow_orm; uint sky_tex;
    uint fog_tex; uint fire_first; uint fire_count; uint reset;
    float fog_height; float cloud; float dt; uint debug;
    float3 grade_lift; float saturation;
    float focus; float aperture; float vignette; float fade;
    float3 ambient; float snowfall;
    uint packed_base; uint packed_norm; uint packed_orm; uint moon;
    float contrast; uint sky_img; float sky_turn; uint water_map;
    float4 water_area;    // Ecke x, z, 1/Kante, Schwappen der Uferlinie
    Mist* mists; uint mists_n; float fog_far;
    uint moss_base; uint moss_norm; uint moss_orm; uint falls_n;
    Fall* falls;
    Tread* treads; uint treads_n; uint pad_t;
};

// ---------------------------------------------------------------- Mathe
float sq(float x) { return x * x; }
float lum(float3 c) { return dot(c, float3(.2126, .7152, .0722)); }
float2 oct_enc(float3 n) {
    n /= abs(n.x) + abs(n.y) + abs(n.z);
    return n.z >= 0 ? n.xy : (1 - abs(n.yx)) * select(n.xy >= 0, float2(1), float2(-1));
}
float3 oct_dec(float2 e) {
    float3 n = float3(e, 1 - abs(e.x) - abs(e.y));
    float t = saturate(-n.z);
    n.xy += select(n.xy >= 0, float2(-t), float2(t));
    return normalize(n);
}
float3 unpack_n(uint p) { return oct_dec(float2(p & 0xffff, p >> 16) / 65535.0 * 2 - 1); }
uint pack_n(float3 n) { uint2 e = uint2(round((oct_enc(n) * .5 + .5) * 65535.0)); return e.x | e.y << 16; }
float4 unpack_u8(uint c) { return float4(c & 255, c >> 8 & 255, c >> 16 & 255, c >> 24) / 255.0; }
float3 xform(float4 a, float4 b, float4 c, float3 p) { float4 q = float4(p, 1); return float3(dot(a, q), dot(b, q), dot(c, q)); }
float3 xform_n(float4 a, float4 b, float4 c, float3 n) {
    // Kofaktormatrix: richtig auch bei ungleichmäßiger Skalierung
    float3 r0 = cross(b.xyz, c.xyz), r1 = cross(c.xyz, a.xyz), r2 = cross(a.xyz, b.xyz);
    return normalize(float3(dot(r0, n), dot(r1, n), dot(r2, n)));
}
void basis(float3 n, out float3 t, out float3 b) {
    float s = n.z >= 0 ? 1.0 : -1.0, a = -1 / (s + n.z), c = n.x * n.y * a;
    t = float3(1 + s * n.x * n.x * a, s * c, -s * n.x);
    b = float3(c, s + n.y * n.y * a, -n.y);
}
float remap01(float a, float b, float x) { return saturate((x - a) / (b - a)); }

// ---------------------------------------------------------------- Zufall
uint pcg(uint v) { uint s = v * 747796405u + 2891336453u; uint w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u; return (w >> 22u) ^ w; }
uint seed_of(uint2 p, uint f, uint k) { return pcg(p.x + pcg(p.y + pcg(f * 16 + k))); }
float rnd(inout uint s) { s = pcg(s); return float(s >> 8) / 16777216.0; }
/// Blaues Rauschen, über die Zeit mit dem goldenen Schnitt verschoben
float2 blue2(Frame* f, uint2 p, uint k) {
    float2 b = T2[f->blue_noise].Load(int3((p + uint2(k * 37, k * 73)) & 127, 0)).xy;
    return frac(b + float2(0.7548776662, 0.5698402910) * float(f->number & 255));
}
float hash1(float n) { return frac(sin(n) * 43758.5453); }
float hash31(float3 p) { p = frac(p * .1031); p += dot(p, p.zyx + 31.32); return frac((p.x + p.y) * p.z); }
/// Weiches Rauschen aus einem 64³-Würfel (Bild 0, siehe Renderer::new): ein Zugriff statt acht Hashwerten.
/// Rauschen bestimmt fast jede Oberfläche, deshalb ist das die billigste Millisekunde im Bild.
float vnoise(float3 p) { float3 i = floor(p), f = p - i; f = f * f * (3 - 2 * f); return T3[0].SampleLevel(S_REPEAT, (i + f + .5) / 64, 0).x; }
float fbm3(float3 p, int o) { float s = 0, a = .5; for (int i = 0; i < o; i++) { s += a * vnoise(p); p = p * 2.03 + 17.1; a *= .5; } return s; }

// ---------------------------------------------------------------- Kamera
float3 world_of(Frame* f, float2 uv, float z) { float4 p = mul(f->inv_vp, float4(uv * 2 - 1, max(z, 1e-7), 1)); return p.xyz / p.w; }
float3 ray_dir(Frame* f, float2 uv) { float4 p = mul(f->inv_vp, float4(uv * 2 - 1, 1e-3, 1)); return normalize(p.xyz / p.w - f->cam); }

// ---------------------------------------------------------------- Licht
float3 cosine_dir(float3 n, float2 u) {
    float3 t, b; basis(n, t, b); float r = sqrt(u.x), a = 2 * PI * u.y;
    return normalize(t * r * cos(a) + b * r * sin(a) + n * sqrt(max(0, 1 - u.x)));
}
float d_ggx(float nh, float a) { float a2 = a * a, d = nh * nh * (a2 - 1) + 1; return a2 / max(PI * d * d, 1e-9); }
float v_smith(float nv, float nl, float a) { float a2 = a * a; return .5 / max(nl * sqrt(nv * nv * (1 - a2) + a2) + nv * sqrt(nl * nl * (1 - a2) + a2), 1e-6); }
float3 f_schlick(float3 f0, float c) { float k = pow(saturate(1 - c), 5); return f0 + (max(f0, float3(.9)) - f0) * k * saturate(50 * f0.g); }
/// Integrierte Spiegelung (Karis, Mobile-Näherung)
float3 env_brdf(float3 f0, float rough, float nv) {
    float4 r = rough * float4(-1, -.0275, -.572, .022) + float4(1, .0425, 1.04, -.04);
    float a = min(r.x * r.x, exp2(-9.28 * nv)) * r.x + r.y;
    float2 ab = float2(-1.04, 1.04) * a + r.zw;
    return f0 * ab.x + ab.y * saturate(50 * f0.g);
}
/// Sichtbare Normalen für Spiegelstrahlen (Heitz)
float3 sample_vndf(float3 v, float a, float2 u) {
    float3 vh = normalize(float3(a * v.xy, v.z)); float l = dot(vh.xy, vh.xy);
    float3 t1 = l > 0 ? float3(-vh.y, vh.x, 0) / sqrt(l) : float3(1, 0, 0), t2 = cross(vh, t1);
    float r = sqrt(u.x), phi = 2 * PI * u.y, x = r * cos(phi), y = r * sin(phi), s = .5 * (1 + vh.z);
    y = (1 - s) * sqrt(max(0, 1 - x * x)) + s * y;
    float3 n = x * t1 + y * t2 + sqrt(max(0, 1 - x * x - y * y)) * vh;
    return normalize(float3(a * n.xy, max(0, n.z)));
}

// ---------------------------------------------------------------- Himmel: Dämmerung, Wolken, Nordlicht, Sterne
/// Himmel aus der Karte (Zylinderprojektion), mip = Unschärfe
float3 sky_map(Frame* f, float3 d, float mip) {
    float2 uv = float2(atan2(d.z, d.x) / (2 * PI) + .5, saturate(acos(clamp(d.y, -1, 1)) / PI));
    return T2[f->sky_tex].SampleLevel(S_REPEAT, uv, mip).rgb;
}
/// Fotografierter Himmel
float3 sky_photo(Frame* f, float3 d, float mip) {
    float2 uv = float2(atan2(d.z, d.x) / (2 * PI) + .5 + f->sky_turn, clamp(acos(clamp(d.y, -1, 1)) / PI, .0005, .9995));
    return T2[f->sky_img].SampleLevel(S_REPEAT, uv, mip).rgb * f->sky_intensity;
}
float3 sky_base(Frame* f, float3 d) {
    if (f->sky_img != NONE) return sky_map(f, d, 3.5);
    float h = saturate(d.y), g = pow(1 - h, 4.5);
    float3 c = lerp(f->sky_zenith, f->sky_horizon, g);
    float s = saturate(dot(d, f->sun_dir) * .5 + .5);
    c += f->sun_color * (.012 * pow(s, 8) + .035 * pow(s, 64)) * (1 - f->moon * .8);
    return c * f->sky_intensity;
}
float3 sky_full(Frame* f, float3 d, bool stars) {
    if (f->sky_img != NONE) { // Das Foto schneidet die Sonne ab: Scheibe und Hof kommen aus ihrer wahren Helligkeit dazu
        float3 c = sky_photo(f, d, stars ? 0 : 2); float s = saturate(dot(d, f->sun_dir));
        return stars && f->moon < .5 ? c + f->sun_color * (6 * smoothstep(.99994, .99998, s) + .50 * pow(s, 6000) + .11 * pow(s, 700) + .030 * pow(s, 60)) : c;
    }
    float3 c = sky_base(f, d);
    if (d.y > .01) {
        float2 p = d.xz / (d.y + .12);
        float t = f->time;
        // Nordlicht: mehrere gestaffelte Vorhänge
        if (f->aurora > 0) {
            float3 au = 0;
            [unroll] for (int i = 0; i < 10; i++) {
                float hh = 1.1 + i * .11; float2 q = d.xz / (d.y + .10) * hh * .55;
                float w = fbm3(float3(q * .8, t * .025), 3) * 2.2;
                float b = abs(sin(q.x * 1.35 + w * 2.6 + q.y * .45 + t * .02));
                float cur = pow(saturate(1 - b * 1.9), 3) * (.35 + .65 * vnoise(float3(q * 7 + w * 3, t * .22)));
                au += cur * lerp(float3(.05, 1.0, .48), float3(.42, .16, .95), saturate(i / 9.0)) * exp(-i * .16);
            }
            c += au * f->aurora * .19 * smoothstep(.03, .30, d.y) * smoothstep(1.0, .55, d.y);
        }
        float n = fbm3(float3(p * 1.1 + t * .006, t * .004), 5);
        float cl = smoothstep(1 - f->cloud, 1.25 - f->cloud, n + .28) * smoothstep(.0, .16, d.y);
        float night = smoothstep(.09, .03, lum(f->sky_zenith));
        if (stars && night > 0) {
            float3 q = d * 210; float3 i = floor(q); float r = hash31(i);
            float s = r > .9965 ? smoothstep(.42, .0, length(frac(q) - .5)) * (.35 + .65 * sin(t * (2 + 5 * r) + r * 900)) : 0;
            c += max(s, 0) * (1 - cl) * float3(.75, .85, 1) * f->sky_intensity * smoothstep(.02, .25, d.y) * 1.1 * night;
        }
        float lit = saturate(n - fbm3(float3((p + f->sun_dir.xz * .16) * 1.1 + t * .006, t * .004), 3) + .28);
        float3 cc = lerp(f->sky_zenith * .55 + f->sky_horizon * .30, f->sky_horizon * .9 + f->sun_color * .055 * (1 - f->moon * .7), lit) * f->sky_intensity;
        c = lerp(c, cc, cl * .85);
    }
    if (d.y < 0) c = lerp(c, f->sky_horizon * f->sky_intensity * .35, saturate(-d.y * 4));
    return c;
}

// ---------------------------------------------------------------- Strahlen
/// Trifft der Strahl ein Blatt oder die Luft daneben?
bool solid_at(Frame* f, uint id, uint prim, float2 bc) {
    Instance* i = f->instances + id; Mesh* m = f->meshes + i->mesh; uint pr = prim + i->rt_first;
    Material* mt = f->materials + i->materials[m->rt_mat[pr]];
    if ((mt->flags & M_CUT) == 0) return true;
    float2 uv = m->verts[m->rt_idx[pr * 3]].uv * (1 - bc.x - bc.y) + m->verts[m->rt_idx[pr * 3 + 1]].uv * bc.x + m->verts[m->rt_idx[pr * 3 + 2]].uv * bc.y;
    return T2[NonUniformResourceIndex(mt->a.base)].SampleLevel(S_REPEAT, uv * mt->a.tile, 2).a > .5;
}
#define WALK(q, f) while (q.Proceed()) { if (q.CandidateType() == CANDIDATE_NON_OPAQUE_TRIANGLE && solid_at(f, q.CandidateInstanceID(), q.CandidatePrimitiveIndex(), q.CandidateTriangleBarycentrics())) q.CommitNonOpaqueTriangleHit(); }
bool shadowed(Frame* f, float3 o, float3 d, float tmin, float tmax, uint mask) {
    RayQuery<RAY_FLAG_ACCEPT_FIRST_HIT_AND_END_SEARCH | RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
    RayDesc r; r.Origin = o; r.Direction = d; r.TMin = tmin; r.TMax = tmax;
    q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, mask, r); WALK(q, f)
    return q.CommittedStatus() != COMMITTED_NOTHING;
}

// ---------------------------------------------------------------- Wasserstand
/// Höhe des nächsten Wasserspiegels, weit unten wo keiner ist
float water_at(Frame* f, float2 xz) {
    float2 uv = (xz - f->water_area.xy) * f->water_area.z;
    if (f->water_map == NONE || any(uv < .002) || any(uv > .998)) return -1e4;
    return T2[f->water_map].SampleLevel(S_LINEAR, uv, 0).x;
}

// ---------------------------------------------------------------- Schneespuren
/// x: Eindrücktiefe in Metern, y: verdichteter Schnee 0..1
float2 trail(Frame* f, float2 xz) {
    float2 uv = (xz - f->trail_center) / f->trail_size + .5;
    if (any(uv < .002) || any(uv > .998)) return 0;
    return T2[f->trail_tex].SampleLevel(S_LINEAR, uv, 0).xy * float2(f->trail_depth, 1);
}

float lin_depth(Frame* f, float z) { return f->near / max(z, 1e-7); }

#endif
