-- Weltenflug, die Leute im Dorf: auf der Straße, am Feuer, an den Ständen.
local W, M = require("weltenflug/wege"), require("weltenflug/mensch")
local mensch, weg = M.neu, M.weg

local function unterwegs()
    -- Unterwegs auf der Straße
    weg(mensch(0, 0, 0, { "rot", "braun", "ocker" }, "laterne"), W.STRASSE, 0.02)
    weg(mensch(0, 0, 0, { "blau", "weiss", "rot" }), W.STRASSE, 0.08, { side = -0.5 })
    weg(mensch(0, 0, 0, { "gruen", "braun", "weiss" }, "tragen"), W.STRASSE, 0.25, { speed = 1.0, dir = -1 })
    weg(mensch(0, 0, 0, { "ocker", "dunkel", "blau" }, "stock"), W.STRASSE, 0.31, { speed = 0.95 })
    weg(mensch(0, 0, 0, { "lila", "ocker", "weiss" }), W.STRASSE, 0.44, { dir = -1 })
    weg(mensch(0, 0, 0, { "dunkel", "rot", "ocker" }, "laterne"), W.STRASSE, 0.52)
    weg(mensch(0, 0, 0, { "rot", "gruen", "blau" }, "tragen"), W.STRASSE, 0.62, { dir = -1 })
    weg(mensch(0, 0, 0, { "weiss", "blau", "rot" }), W.STRASSE, 0.68)
    weg(mensch(0, 0, 0, { "braun", "ocker", "gruen" }, "laterne"), W.STRASSE, 0.90, { dir = -1 })
    weg(mensch(0, 0, 0, { "blau", "dunkel", "ocker" }, "stock"), W.STRASSE, 0.80, { speed = 0.9 })
    -- Gasse und Steg
    weg(mensch(0, 0, 0, { "gruen", "ocker", "rot" }), W.GASSE, 0.15, { halt = { [6] = { secs = 5, clip = "winken" } } })
    weg(mensch(0, 0, 0, { "rot", "weiss", "dunkel" }, "tragen"), W.GASSE, 0.55, { dir = -1, speed = 1.0 })
    weg(mensch(0, 0, 0, { "lila", "braun", "ocker" }, "laterne"), W.GASSE, 0.8)
    weg(mensch(0, 0, 0, { "ocker", "blau", "weiss" }), W.STEG, 0.5, { halt = { [5] = { secs = 6 } } })
    weg(mensch(0, 0, 0, { "dunkel", "braun", "rot" }, "tragen"), W.STEG, 0.9, { dir = -1, speed = 1.05 })
    weg(mensch(0, 0, 0, { "blau", "rot", "weiss" }), W.HOF, 0.3, { ring = true })
    -- Kinder jagen sich um das Feuer
    weg(
        mensch(0, 0, 0, { "rot", "ocker", "blau" }, "stand", 0.62),
        W.RUND,
        0.10,
        { ring = true, speed = 2.5, side = 0 }
    )
    weg(
        mensch(0, 0, 0, { "gruen", "weiss", "ocker" }, "stand", 0.66),
        W.RUND,
        0.20,
        { ring = true, speed = 2.4, side = 0.4 }
    )
    weg(
        mensch(0, 0, 0, { "ocker", "lila", "rot" }, "stand", 0.58),
        W.RUND,
        0.28,
        { ring = true, speed = 2.45, side = -0.2 }
    )
end

-- Am Feuer sitzen drei
local function sitzende(feuer)
    for i, a in { 25, 150, 262 } do
        local r = math.rad(a)
        local p = feuer + v3(math.cos(r), 0, math.sin(r)) * 2.35
        local e = mensch(
            p.x,
            p.z,
            yaw_to(p, feuer),
            ({ { "braun", "gruen", "rot" }, { "blau", "ocker", "weiss" }, { "lila", "dunkel", "ocker" } })[i],
            "sitzen"
        )
        e:look(feuer + UP * 0.6)
        e.solid = false
    end
end

-- Vier stehen dabei und reden, zwei davon miteinander. Gibt sie zurück
local function stehende(feuer)
    local runde = {}
    for i, a in { 78, 98, 205, 322 } do
        local r = math.rad(a)
        local p = feuer + v3(math.cos(r), 0, math.sin(r)) * 2.0
        runde[i] = mensch(
            p.x,
            p.z,
            yaw_to(p, feuer),
            ({
                { "weiss", "rot", "blau" },
                { "gruen", "braun", "ocker" },
                { "dunkel", "weiss", "rot" },
                { "rot", "blau", "ocker" },
            })[i],
            if i == 3 then "frieren" else "stand"
        )
    end
    for a, b in { 2, 1 } do
        local p, q = runde[a].pos, runde[b].pos
        runde[a]:teleport(p, yaw_to(p, q) + (if a == 1 then -28 else 28))
        runde[a]:look(runde[b])
    end
    return runde
end

-- Händler hinter ihren Ständen, Kundschaft davor. Die Kundschaft redet mit
local function haendler(runde)
    for i, s in { "stand_0", "stand_1" } do
        local t = world:find(s)
        local vor = dir_of(t.yaw) * -1
        local h, k = t.pos - vor * 0.35, t.pos + vor * 1.75
        local a = mensch(h.x, h.z, yaw_to(h, k), { "ocker", "weiss", if i == 1 then "rot" else "blau" }, "frieren")
        local b = mensch(k.x + 0.3, k.z, yaw_to(k, h), { if i == 1 then "blau" else "gruen", "braun", "weiss" })
        a.solid = false
        a:look(b)
        b:look(a)
        runde[#runde + 1] = b
    end
end

-- Gesten reihum
local function gesten(runde)
    while true do
        for i, e in runde do
            e:play(if i == 3 or i == 4 then "waermen" else "reden", { fade = 0.35 })
            wait(rand(1.6, 3.2))
        end
    end
end

return function()
    unterwegs()
    local feuer = world:find("feuer").pos
    sitzende(feuer)
    local runde = stehende(feuer)
    haendler(runde)
    local b = mensch(3.6, 15.4, 60, { "lila", "weiss", "gruen" }, "tragen")
    b:look(world:find("feuer"))
    go(gesten, runde)
end
