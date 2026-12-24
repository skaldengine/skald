-- Einer läuft, die anderen schießen: Wer an der Reihe ist, bittet um Deckung, läuft an seinen neuen Platz und meldet
-- sich dort. Danach kommt der Nächste dran. Wer wann läuft, bestimmt `skald/ai/squad/roles`. Wer gerade läuft, hat
-- `me.moving`.
local squad = require("skald/ai/squad")
local team = require("skald/ai/team")
local M = {}

-- Weiter als so läuft niemand auf einmal
local LEAP = 12
-- So viel näher muss der neue Platz sein, sonst bleibt er, wo er ist
local GAIN = 2

-- Ist er jetzt dran? Einmal je Plan des Trupps. Rückgabe: "flank", "advance" oder nil
function M.due(me)
    local s = me.squad
    if not s or not me.foe or me.moved == s.turn then return nil end
    if me.role == "advance" then return "advance" end
    if me.role == "flank" and me.side and math.abs(team.angle(me)) < 45 then return "flank" end
    return nil
end

-- „Deckt mich!“, und wer am nächsten steht und deckt, antwortet
local function ask_cover(me)
    local best, near = nil, 30
    for _, o in me.squad:others(me) do
        local d = dist(o.e.pos, me.e.pos)
        if o.role == "cover" and d < near then
            best, near = o, d
        end
    end
    if not best then return end
    squad.say(me, "cover me", { to = best })
    go(function()
        wait(rand(0.4, 0.8))
        if not me.e.alive or me.gone or not best.e.alive or best.gone then return end
        squad.say(best, "covering", { to = me })
    end)
end

-- Es geht los. near, wide: von wo er schießen kann. Rückgabe: wo er suchen soll, in welchem Umkreis, und wie nah und
-- wie weit weg vom Gegner
function M.start(me, kind, near, wide)
    local foe, s = me.foe.pos, me.squad
    local d = dist(foe, me.e.pos)
    me.moved, me.moving = s.turn, kind
    if kind == "flank" then
        local far = clamp(d, near + 2, wide * 0.7)
        return foe + dir_of(me.front + me.side * 70) * far, 9, near + 2, wide * 0.7
    end
    ask_cover(me)
    local least = math.max(s.o.advance or 0, near + 1)
    local goal = math.max(least, d * 0.65, d - LEAP)
    return foe + dir_of(yaw_to(foe, me.e.pos)) * goal, 8, math.max(least - 1, goal - 3), goal + 1
end

-- Eine Deckung weiter vorn, aus der man auch schießen kann und hinter der noch niemand steht oder hinwill
function M.cover(me, at, low)
    local foe = me.foe.pos
    local list = nav:cover({
        from = at, against = foe, radius = 8, near = low, shoot = true, apart = me.squad:places(me), count = 4,
    })
    for _, c in list do
        if M.closer(me, c.pos) and nav:reach(me.e.pos, c.pos) then return c.pos end
    end
    return nil
end
-- Käme er dort dem Gegner wirklich näher?
function M.closer(me, p)
    local foe = me.foe
    return foe ~= nil and dist(p, foe.pos) < dist(me.e.pos, foe.pos) - GAIN
end

-- Fertig: Der Nächste kann los. there: Er ist angekommen
function M.done(me, there)
    local s = me.squad
    me.moving = nil
    if not s then return end
    if there then squad.say(me, "in place") end
    s.again = math.min(s.again or 0, time.now + rand(0.5, 1.2))
end

return M
