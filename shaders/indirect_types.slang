// Licht aus der Umgebung: Speicherlayout. Gegenstück: crates/skald-render/src/frame/indirect/data.rs
#pragma once
#include "scene_ref.slang"

/// Innenraum: Kasten, um die Hochachse gedreht
struct Room {
    float3 pos;
    float amount;
    float3 half_;
    float fade;
    float2 turn; // Kosinus und Sinus
    float2 pad;
};
/// Zelle des Lichtspeichers: ein Stück Oberfläche und das Licht, das darauf fällt
struct Spot3 {
    uint2 at; // Zelle, 20 Bits je Achse, darüber die Stufe
    uint in_; // Ort in der Zelle, 10 Bits je Achse
    uint normal;
    uint2 light; // drei halbe Zahlen: Beleuchtung / PI, dahinter die Zahl der Messungen
};
struct CacheCount {
    uint list; // Zellen, die in diesem Bild dran sind
    uint used; // Zellen, nach denen eben jemand gefragt hat
    uint pad[2];
};
static const uint VOL_LEVELS = 5;
struct Indirect {
    Ref<Room> rooms;
    uint rooms_n;
    float indoor; // gilt überall
    // Lichtspeicher, siehe cache_cell.slang. Alles 0: Es gibt keinen
    Ref<uint> keys; // 0 = frei
    Ref<uint> seen; // Bild, in dem zuletzt jemand fragte
    Ref<Spot3> cells;
    Ref<CacheCount> now;
    Ref<CacheCount> last;
    Ref<uint> list;
    // Lichtfeld, siehe volume.slang: je Würfel seine Mitte in Zellen und die Kante einer Zelle
    float4 vol[5];
    uint2 vol_tex[5]; // Licht, Richtung
    uint on; // 1 = Speicher und Lichtfeld gelten
    float fresh; // 1 = Sonne oder Himmel sind eben umgesprungen, Gemerktes zählt weniger
};
/// Zellen des Speichers. Eine Zweierpotenz
static const uint CACHE_N = 1u << 19;
/// So viele werden je Bild neu beleuchtet
static const uint CACHE_LIT = 16384;
/// Zellen des Lichtfelds quer, hoch, quer
static const int3 VOL_SIZE = int3(24, 16, 24);
