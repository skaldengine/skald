// Licht aus der Umgebung: Speicherlayout. Gegenstück: crates/skald-render/src/frame/indirect/data.rs
#pragma once

/// Innenraum: Kasten, um die Hochachse gedreht
struct Room {
    float3 pos;
    float amount;
    float3 half_;
    float fade;
    float2 turn; // Kosinus und Sinus
    float2 pad;
};
struct Indirect {
    Room* rooms;
    uint rooms_n;
    float indoor; // gilt überall
};
