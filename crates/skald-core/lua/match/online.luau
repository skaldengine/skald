-- Dieselbe Partie allein, als Gastgeber, auf einem Server und als Mitspieler. Ein Skript braucht nur dies hier und in
-- net.toml `with = ["match"]`. Beschreibung in docs/en/matches.md#online
local net = require("skald/net")
local shooter = require("skald/shooter")
local match = require("skald/match")
local server = require("skald/match/server")
local client = require("skald/match/client")
local O = {}
local KNOWN = {
    team = true, loadout = true, name = true, level = true, view = true, fov = true, bots = true, replay = true,
    make = true,
}

-- what: eine Partie oder mehrere, die sich abwechseln
-- o: { team, loadout, name, level, view, fov, bots, replay, make }, alles freiwillig
function O.new(what, o)
    o = table.clone(o or {})
    for k in o do
        if not KNOWN[k] then error(`online.new: unknown option '{k}'`, 0) end
    end
    local list = if type(what) == "table" and #what > 0 then what else { what }
    O.list, O.at = list, 1
    local g = match.new(list[1], { make = o.make })
    O.game = g
    shooter.decides = net.server
    -- Sobald es die eigene Figur gibt
    function o.mine(q)
        shooter.play(q.s, { view = o.view, fov = o.fov })
        if o.replay ~= false then require("skald/match/replay").start(g) end
        emit("match:me", { p = q })
    end
    if net.server then
        g:begin()
        server.start(g, o)
    else
        client.start(g, o)
    end
    return g
end
-- Die nächste Partie der Reihe, mit denselben Leuten. Nur wo entschieden wird
function O.next()
    if not O.game or not net.server then return end
    if #O.list > 1 then
        O.at = O.at % #O.list + 1
        O.game:change(O.list[O.at])
    end
    O.game:begin()
end
-- Einmal je Bild statt `shooter.update` und `game:update`
function O.update(dt)
    local g = O.game
    if not g then return end
    if net.server then
        shooter.update(dt)
        g:update(dt)
        if g.s.phase == "over" and g.s.clock <= 0 then O.next() end
        if dt > 0 then server.flush(dt) end
    else
        client.before(dt)
        shooter.update(dt)
        client.after(dt)
    end
end
-- Reißt die Verbindung ab, fängt die Szene allein von vorn an
net.on("closed", function(why)
    print(`match: the connection ended: {why}`)
    if O.game then
        O.game = nil
        world:load(world.scene)
    end
end)

return O
