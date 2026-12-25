#pragma once
#include "scene_ref.slang"
#include "lamp_types.slang"
#include "air_types.slang"
#include "contact_types.slang"
#include "plan_types.slang"
#include "face.slang"
#include "rubber_types.slang"
#include "indirect_types.slang"
#include "material_types.slang"
#include "mesh_types.slang"
#include "common_clear.slang"

static const uint NONE = 0xffffffff;

struct Instance {
    float4 m0, m1, m2; // Objekt → Welt, zeilenweise
    float4 p0, p1, p2; // dasselbe im letzten Frame
    Ref<SkinnedVertex> skinned;
    uint mesh;
    uint flags;
    float scale;
    float snow; // automatische Schneeauflage 0..1
    float glow; // Runen, Glut
    float variation;
    float4 tint;
    float lod_bias;
    float dissolve;
    Ref<uint> materials; // eigene Farben statt der Tabelle des Netzes, meist die des Netzes
    float4 origin; // Figuren: Standort und Größe
    uint rt_first; // Figuren: erstes Dreieck des benutzten Raytracing-Netzes. Sonst: so weit hinter seiner ersten Zeile
    // Figuren: erlaubter Fehler für alle Cluster gemeinsam, passend zu den verformten Ecken, am Anfang des Übergangs.
    // Der am Ende steht bei ihnen in lod_bias
    float lod_error;
    float2 wet; // siehe material_wet.slang: ganzer Teil Wasser * 255, Bruchteil Regen; Höhe in der Welt
    Ref<Face> face; // Figuren mit Gesicht
    Ref<Decal> decals; // haften daran, Orte im Modell. Anzahl ab Bit 16 von flags
    MeshRef<uint> rays; // alles andere: Teil des Strahlennetzes, zu dem dieser Eintrag gehört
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

struct Frame {
    Ref<Instance> instances;
    Ref<Mesh> meshes;
    Ref<Material> materials;
    Ref<Light> lights;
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
    Ref<Fire> fires;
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
    Ref<Mist> mists;
    uint mists_n;
    float fog_far;
    uint moss_base, moss_norm, moss_orm;
    uint falls_n;
    Ref<Fall> falls;
    Ref<Tread> treads;
    uint treads_n;
    float squeeze; // Stauchung der Linse, 1 = keine
    float3 origin; // Muster und Rauschen hängen an Ort - origin: So läuft nach einem Szenenwechsel alles weiter
    uint damp_map; // Nässe, die bewegtes Wasser zurücklässt, siehe water_live.slang
    float4 damp_area; // Ecke x, z, 1/Kante, Nullpunkt der Höhen
    CLEAR_FRAME // siehe common_clear.slang
    Ref<Lamps> lamps; // siehe lamp_types.slang
    Ref<Plan> plan; // Straßen und Farbkarten, 0 = keine, siehe plan_types.slang
    // Was der Spieler sich leistet, siehe crates/skald-render/src/quality
    uint4 rays; // ein Strahl je so viele Punkte für Sonne, Indirektes, Spiegelungen (0 = keiner); Proben je Strahl
    float4 reach; // wie weit Indirektes und Spiegelungen reichen (m), bis zu welcher Rauheit gespiegelt wird
    uint hit_shadows; // Schatten der Lampen auch an Treffern
    uint bounces;
    uint water; // 1 niedrig … 4 sehr hoch
    uint reference; // 1 = messen: kein Korn, feste Belichtung. 2 = Vergleichsbild ansammeln
    Ref<Air> air; // Himmel, Wolken, Wetter
    Ref<Indirect> indirect; // Licht aus der Umgebung, siehe ambient.slang
    Ref<Contact> contact; // Boden an Dingen, 0 = aus
    Ref<Pages> pages;
    Rubber rubber; // Reifenspuren der Strecke
    uint tests; // zum Messen einzeln abgeschaltet, siehe T_LEAVES
    float lod; // erlaubter Geometriefehler in Bildpunkten, steckt schon in lod_px
    Ref<float4> own; // Werte der Shader des Spiels, siehe own_of() in own_api.slang. 0 = keine
    Ref<float4> grids; // Speicher ihrer Rechenschritte, siehe own::Grid. 0 = keiner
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
