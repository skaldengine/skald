// Geometrie: Die GPU entscheidet selbst, welche Cluster sichtbar sind und in welcher Stufe.
// 1. Chunks prüfen, 2. Cluster prüfen (Detailgrad, Blickfeld, Rückseite, Verdeckung), 3. mit Mesh-Shadern zeichnen:
// nur Tiefe und die Nummer des Dreiecks. 4. Je Pixel genau einmal das Material ausrechnen (resolve).
// Dreiecke sind oft kleiner als ein Pixel; im Fragment-Shader würde jedes davon vier Pixel voll bezahlen.
// Was im letzten Frame verdeckt war, wird nach dem ersten Zeichnen noch einmal gegen die neue Tiefe geprüft.
#include "fields.slang"
#include "geometry_cull.slang"
#include "geometry_dice.slang"
#include "geometry_draw.slang"
#include "geometry_order.slang"
#include "geometry_own.slang"
#include "geometry_resolve.slang"
