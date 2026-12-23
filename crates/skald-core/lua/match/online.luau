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
    make = true, device = true, ranks = true,
}
-- Wer vor diesem Bildschirm sitzt, solange es mehrere sind: { p, input }
local seats = {}

-- what: eine Partie oder mehrere, die sich abwechseln
-- o: { team, loadout, name, level, view, fov, bots, replay, make, device, ranks }, alles freiwillig
function O.new(what, o)
    o = table.clone(o or {})
    for k in o do
        if not KNOWN[k] then error(`online.new: unknown option '{k}'`, 0) end
    end
    local list = if type(what) == "table" and #what > 0 then what else { what }
    O.list, O.at = list, 1
    local g = match.new(list[1], { make = o.make })
    O.game, O.opts, seats = g, o, {}
    g.turns = list
    shooter.decides = net.server
    -- Sobald es die eigene Figur gibt
    function o.mine(q)
        shooter.play(q.s, { view = o.view, fov = o.fov })
        if seats[1] then
            seats[1].p = q
            O.share()
        end
        if o.replay ~= false then require("skald/match/replay").start(g) end
        emit("match:me", { p = q })
    end
    if net.server then
        if o.ranks then require("skald/match/ranks").start(g, if type(o.ranks) == "table" then o.ranks else nil) end
        g:begin()
        server.start(g, o)
    else
        client.start(g, o)
    end
    return g
end
-- Geteilter Bildschirm -------------------------------------------------------
local function share()
    local n = #seats
    cam:split(math.max(n, 1), { gap = 4 })
    input:apart(true)
    for i, x in seats do
        -- Wer allein ist, spielt wieder mit allem, was angeschlossen ist, und wieder über `net.move`
        x.p.s.led = if n == 1 and x.p.net then true else nil
        if x.p.s.seat then x.p.s.seat.sit(i, if n > 1 then x.input else nil) end
    end
end
O.share = share
-- Noch jemand vor demselben Bildschirm, mit einem Gerät für sich: "pad1" … "pad4", "keys", "keys2".
-- o: { team, loadout, name, view }. Nur ohne Verbindung. Gibt den Spieler zurück, oder nil und den Grund
function O.join(device, o)
    local g = O.game
    if not g or not g.me then return nil, "the match has not begun" end
    if net.online then return nil, "a split screen works only without a connection" end
    if #seats == 0 then
        seats[1] = { p = g.me, device = O.opts.device or (if device == "keys" then "pad1" else "keys") }
        seats[1].input = input:device(seats[1].device)
    end
    if #seats >= 4 then return nil, "four people are the most" end
    for _, x in seats do
        if x.device == device then return nil, `{device} is taken` end
    end
    o = o or {}
    local at, i = #seats + 1, input:device(device)
    local p = g:join({
        key = `s{g.count + 1}`, name = o.name or `Player {at}`, player = true, team = o.team or g.me.team,
        loadout = o.loadout,
    })
    cam:split(at, { gap = 4 })
    shooter.play(p.s, { view = o.view or O.opts.view, fov = O.opts.fov, pane = at, input = i })
    table.insert(seats, { p = p, device = device, input = i })
    share()
    emit("match:me", { p = p })
    return p
end
-- Ein Platz wird frei: Wer übrig bleibt, rückt auf. Der erste behält seinen, seine Figur kommt neu
local function clear(i)
    table.remove(seats, i)
    share()
    if #seats == 1 then seats = {} end
end
on("match:leave", function(ev)
    for i, x in seats do
        if x.p == ev.p and i > 1 then return clear(i) end
    end
end)
function O.leave(device)
    for i, x in seats do
        if x.device ~= device or i == 1 then continue end
        -- Den Rest macht `match:leave`
        O.game:leave(x.p)
        return true
    end
    return false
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
        g:prune()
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
