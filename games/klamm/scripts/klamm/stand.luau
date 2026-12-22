-- Die Klamm, gemeinsamer Stand. Prüfläufe lesen ihn über spiel().
-- phase = "titel" | "auffahrt" | "spiel" | "schluss", t = Sekunden darin, h = Held, s = Strecke, O = Werte
-- getan[i] = Ereignis i war schon, innen = 0 draußen … 1 im Berg, weiter = Einstieg mitten auf dem Weg
local P = { phase = "aus", t = 0, O = data("werte/klamm"), getan = {}, innen = 0 }

-- Neuer Abschnitt
function P.setze(p)
    P.phase, P.t = p, 0
    emit("phase", { name = p })
end

function P.vek(t) return v3(t[1], t[2], t[3]) end

return P
