// Was alle Shader teilen: Bindungen und Speicherlayouts.
// Der Aufbau muss zu crates/skald-render/src/gpu_types.rs passen.
#pragma once
#include "lamp_types.slang"
#include "air_types.slang"
#include "contact_types.slang"
#include "plan_types.slang"
#include "face.slang"
#include "rubber_types.slang"
#include "indirect_types.slang"
#include "material_types.slang"
#include "mesh_types.slang"

[[vk::binding(0, 0)]] Texture2D<float4> T2[];
[[vk::binding(0, 0)]] Texture3D<float4> T3[];
[[vk::binding(0, 0)]] Texture2D<uint> TU[];
[[vk::binding(1, 0)]] WTexture2D<float4> RW[];
[[vk::binding(1, 0)]] WTexture3D<float4> RW3[];
[[vk::binding(2, 0)]] SamplerState SMP[];
[[vk::binding(3, 0)]] RaytracingAccelerationStructure TLAS[];

#define S_ANISO SMP[0]
#define S_LINEAR SMP[1]
#define S_POINT SMP[2]
#define S_MIN SMP[3]
#define S_REPEAT SMP[4]

static const uint NONE = 0xffffffff;

/// Kante einer Textur in Punkten. Feine Stufen können fehlen, deshalb steht die Größe nirgends fest
float tex_size(uint id) {
    uint w, h;
    T2[NonUniformResourceIndex(id)].GetDimensions(w, h);
    return float(max(w, h));
}
/// Stufe, in der die Textur etwa so viele Punkte breit ist
float tex_level(uint id, float px) { return max(0, log2(tex_size(id) / px)); }
#include "common_clear.slang"
#include "image_access.slang"

struct Instance {
    float4 m0, m1, m2; // Objekt → Welt, zeilenweise
    float4 p0, p1, p2; // dasselbe im letzten Frame
    SkinnedVertex* skinned;
    uint mesh;
    uint flags;
    float scale;
    float snow; // automatische Schneeauflage 0..1
    float glow; // Runen, Glut
    float variation;
    float4 tint;
    float lod_bias;
    float dissolve;
    uint* materials; // eigene Farben statt der Tabelle des Netzes, meist die des Netzes
    float4 origin; // Figuren: Standort und Größe
    uint rt_first; // Figuren: erstes Dreieck des benutzten Raytracing-Netzes. Sonst: so weit hinter seiner ersten Zeile
    // Figuren: erlaubter Fehler für alle Cluster gemeinsam, passend zu den verformten Ecken, am Anfang des Übergangs.
    // Der am Ende steht bei ihnen in lod_bias
    float lod_error;
    float2 wet; // siehe material_wet.slang: ganzer Teil Wasser * 255, Bruchteil Regen; Höhe in der Welt
    Face* face; // Figuren mit Gesicht
    Decal* decals; // haften daran, Orte im Modell. Anzahl ab Bit 16 von flags
    uint* rays; // alles andere: Teil des Strahlennetzes, zu dem dieser Eintrag gehört
    uint channels; // welche Lichtkanäle es beleuchten
    uint scars; // Schrammen je Seite: material_scars
    uint dirt; // Dreck (Wurzel der Farbe, Menge): material_dirt
    float lift; // Figuren: So weit (m) steht ihr Raytracing-Netz höchstens vom gezeichneten ab
    uint own; // Werte eigener Shader je Material: Zeile in Frame.own, 0 = die des Materials. Siehe own_api.slang
    float reach; // so weit verschiebt ein eigener Shader seine Ecken
};
static const uint I_TERRAIN = 1;
static const uint I_NO_SHADOW = 2;
static const uint I_WIND = 4;
static const uint I_CUT = 8; // hat ausgeschnittenes Material
static const uint I_HOLES = 16; // alles daran kann Löcher bekommen
static const uint I_LAND = 1u << 24; // Kachel einer Landschaft, siehe land_types.slang
static const uint I_LAMP = 32; // ist selbst eine Lampe: Sein Leuchten zählt schon als direktes Licht
static const uint I_UNSEEN = 1u << 25; // nur für Strahlen da
static const uint I_OWN = 1u << 27; // hat Material mit einem Shader des Spiels, siehe `owned` in geometry_resolve.slang
static const uint I_MOVED = 1u << 28; // der verschiebt Ecken

/// Feuer als Volumen: ein Kasten in der Welt, darin eine Aufnahme aus count Bildern
struct Fire {
    float3 lo;
    float heat;
    float3 size;
    float taper; // 1 = läuft oben spitz zu
    float3 tint; // [1, 1, 1] = echte Flamme
    float scale;
    uint first;
    uint count;
    uint gas; // 1 = Gas und Hitze, 0 = Hitze und Ruß
    float pace; // Bilder je Sekunde
    float rise; // so weit steigt das Heiße in einem Bild, in Teilen der Höhe
    float2 lean; // so weit bläst der Wind sie zur Seite, je Meter über `foot`
    float foot;
};
/// Was Pflanzen beiseite drückt (gust = 0) oder mit seinem Luftzug zaust (gust > 0)
struct Tread {
    float3 pos;
    float radius;
    float3 vel;
    float gust;
};
/// Dunst: Ellipsoid, das den Volumennebel verdichtet. rise = Auftrieb der Schwaden
struct Mist {
    float3 pos;
    float density;
    float3 x; // Achsen, durch die halbe Ausdehnung geteilt
    float rise;
    float3 y;
    uint kind;
    float3 z;
    float soft;
    float3 color;
    float clumps; // 0 = gleichmäßig, 1 = Schwaden
    float dust;
    uint3 pad;
};

/// Wasserfall: Mitte der Kante, Mitte des Aufschlags, Fallrichtung in der Ebene
struct Fall {
    float3 top;
    float width;
    float3 base;
    float speed;
    float2 dir;
    float2 pad;
};

// Zum Messen: `skald calm --without …`. Gegenstück: crates/skald-render/src/frame/trial.rs
static const uint T_LEAVES = 1; // Ränder von Blättern stehen still
static const uint T_FOAM = 4; // Wasser ohne Schaum
static const uint T_SPREAD = 8; // Sonne und Spiegelbild auf Wasser ohne Streuung
static const uint T_JUMP = 16; // Blätter und Halme wachsen nicht, sie verdoppeln sich auf einmal
static const uint T_SHINE = 64; // Glanz ohne Rücksicht darauf, wie gekrümmt die Fläche im Bildpunkt ist
// Was gespart wird, mit `skald perf savings` einzeln gemessen, siehe saves()
static const uint T_DENOISE_GROUP = 1u << 10; // die Kachel liest ihre Umgebung einmal gemeinsam
static const uint T_DENOISE_PAST = 1u << 11; // ein gefilterter Blick ins letzte Bild statt vier einzelner
static const uint T_DENOISE_SUN = 1u << 12; // Streuung der Sonne aus vier gefilterten Blicken statt neun
static const uint T_UPSCALE_GROUP = 1u << 13; // die Kachel liest das kleine Bild einmal gemeinsam
static const uint T_LIGHT_DARK = 1u << 8; // kein Strahl zur Sonne, wo nachts oder unter dichten Wolken nichts ankommt
static const uint T_LIGHT_SURE = 1u << 9; // wo Sonne oder Schatten ruhig liegt, fragt je Bild nur jeder zweite Punkt
static const uint T_FOG_REST = 1u << 14; // jede zweite Zelle setzt ein Bild lang mit Strahlen aus, wo ihr Verlauf taugt
static const uint T_CLOUD_NEAR = 1u << 16; // vor nahem Boden sucht niemand nach Wolken
static const uint T_COMPOSITE_LAMPS = 1u << 19; // erst die Kugel um eine leuchtende Lampe prüfen, dann ihre Form
static const uint T_WATER_UNSEEN = 1u << 17; // ohne Wasser im Blick weder Wellen noch Oberfläche (CPU)
// Ab Bit 32 steht das Bit in der zweiten Zahl, Frame.tests_b
static const uint2 T_TRACKS_MARKS = uint2(0, 1u << 0); // Spuren nur dort rechnen, wo sich etwas ändert (CPU)
static const uint2 T_MATERIALS_HIDDEN = uint2(0, 1u << 1); // eine Lage, die ganz unter der anderen liegt, liest niemand
static const uint2 T_MATERIALS_SIDE = uint2(0, 1u << 2); // die zweite Seite einer Projektion nur, wo man sie sieht
static const uint2 T_MATERIALS_DRY = uint2(0, 1u << 3); // kein Rauschen für Schnee und Nässe, wo keine hinkommt
static const uint2 T_GEOMETRY_LEAF = uint2(0, 1u << 4); // den Rand eines Blatts ohne Umweg über Ding und Cluster
static const uint2 T_MATERIALS_OWN = uint2(0, 1u << 6); // vom Ding mit eigenem Shader rechnet er nur seine Stellen
static const uint2 T_GEOMETRY_ORDER = uint2(0, 1u << 5); // Blätter von vorn nach hinten, siehe geometry_order.slang
// Was am Glas gespart wird
static const uint T_GLASS_HALF = 1u << 20; // jeden zweiten Punkt verfolgen, die anderen fragen ihre Nachbarn
static const uint T_GLASS_PACK = 1u << 21; // Punkte mit Glas rücken in der Kachel zusammen
static const uint T_GLASS_GRID = 1u << 22; // wo laut CPU kein Glas sein kann, sucht kein Strahl
static const uint T_GLASS_FIRST = 1u << 23; // die erste Fläche auf einer kurzen Strecke wiederfinden
static const uint T_GLASS_SCREEN = 1u << 24; // hinter dem letzten Körper das Tiefenbild fragen
static const uint T_GLASS_ROUGH = 1u << 25; // unscharfe Blicke enden im unscharfen Bild
static const uint T_GLASS_WEIGHT = 1u << 26; // aufhören, wo kaum noch etwas durchkommt
static const uint T_GLASS_DETAIL = 1u << 27; // Kratzer, Abdrücke und Aufkleber nur auf der vordersten Fläche
static const uint T_GLASS_COLOURS = 1u << 28; // Farben trennen sich erst am Austritt
static const uint T_GLASS_REST = 1u << 29; // Licht in Trübem wird seltener gefragt, wenn es sich beruhigt hat
static const uint T_GLASS_MIRROR = 1u << 30; // schwache Spiegelbilder ohne Glas zwischen Fläche und Gespiegeltem

struct Frame {
    Instance* instances;
    Mesh* meshes;
    Material* materials;
    Light* lights;
    float4x4 vp; // mit Jitter
    float4x4 vp_clean;
    float4x4 vp_prev;
    float4x4 inv_vp; // mit Jitter
    float4x4 inv_vp_prev;
    float4x4 view;
    float4 frustum[5];
    float3 cam;
    float time;
    float3 cam_prev;
    uint number;
    float2 res;
    float2 res_inv;
    float2 out_res;
    float2 jitter;
    float3 sun_dir;
    float sun_radius;
    float3 sun_color;
    float exposure;
    float3 fog_color;
    float fog_density;
    float3 sky_zenith;
    float sky_intensity;
    float3 sky_horizon;
    float aurora;
    Fire* fires;
    uint fires_n;
    float see_through;
    float2 trail_center;
    float trail_size; // 0 = noch keine Spuren
    uint trail_at; // Ecke der Karte in ihrem Bild: x, y << 16
    float near;
    float lod_px;
    float wind;
    float mip_bias;
    uint light_count;
    uint instance_count;
    uint blue_noise;
    uint trail_tex;
    uint snow_base;
    uint snow_norm;
    uint snow_orm;
    uint sky_tex;
    uint fog_tex;
    uint fire_first;
    uint fire_count;
    uint reset;
    float fog_height;
    float cloud;
    float dt;
    uint debug;
    float3 grade_lift;
    float saturation;
    float focus;
    float aperture;
    float vignette;
    float fade;
    float3 ambient;
    float snowfall;
    uint packed_base;
    uint packed_norm;
    uint packed_orm;
    uint moon;
    float contrast;
    uint sky_img;
    float sky_turn;
    uint water_map;
    float4 water_area; // Ecke x, z, 1/Kante, Schwappen der Uferlinie
    Mist* mists;
    uint mists_n;
    float fog_far;
    uint moss_base, moss_norm, moss_orm;
    uint falls_n;
    Fall* falls;
    Tread* treads;
    uint treads_n;
    float squeeze; // Stauchung der Linse, 1 = keine
    float3 origin; // Muster und Rauschen hängen an Ort - origin: So läuft nach einem Szenenwechsel alles weiter
    uint damp_map; // Nässe, die bewegtes Wasser zurücklässt, siehe water_live.slang
    float4 damp_area; // Ecke x, z, 1/Kante, Nullpunkt der Höhen
    CLEAR_FRAME // siehe common_clear.slang
    Lamps* lamps; // siehe lamp_types.slang
    Plan* plan; // Straßen und Farbkarten, 0 = keine, siehe plan_types.slang
    // Was der Spieler sich leistet, siehe crates/skald-render/src/quality
    uint4 rays; // ein Strahl je so viele Punkte für Sonne, Indirektes, Spiegelungen (0 = keiner); Proben je Strahl
    float4 reach; // wie weit Indirektes und Spiegelungen reichen (m), bis zu welcher Rauheit gespiegelt wird
    uint hit_shadows; // Schatten der Lampen auch an Treffern
    uint bounces;
    uint water; // 1 niedrig … 4 sehr hoch
    uint reference; // 1 = messen: kein Korn, feste Belichtung. 2 = Vergleichsbild ansammeln
    Air* air; // Himmel, Wolken, Wetter
    Indirect* indirect; // Licht aus der Umgebung, siehe ambient.slang
    Contact* contact; // Boden an Dingen, 0 = aus
    Pages* pages;
    Rubber rubber; // Reifenspuren der Strecke
    uint tests; // zum Messen einzeln abgeschaltet, siehe T_LEAVES
    float lod; // erlaubter Geometriefehler in Bildpunkten, steckt schon in lod_px
    float4* own; // Werte der Shader des Spiels, siehe own_of() in own_api.slang. 0 = keine
    float4* grids; // Speicher ihrer Rechenschritte, siehe own::Grid. 0 = keiner
    // Wechsel der Detailstufen, siehe levels.slang
    float3 level_a; // Ort am Anfang des Übergangs
    float level_mix; // so viel davon ist um, 1 = nichts wechselt
    float3 level_b; // Ort am Ende
    float level_min; // kleinere Gruppen wechseln auf einmal, Bildpunkte
    float2 level_px; // lod_px an beiden Orten
    float2 level_time; // Sekunden seit dem Anfang und bis zum Ende
    uint lifts; // 1 = eine sichtbare Figur hat Instance.lift
    uint thin; // 1 = ein Ding scheint gleichmäßig durch (Instance.dissolve < 0), siehe slips()
    float hair; // 1 = aus Materialien mit `groom` wachsen in diesem Bild Haare, siehe material_groom.slang
    float sun_disc; // Helligkeit der Scheibe von Sonne oder Mond am Himmel
    float fog_own; // so sehr hat der Nebel seine eigene Farbe, sonst die des Himmels
    float sky_look; // so hell sieht man den Himmel und den Dunst davor, gemessen an seinem Licht
    float fog_sky; // so sehr liegt der Nebel auch vor dem Himmel
    float fog_fade; // ab hier (m) hat der Nebel die Farbe des Himmels dahinter, 0 = nie
    float fog_back; // so viel Sonne streut der Nebel zur Seite und nach hinten, siehe sun_in_fog()
    float see_plants; // wie see_through, für alles, was sich im Wind wiegt
};
/// Bis zu dieser Entfernung löst sich so ein Ding in der Bildmitte auf, 0 = nie
float seen_through(Frame* f, uint flags) {
    return (flags & I_WIND) != 0 ? max(f->see_through, f->see_plants) : f->see_through;
}
/// Meter je Bildpunkt in einem Meter Abstand, zwischen Render- und Ausgabeauflösung
float pixel_size(Frame* f) { return 1 / (f->lod_px * f->lod); }
/// Wird an dieser Stelle gespart? Eines der Bits über Frame, ausgeschaltet von `skald perf savings`
bool saves(Frame* f, uint what) { return (f->tests & what) == 0; }
bool saves(Frame* f, uint2 what) { return (f->tests_b & what.y) == 0; }
