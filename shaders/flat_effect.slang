// Für eigene Shader an einem Bild. shaders/<name>.slang im Ordner des Spiels:
//
//     #include "flat_effect.slang"
//     void effect(inout Point p) { p.color.rgb *= 1 + sin(p.time * 4 + p.uv.y * 20) * p.values.x; }
//
// Vor dem Licht aufgerufen: `color` ist gemalt, nicht beleuchtet. docs/en/2d.md nennt alle Felder.
#define EFFECT
#include "flat_paint.slang"
