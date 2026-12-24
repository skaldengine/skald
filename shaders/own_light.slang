// Was die Funktion `light` eines Spiels von einer Fläche weiß, siehe docs/en/shaders.md. own_light_step.slang füllt es.
#pragma once
#include "own_api.slang"

namespace own {

/// Eine Fläche und das Licht, das bei ihr ankommt. Alles ist so bemessen, dass sich das Übliche einfach zusammensetzt:
/// color * (sun * lit * dot(normal, sun_dir) + around) + mirror + glow
struct Lit {
    float3 color; // des Materials, ohne Licht
    float3 normal; // in der Welt, mit dem Relief der Textur
    float rough;
    float metal;
    float ao; // 0 bis 1, steckt in around und mirror schon drin
    float3 sun; // Sonne oder Mond, ohne Schatten und ohne Winkel
    float3 sun_dir; // Richtung zu ihr
    float lit; // 0 bis 1, wie viel davon ankommt: 0 im Schatten
    float3 around; // Lampen, Himmel und was die Umgebung zurückwirft
    float3 mirror; // Spiegelung, schon so stark, wie dieses Material sie zeigt
    float3 glow; // leuchtet selbst
    float3 usual; // was die Engine daraus macht
    float3 world; // Ort in der Welt
    float3 view; // Richtung zum Auge
    float3 eye; // Ort der Kamera
    float distance; // zur Kamera, in Metern
    float2 uv; // im Bild, 0 bis 1 von links oben
    int2 id; // Bildpunkt
    float white; // so hell ist Weiß
    float time; // Sekunden
};
}
