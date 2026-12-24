// Was alle Schritte der Geometrie teilen: Warteschlangen mit ihren indirekten Befehlen und ihre Grenzen.
#pragma once
#include "cluster.slang"
#include "common.slang"
#include "math.slang"
#include "portrait_types.slang"

/// Warteschlange: x, y, z sind zugleich der indirekte Befehl für den Schritt, der sie abarbeitet
struct Queue {
    uint x, y, z;
    uint n;
};
struct Lists {
    Queue q[41];
    // Ausgeschnittene Cluster je Entfernung: wie viele, und wo in der Liste sie beginnen, siehe geometry_order.slang
    uint bins[64];
    uint starts[64];
};
static const uint Q_NODES = 0; // je Stufe des Baums eine, ab 8 für den zweiten Durchgang
static const uint Q_CLUSTERS = 16; // zu prüfende Cluster, 17 im zweiten Durchgang
static const uint Q_SOLID = 18; // zu zeichnen, 19 im zweiten Durchgang
static const uint Q_CUT = 20; // ebenso mit Löchern: Blätter und Aufgelöstes verwerfen Pixel
static const uint Q_RETRY = 22; // Cluster, die im letzten Bild verdeckt waren
static const uint Q_LATE_NODES = 23; // ebenso Knoten
static const uint Q_LATE_THINGS = 24; // ebenso ganze Dinge
static const uint Q_PAGES = 25; // Seiten, die dieses Bild braucht
static const uint Q_BLOCKS = 26; // sichtbare Blöcke von Feldern
static const uint Q_LATE_SEEDS = 27; // im letzten Bild verdeckte Kopien
static const uint Q_ROWS = 28; // vergebene Zeilen
static const uint Q_LATE_BLOCKS = 29; // im letzten Bild verdeckte Blöcke, von hinten in derselben Liste
static const uint Q_BLOCKS_AGAIN = 30; // davon doch sichtbare, hinter denen aus Q_BLOCKS
static const uint Q_TRIS = 31;
static const uint Q_DICE = 32; // Cluster mit Relief, die feiner zerlegt werden, 33 im zweiten Durchgang
static const uint Q_PATCH = 34; // Teile ihrer Dreiecke zum Zeichnen, 35 im zweiten Durchgang
static const uint Q_LEAVING = 36; // Cluster, die sich gerade auflösen, nur gezählt
static const uint Q_PORTRAIT = 37; // ferne Bäume als Bilder, 38 im zweiten Durchgang
static const uint Q_ORDER = 39; // ausgeschnittene Cluster, die noch nach Entfernung sortiert werden
static const uint Q_OWN = 40; // Bildpunkte mit einem Shader des Spiels, siehe geometry_own.slang
/// Gruppen nebeneinander, danach beginnt die nächste Zeile
static const uint WIDE = 256;

/// Felder unbewegter Kopien, siehe fields.slang. Gegenstück: crates/skald-render/src/fields
struct Seed {
    float3 pos;
    float scale;
    int16_t rot[4];
    uint16_t kind;
    uint16_t variation;
    uint paint; // halbe Farbe und halbe Breite, 0 = unverändert
};
struct Kind {
    uint mesh;
    uint flags;
    float lod_bias;
    float far; // eigene Sichtweite, 0 = die des Felds
    float limit; // bis zu diesem Teil davon steht in diesem Bild etwas
    float amount; // ab 0: nach außen hin dünner, und nur dieser Anteil
    float reach; // siehe Instance.reach
    uint paint; // Stelle in Field::paints, um 1 höher. 0 = Materialien des Netzes
    uint sheet; // sein Bogen in Sieve::portraits, NONE = keiner
};
/// Eine Kopie auf dem Weg von a nach b und die Posen, die sie dabei zeigt. Gegenstück: fields/crowd.rs
struct Walker {
    float3 a;
    float phase; // Runden durch die Posen bei a
    float3 b;
    float pace; // Runden bis b
    int16_t yaw[2]; // 65536 ist eine Drehung
    float scale;
    uint16_t gait;
    uint16_t variation;
    uint tint; // 0 = keine Farbe
};
struct Gait {
    uint first;
    uint count;
    float rate; // Runden je Sekunde für alle, die stehen
    uint pad;
};
struct Field {
    Seed* seeds;
    float4* blocks;
    Kind* kinds;
    uint count;
    uint block_count;
    float snow;
    float far;
    uint rt;
    float least; // so hoch liegt echter Schnee mindestens
    float fewer; // Anteil, der auf schwachen Karten fehlt
    float reach; // so weit verschiebt ein Shader des Spiels die Ecken höchstens
    Walker* walkers; // statt seeds, wenn die Kopien gehen
    Gait* gaits;
    float part; // Anteil des Wegs in diesem Bild
    float was; // und im vorigen
    float time;
    uint pad_w;
    uint* paints; // eigene Materialtabellen, siehe Kind::paint
    float2* marks; // je Block eigene Sichtweite, negativ bei Gras, und seit wann er wächst. Fehlt oft
    float2 limit; // Teil davon, bis zu dem in diesem Bild etwas steht: Gras, alles andere
};

struct Sieve {
    Lists* l;
    uint2* nodes[2];
    uint2* clusters;
    uint2* visible;
    uint2* retry;
    uint2* late_nodes;
    uint* late_things;
    uint2* answer; // Seite und Dringlichkeit, liest die CPU
    uint max_nodes;
    uint max_clusters;
    uint max_solid; // dahinter stehen in derselben Liste die mit Löchern, von hinten
    uint max_answer;
    uint hzb;
    uint hzb_mips;
    uint2 hzb_size;
    Field* fields;
    uint2* blocks; // Feld und Block darin
    uint2* late_seeds; // Feld und Kopie
    uint first_row; // ab hier gehören die Zeilen der Instanztabelle den Kopien
    uint max_rows;
    uint max_late;
    uint max_dice;
    uint2* dice;
    uint max_patches; // stehen in `visible` hinter den Clustern
    uint max_portraits; // stehen in `visible` hinter den Teilen
    Portrait* portraits; // Bögen mit Bildern ferner Bäume
    float far_px; // so viele Bildpunkte breit ist ein Baum, der gerade ganz zum Bild wird
    float lit; // bis hierhin finden Strahlen die Bäume
    uint* own_px; // x und y in je 16 Bit
};
struct Push {
    Frame* f;
    Sieve* w;
    uint phase; // 1 = zweiter Durchgang, 2 = ausgeschnittene Cluster
    uint level;
    uint vis;
    uint2 size;
    uint dst[5];
};
[[vk::push_constant]] Push pc;

/// Plätze am Ende einer Schlange belegen. Zähler über die ganze Welle zusammenfassen: feste Adressen, ein Zugriff statt
/// vieler. `per`: Einträge je Rechengruppe
uint append(uint q, uint n, uint per) {
    uint all = WaveActiveSum(n), at = 0;
    Queue* k = &pc.w->l->q[q];
    if (WaveIsFirstLane()) InterlockedAdd(k->n, all, at);
    at = WaveReadLaneFirst(at);
    if (WaveIsFirstLane() && all > 0) {
        uint g = (at + all + per - 1) / per;
        InterlockedMax(k->x, min(g, WIDE));
        InterlockedMax(k->y, (g - 1) / WIDE + 1);
    }
    return at + WavePrefixSum(n);
}

/// Mittelpunkt einer Hüllkugel in der Welt. Figuren sind schon verformt, dort zählt ihr Standort
float3 obj_center(Instance* i, float4 s) {
    return i->skinned != nullptr ? i->origin.xyz + s.xyz * i->origin.w : xform(i->m0, i->m1, i->m2, s.xyz);
}
