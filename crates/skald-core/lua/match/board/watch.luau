-- Anzeige für den, der zusieht: Leben und Waffe dessen, bei dem er ist, und für jemanden ohne eigene Figur alles
-- andere so, dass keine Seite die eigene ist.
local watch = require("skald/match/watch")
return function(B)
    -- Für jemanden ohne Figur, von hinten nach vorn
    B.seen = { "marks", "pings", "watched", "ring", "score", "kills", "words", "honours", "lobby", "table" }
    -- Von wem etwas zu sehen ist. `v`: Stand des Zuschauers, siehe `skald/match/watch`
    local function own(g, v)
        local q = watch.shown(v)
        if not q then return end
        if v.way == "eyes" then B.sight(g, q) end
        B.life(g, q)
        B.weapon(g, q)
    end
    -- Wer ausgeschieden ist
    function B.watched(g, p)
        local e = p.eyes
        if not e or not e.busy or e.film then return end
        own(g, e)
        if e.who then B.ring(g, e.who) end
    end
    -- Bei wem er ist und welche Tasten es gibt
    function B.caption(e)
        if not e or not e.label then return end
        B.line(B.w / 2, B.h - 186, e.label, 26)
        if e.sub then B.line(B.w / 2, B.h - 142, e.sub, 17) end
    end
    function B.audience(g, v)
        local q = v.who or g.players[1]
        if not q then return B.line(B.w / 2, B.h / 2, "Nobody plays yet", 24) end
        local waits = g.s.phase == "lobby"
        for _, n in B.seen do
            if waits and n ~= "lobby" and n ~= "table" then continue end
            if n == "watched" then own(g, v) else B[n](g, q) end
        end
        if not waits then B.caption(v) end
    end
end
