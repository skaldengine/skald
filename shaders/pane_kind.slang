// Trübe Scheiben: mattes Glas, geöltes Papier, dünner Stoff. Man sieht nicht hindurch, aber das Licht der anderen Seite
// kommt zerstreut an. Ein solches Fenster erhellt den Raum dahinter wie eine große Lampe.
// Das kostet nichts, wo keine steht: Trifft ein Strahl eine, sieht er ausgelost vor oder zurück und zählt doppelt.
#pragma once

/// Kennung im vierten Materialkanal. Der Anteil, der durchkommt, steht dann bei der Streuung
static const float K_PANE = 92 / 255.;
/// So dick darf eine Scheibe sein, in Metern: So weit dahinter beginnt die andere Seite
static const float PANE = .4;
