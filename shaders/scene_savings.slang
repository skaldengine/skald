#pragma once

// Zum Messen: `skald calm --without …`. Gegenstück: crates/skald-render/src/frame/trial.rs
static const uint T_LEAVES = 1; // Ränder von Blättern stehen still
static const uint T_FOAM = 4; // Wasser ohne Schaum
static const uint T_SPREAD = 8; // Sonne und Spiegelbild auf Wasser ohne Streuung
static const uint T_JUMP = 16; // Blätter und Halme wachsen nicht, sie verdoppeln sich auf einmal
static const uint T_SHINE = 64; // Glanz ohne Rücksicht darauf, wie gekrümmt die Fläche im Bildpunkt ist
// Was gespart wird, mit `skald perf savings` einzeln gemessen, siehe saves()
static const uint T_DENOISE_GROUP = 1u << 10; // die Kachel liest ihre Umgebung einmal gemeinsam
static const uint T_DENOISE_PAST = 1u << 11; // ein gefilterter Blick ins letzte Bild statt vier einzelner
static const uint T_DENOISE_SUN = 1u << 12; // Streuung der Sonne aus vier gefilterten Blicken statt neun
static const uint T_UPSCALE_GROUP = 1u << 13; // die Kachel liest das kleine Bild einmal gemeinsam
static const uint T_LIGHT_DARK = 1u << 8; // kein Strahl zur Sonne, wo nachts oder unter dichten Wolken nichts ankommt
static const uint T_LIGHT_SURE = 1u << 9; // wo Sonne oder Schatten ruhig liegt, fragt je Bild nur jeder zweite Punkt
static const uint T_FOG_REST = 1u << 14; // jede zweite Zelle setzt ein Bild lang mit Strahlen aus, wo ihr Verlauf taugt
static const uint T_CLOUD_NEAR = 1u << 16; // vor nahem Boden sucht niemand nach Wolken
static const uint T_COMPOSITE_LAMPS = 1u << 19; // erst die Kugel um eine leuchtende Lampe prüfen, dann ihre Form
static const uint T_WATER_UNSEEN = 1u << 17; // ohne Wasser im Blick weder Wellen noch Oberfläche (CPU)
// Ab Bit 32 steht das Bit in der zweiten Zahl, Frame.tests_b
static const uint2 T_TRACKS_MARKS = uint2(0, 1u << 0); // Spuren nur dort rechnen, wo sich etwas ändert (CPU)
static const uint2 T_MATERIALS_HIDDEN = uint2(0, 1u << 1); // eine Lage, die ganz unter der anderen liegt, liest niemand
static const uint2 T_MATERIALS_SIDE = uint2(0, 1u << 2); // die zweite Seite einer Projektion nur, wo man sie sieht
static const uint2 T_MATERIALS_DRY = uint2(0, 1u << 3); // kein Rauschen für Schnee und Nässe, wo keine hinkommt
static const uint2 T_GEOMETRY_LEAF = uint2(0, 1u << 4); // den Rand eines Blatts ohne Umweg über Ding und Cluster
static const uint2 T_MATERIALS_OWN = uint2(0, 1u << 6); // vom Ding mit eigenem Shader rechnet er nur seine Stellen
static const uint2 T_GEOMETRY_ORDER = uint2(0, 1u << 5); // Blätter von vorn nach hinten, siehe geometry_order.slang
// Was am Glas gespart wird
static const uint T_GLASS_HALF = 1u << 20; // jeden zweiten Punkt verfolgen, die anderen fragen ihre Nachbarn
static const uint T_GLASS_PACK = 1u << 21; // Punkte mit Glas rücken in der Kachel zusammen
static const uint T_GLASS_GRID = 1u << 22; // wo laut CPU kein Glas sein kann, sucht kein Strahl
static const uint T_GLASS_FIRST = 1u << 23; // die erste Fläche auf einer kurzen Strecke wiederfinden
static const uint T_GLASS_SCREEN = 1u << 24; // hinter dem letzten Körper das Tiefenbild fragen
static const uint T_GLASS_ROUGH = 1u << 25; // unscharfe Blicke enden im unscharfen Bild
static const uint T_GLASS_WEIGHT = 1u << 26; // aufhören, wo kaum noch etwas durchkommt
static const uint T_GLASS_DETAIL = 1u << 27; // Kratzer, Abdrücke und Aufkleber nur auf der vordersten Fläche
static const uint T_GLASS_COLOURS = 1u << 28; // Farben trennen sich erst am Austritt
static const uint T_GLASS_REST = 1u << 29; // Licht in Trübem wird seltener gefragt, wenn es sich beruhigt hat
static const uint T_GLASS_MIRROR = 1u << 30; // schwache Spiegelbilder ohne Glas zwischen Fläche und Gespiegeltem
