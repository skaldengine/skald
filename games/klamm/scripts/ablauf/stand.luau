-- Der Ablauf des Kampfes, gemeinsamer Stand: Abschnitt, Beteiligte, was gemerkt wird und welche Musik läuft.
-- phase = "titel" | "eingang" | "szene" | "kampf" | "tod" | "frei" | "weg", t = Sekunden darin
-- h = Held, b = Orun, d = Drache oder nil, O = Optionen der Szene, lauf = laufende Szene, erfasst = Ziel im Blick
local M = { phase = "aus", t = 0, erfasst = true }

function M.setze(p)
    M.phase, M.t = p, 0
    emit("phase", { name = p })
end

-- Was über Tod und Neustart hinweg bleibt
function M.merke(k, v)
    local s = store.kampf or {}
    s[k] = v
    store.kampf = s
end

function M.lies(k) return (store.kampf or {})[k] end

-- Ein Stück spielen, wenn es nicht schon läuft
function M.musik(n, v, f)
    if M.stueck ~= n then
        M.stueck = n
        play_music(n, v or 0.7, f or 1.5)
    end
end

return M
