// Reifenspuren auf einer Rennstrecke. Gegenstück: crates/skald-render/src/frame/rubber.rs
#pragma once

struct Rubber {
    uint map; // Textur + 1, 0 = keine
    float band; // Zeilen je Streifen
    float half_width; // Meter
    uint dry; // trocken gefahren: Textur + 1, in den obersten acht Bit Meter je Zelle längs. 0 = keine
};
static const uint M_ROAD = 1u << 28; // Material: die Spuren mischen die zweite Lage dazu
