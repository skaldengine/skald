// Was ein Blick durch Durchsichtiges mitbringt.
#pragma once
#include "glass_ends.slang"

/// Spiegelbild, das nach dem Weg noch zu holen ist
struct Later {
    float3 o, d, w;
    float rough;
    bool dim; // Licht ringsum für Trübes, kein Spiegelbild
};
struct Sight {
    float3 c; // Farbe
    Ask ask; // was in Trübem und auf Staub Licht braucht
    float3 keep; // so viel vom Bild dahinter zeigt der gerade Blick. Es fehlt noch in c, siehe finish()
    float2 off; // Versatz dieses Bildes
    float blur; // seine Unschärfe in Bildpunkten
    bool bent; // der Blick wurde gebrochen
    Later mirror[2];
    Shine shine;
    Side first;
    bool any;
};
