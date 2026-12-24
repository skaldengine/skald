// Ein Rechenschritt des Spiels über alle Zellen seines Speichers, siehe `[[compute]]` in docs/en/shaders.md. Den
// Einstieg schreibt crates/skald-render/src/own/text.rs dazu.
#pragma once
#include "own_api.slang"
#include "own_sight.slang"

namespace own {

/// Eine Zelle und ihr Stand nach dem letzten Schritt
struct Cell {
    int3 id;
    int3 size; // des ganzen Speichers
    float3 uv; // Mitte der Zelle, 0 bis 1
    float4 old;
    bool first; // Der Speicher ist noch leer
    int number; // wievielter Schritt, ab 0
    float time; // Sekunden
    float dt; // Dauer eines Schritts
    bool sight; // Strahlen gehen gerade. Im ersten Bild einer Szene gibt es noch keine Welt, die sie treffen könnten

    Grid was;

    /// Nachbar im letzten Stand
    float4 near(int x, int y = 0, int z = 0) { return was.cell(id + int3(x, y, z)); }
    /// Letzter Stand an beliebiger Stelle, weich zwischen den Zellen
    float4 back(float3 at) { return was.at(at); }
    float4 back(float2 at) { return was.at(at); }
    /// So weit ist es von from in Richtung dir bis zum nächsten Ding, in Metern. -1: nichts bis far
    float ray(float3 from, float3 dir, float far = 100) { return sight ? own_feel(from, dir, far) : -1; }
};
}
