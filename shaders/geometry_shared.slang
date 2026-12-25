#pragma once
#include "cluster.slang"
#include "common.slang"
#include "math.slang"

typealias NodeView = View<Node>;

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

/// Mittelpunkt einer Hüllkugel in der Welt. Figuren sind schon verformt, dort zählt ihr Standort
float3 obj_center(InstanceView i, float4 s) {
    return given(i.skinned) ? i.origin.xyz + s.xyz * i.origin.w : xform(i.m0, i.m1, i.m2, s.xyz);
}
