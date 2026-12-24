-- Partie über die Leitung, die Seite, die zusieht: baut aus Figuren und Nachrichten des Servers dieselbe Partie auf,
-- damit Anzeige, Zeichen, Zuschauen und Skripte des Spiels nichts davon merken.
local net = require("skald/net")
local shooter = require("skald/shooter")
local drive = require("skald/match/drive")
local far = require("skald/shooter/far")
local ride = require("skald/shooter/ride")
local wire = require("skald/match/wire")
local bounds = require("skald/match/bounds")
local ring = require("skald/match/ring")
local loot = require("skald/match/loot")
local gear = require("skald/match/gear")
local crew = require("skald/match/crew")
local C = {}
local game, opts
local who = {}
local view, left, table_in = nil, nil, 0
-- Was jemand tat, dessen Ort gleich ankommt: Der Server verrät ihn mit derselben Tat { e, f, till }
local soon = {}

local function follows() return game ~= nil and not net.server end
local function of(e)
    local s = shooter.of(e)
    return s and s.p, s
end
local function by_key(key)
    for _, q in game.players do
        if q.key == key then return q end
    end
    return nil
end
local function by_net(p) return p and who[p] end

function C.start(g, o)
    game, opts, who, view, left, table_in = g, o, {}, nil, nil, 0
    soon = {}
    drive.clear()
    g.ask = function(what, ...) net.send(`match_{what}`, ...) end
end

-- Leute ---------------------------------------------------------------------
local function enter(p, e)
    local f, mine = e.net, p == net.me
    local q = game:join({
        key = `p{p.id}`, name = p.name, team = f.team, loadout = f.kit, player = mine, bot = false, seed = p.id, e = e,
    })
    q.net, who[p] = p, q
    q.machine = p.bot
    q.s.led = if mine then true else "far"
    q.s.s.yaw = f.yaw
    q.alive = not f.down
    crew.paint(game, q)
    if f.down then
        far.fall(q.s, UP, {})
        q.back = 600
    end
    if mine then opts.mine(q) end
end
local function people()
    local here = {}
    for _, p in net.players do
        here[p] = true
        local e, q = p.figure, who[p]
        if q and q.e ~= e then
            who[p], q = nil, game:leave(q)
        end
        if e and not q then enter(p, e) end
    end
    for p, q in who do
        if not here[p] then
            who[p] = nil
            game:leave(q)
        end
    end
end

-- Jedes Bild ------------------------------------------------------------------
function C.before(dt)
    people()
    local me = game.me
    if me and me.net == net.me and dt > 0 then
        far.vitals(me.s, dt)
        ride.follow(me.s)
        me.s.busy = me.e.net.busy
        local u = me.bag and me.bag.using
        if u and u.left then u.left = math.max(0, u.left - dt) end
    end
    if loot.on(game) then
        for _, q in game.players do
            q.s.armour = game.cfg.bag.armour
            if gear.wear(q.s, q.e.net.arms) and q == me then drive.fresh(q.s) end
        end
    end
    local play = require("skald/shooter/play")
    local third, over = play.view ~= "first", play.side < 0
    if me and (view ~= third or left ~= over) then
        view, left = third, over
        net.send("match_view", third, over)
    end
end
function C.after(dt)
    local s = game.s
    if s.phase ~= "wait" then
        s.clock = if s.phase == "live" and game.cfg.time <= 0 then s.clock + dt else math.max(0, s.clock - dt)
    end
    for i = #s.pings, 1, -1 do
        if time.now > s.pings[i].till then table.remove(s.pings, i) end
    end
    for i = #soon, 1, -1 do
        local x = soon[i]
        local here = x.e.alive and not x.e.net.hidden
        if here or time.now > x.till then table.remove(soon, i) end
        if here then x.f() end
    end
    table_in -= dt
    for _, q in game.players do
        -- Wann er zuletzt verborgen war: Davor weiß hier niemand, wo er stand
        if q.e.net.hidden then q.unseen = time.now end
        q.alive = not q.s:dead()
        if not q.alive and q.back < 599 then q.back = math.max(0, q.back - dt) end
        if table_in <= 0 then
            local f = q.e.net
            -- Der Server hat ihn in die andere Mannschaft gesetzt
            if f.team and f.team ~= q.team then crew.switch(game, q, f.team) end
            q.kills, q.deaths, q.assists, q.points, q.damage = f.kills, f.deaths, f.assists, f.points, f.damage
            q.rating, q.gain = if f.rating > 0 then f.rating else nil, f.gain
        end
    end
    if table_in <= 0 then table_in = 0.2 end
    bounds.step(game, dt)
    ring.step(game, dt)
    loot.step(game, dt)
    if game.mode.show then game.mode.show(game) end
    if game.eyes then game.eyes.update(game, dt) end
end

-- Nachrichten -------------------------------------------------------------------
local function hear(name, f)
    net.on(`match_{name}`, function(_, ...)
        if follows() then f(...) end
    end)
end
local function once_here(e, f)
    if e.net.hidden then table.insert(soon, { e = e, f = f, till = time.now + 0.4 }) else f() end
end
hear("state", function(text)
    local s = wire.unpack(text)
    for _, x in s.pings do
        x.till, x.at = time.now + x.left, time.now - x.age
    end
    s.ran = 0
    -- Der Server spielt schon die nächste Partie der Reihe, oder eine andere als hier im Skript steht
    if s.plays ~= game.cfg.name and s.plays ~= "match" then game:change(s.plays) end
    game.s = s
end)
-- Der eigene Rucksack, dazu Magazin und Vorrat der Waffen, die er gerade nicht in der Hand hat
hear("bag", function(text)
    local p, b = game.me, wire.unpack(text)
    if not p or not loot.on(game) then return end
    -- Die Zeit läuft hier von selbst weiter
    p.bag = b
    local a = p.s.arms
    for name, x in b.guns or {} do
        local i = table.find(a.list, name)
        if i and i ~= a.at then a.mags[i], a.stock[i] = x[1], x[2] end
    end
end)
hear("event", function(name, text)
    local ev = wire.unpack(text)
    for k, v in ev do
        if type(v) == "string" and string.sub(v, 1, 1) == "@" then ev[k] = by_key(string.sub(v, 2)) end
    end
    emit(`match:{name}`, ev)
end)
hear("fire", function(e, slot, n, dir, spread)
    local s = shooter.of(e)
    if not s or s.led ~= "far" then return end
    once_here(e, function() far.shot(s, slot, n, dir, spread) end)
end)
hear("hurt", function(e, by, left_hp, amount, armour, zone, pos, dir, weapon)
    local _, s = of(e)
    if not s then return end
    local b = by_net(by)
    if s:dead() then return end
    s.f.hp, s.sure = left_hp, math.max(s.sure or 0, 0.15)
    s.u:interrupt("hurt")
    e:flinch(dir * 1.6 * clamp((amount + armour) / 60, 0.1, 0.8), pos)
    emit("hurt", {
        s = s, who = e, by = b and b.s, amount = amount, armour = armour, zone = if zone ~= "" then zone else nil,
        pos = pos, dir = dir, weapon = weapon,
    })
end)
hear("down", function(e, by, weapon, zone, far_off, dir, helped, back)
    local q, s = of(e)
    if not q then return end
    local b, assists = by_net(by), {}
    for key in string.gmatch(helped, "[^,]+") do
        table.insert(assists, by_key(key))
    end
    far.fall(s, dir, {})
    q.alive, q.back, q.streak = false, if back >= 600 then math.huge else back, 0
    if b and b ~= q then b.streak += 1 end
    zone = if zone ~= "" then zone else nil
    emit("down", {
        s = s, by = b and b.s, weapon = weapon, zone = zone, dist = far_off, dir = dir, pos = e.pos, assists = {},
    })
    emit("match:kill", {
        p = q, by = b, assists = assists, weapon = weapon, zone = zone, dist = far_off, dir = dir,
    })
end)
hear("up", function(e, yaw, kit, shield)
    local q, s = of(e)
    if not q then return end
    if (q.worn or "") ~= kit then game:dress(q, kit) end
    far.rise(s, yaw)
    s.s.shield = shield
    q.alive, q.back = true, 0
    if s.led == true then drive.fresh(s) end
    emit("match:spawn", { p = q })
end)
hear("trick", function(e, name, dir, pos, target, begins)
    local s = shooter.of(e)
    if not s or s.led ~= "far" or s:dead() then return end
    once_here(e, function()
        if begins then
            s.u:use(name, { sure = true, dir = dir, pos = pos, target = target, from = s:eye() })
        else
            s.u:release()
        end
    end)
end)
hear("buff", function(e, name, secs, on_)
    local s = shooter.of(e)
    if not s then return end
    if on_ then s.u:buff(name, { secs = if secs > 0 then secs else nil }) else s.u:unbuff(name) end
end)

return C
