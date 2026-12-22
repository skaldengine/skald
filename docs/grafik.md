# Grafik und Leistung

## Ablauf eines Bildes

1. Figuren verformen, Raytracing-Welt auffrischen.
2. Auswahl auf der Grafikkarte: erst Dinge, dann Blöcke zu 64 Clustern, dann Cluster. Geprüft werden Bildausschnitt, Verdeckung (gegen das letzte Bild, dann ein zweiter Durchgang) und die passende Detailstufe.
3. Geometrie mit Mesh-Shadern in den G-Buffer: Farbe, Normale, Material, Bewegung, Leuchten.
4. Raytracing je Bildpunkt: Sonne mit weichem Schatten, eine Lampe, ein Strahl Umgebungslicht, ein Strahl Spiegelung.
5. Entrauschen über Zeit und Nachbarschaft.
6. Volumennebel, Feuer, Himmel, zusammenführen.
7. Hochskalieren auf Fenstergröße mit Verlauf, danach Schärfentiefe, Glühen, Belichtung, Farbkurve.

## Einstellungen

`skald set quality.<wert>`: `scale` (Renderauflösung, 0.33 bis 1), `gi` (false: einfaches Umgebungslicht), `lod` (erlaubter Fehler in Bildpunkten, höher = gröber), `sharpen`.

Die Auflösung regelt sich im laufenden Spiel selbst nach `gpu_budget_ms`, zwischen 0.45 und 0.75. `skald set quality.scale 0.67` schaltet die Regelung ab.

## Wenn es zu langsam ist

`skald perf` nennt die Abschnitte nach Kosten.

| Abschnitt | Übliche Ursache | Abhilfe |
|---|---|---|
| auswahl | sehr viele Dinge oder Cluster | weniger, dafür größere Modelle; `count` in scatter |
| geometrie | feine Teile wie Nadeln und Gras dicht vor der Kamera | `quality.lod`, gröberes Modell |
| licht (rt) | durchsichtig wirkende, dichte Geometrie | `rt = false` für Gras und Kleinkram |
| entrauschen | hängt nur an der Auflösung | `quality.scale` |

`skald perf --memory` zeigt die größten Speicherposten. Ein Textursatz in 4096 belegt rund 64 MB, in 2048 rund 16 MB.

## Kontrollansichten

`skald look --debug n`: 1 Farbe, 2 Normalen, 3 Rauheit/Metall/Schnee als Rot/Grün/Blau, 4 Licht ohne Farbe, 5 Verdeckung, 6 Entfernung, 7 Cluster.

## Voraussetzungen

Vulkan 1.3 mit `VK_EXT_mesh_shader`, `VK_KHR_ray_query` und `VK_KHR_acceleration_structure`. Der Code benutzt keine Erweiterung, die nur ein Hersteller hat. Getestet ist er bisher nur auf einer Intel Arc A750 unter Windows 11, NVIDIA, AMD und Linux sind ungetestet.
