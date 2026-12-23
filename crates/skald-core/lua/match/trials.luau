-- Zweikämpfe für `skald balance`: Testspieler gegeneinander, ohne Bild und so schnell es geht. Läuft statt des Skripts
-- der Szene. Auftrag in `store.trial`, Ergebnis in `store.result`, fertig bei `store.finished`.
local shooter = require("skald/shooter")
local gunner = require("skald/ai/gunner")
local arms = require("skald/arms")
local T = store.trial
shooter.quiet = true

-- Geänderte Werte: { weapon, path = { "spread", "aim" }, value }
for _, x in T.change or {} do
    local raw = data(`weapons/{x.weapon}`)
    local at = raw
    for i = 1, #x.path - 1 do
        at[x.path[i]] = at[x.path[i]] or {}
        at = at[x.path[i]]
    end
    at[x.path[#x.path]] = x.value
    arms.define(x.weapon, raw)
end

-- Ganze Partien ------------------------------------------------------------
local game
local function start_match()
    local match = require("skald/match")
    local cfg = data(`matches/{T.match}`)
    cfg.warmup, cfg.freeze, cfg.pause = 0, 0.5, 0.5
    for k, v in T.rules or {} do
        cfg[k] = v
    end
    game = match.new(cfg)
    game:fill({ level = T.level })
    game:begin()
end
local tally = { weapons = {}, games = 0, wins = {}, secs = 0 }
local function weapon(n)
    local w = tally.weapons[n]
    if not w then
        w = { kills = 0, dist = 0, shots = 0, hits = 0, head = 0 }
        tally.weapons[n] = w
    end
    return w
end
on("fire", function(ev)
    local w = weapon(ev.weapon)
    w.shots += #ev.dirs
    for _, hits in ev.hits do
        for _, h in hits do
            if h.zone then
                w.hits += 1
                break
            end
        end
    end
end)
on("down", function(ev)
    if not ev.by or ev.by == ev.s then return end
    local w = weapon(ev.weapon or "?")
    w.kills += 1
    w.dist += ev.dist
    if ev.zone == "head" then w.head += 1 end
end)
on("match:win", function(ev)
    if not T.match or not ev.over and game.cfg.rounds > 1 then return end
    tally.games += 1
    tally.secs += game.s.ran
    local k = ev.team or "draw"
    tally.wins[k] = (tally.wins[k] or 0) + 1
end)

-- Zweikämpfe --------------------------------------------------------------
local a, b
local places = {}
-- Zwei Stellen, die sich sehen, ungefähr so weit auseinander wie verlangt
local function find_places(d)
    local list = {}
    local mid = T.mid and v3(table.unpack(T.mid)) or v3()
    for _ = 1, 1500 do
        local p = nav:random(mid, 60)
        -- Nicht jeder Wurf trifft das Netz
        local q = p and nav:random(p, d * 1.15)
        if q and math.abs(dist(p, q) - d) < math.max(0.8, d * 0.12) and math.abs(p.y - q.y) < 2.5 then
            if nav:sees(p + v3(0, 1.5, 0), q + v3(0, 1.5, 0)) then table.insert(list, { p, q }) end
        end
        if #list >= 24 then break end
    end
    return list
end
local function place(s, at, to, turn)
    s:respawn(at, yaw_to(at, to) + turn)
    s.s.shield = 0
end
local out = { duels = {}, weapons = tally.weapons, tally = tally }
local first_shot
on("fire", function() first_shot = first_shot or time.now end)
local job, round, began = 1, 0, 0
local function next_duel()
    local j = T.jobs[job]
    if not j then
        store.result, store.finished = out, true
        return
    end
    if round == 0 then
        a:equip({ weapons = { j.a } })
        b:equip({ weapons = { j.b } })
        j.got = { a = j.a, b = j.b, dist = j.dist, win_a = 0, win_b = 0, draw = 0, secs_a = {}, secs_b = {} }
        table.insert(out.duels, j.got)
        places[j.dist] = places[j.dist] or find_places(j.dist)
    end
    if #places[j.dist] == 0 then
        j.got.none = true
        job, round = job + 1, 0
        return next_duel()
    end
    round += 1
    if round > j.rounds then
        job, round = job + 1, 0
        return next_duel()
    end
    local x = places[j.dist][math.random(#places[j.dist])]
    local p, q = x[1], x[2]
    if round % 2 == 0 then p, q = q, p end
    place(a, p, q, rand(-25, 25))
    place(b, q, p, rand(-25, 25))
    began, first_shot = time.now, nil
    -- Beide wissen voneinander, sonst misst man das Suchen
    a.e:tell(b.e, b.e.pos, 0.5)
    b.e:tell(a.e, a.e.pos, 0.5)
end
local function duel()
    local got = T.jobs[job] and T.jobs[job].got
    if not got then return end
    local da, db = a:dead(), b:dead()
    if da or db then
        local secs = time.now - (first_shot or began)
        if da and db then
            got.draw += 1
        elseif da then
            got.win_b += 1
            table.insert(got.secs_b, secs)
        else
            got.win_a += 1
            table.insert(got.secs_a, secs)
        end
        next_duel()
    elseif time.now - began > (T.limit or 20) then
        got.draw += 1
        next_duel()
    end
end

-- Nur aus den Dateien: Sekunden bis zum Sieg, wenn alles trifft. −1 = so weit reicht sie nicht
local function table_only()
    local far, rows = { 2, 5, 10, 15, 25, 40, 60 }, {}
    for _, n in arms.all() do
        local w, cells = arms.load(n), {}
        if w.kind == "none" then continue end
        for i, d in far do
            local t, hits = arms.kill_time(w, d, { hp = 100, armour = 0 })
            cells[i] = if t < math.huge then { t, hits } else { -1, 0 }
        end
        table.insert(rows, { name = n, cells = cells })
    end
    store.result, store.finished = { distance = far, rows = rows }, true
end

function start()
    if T.table then return table_only() end
    if not nav.ready then error("skald balance: the scene needs a [nav] table, so that bots can walk", 0) end
    if T.match then return start_match() end
    local function one(name, team)
        local e = world:spawn({ character = T.character, name = name, pos = nav:random(v3(), 20) or v3() })
        local s = shooter.new(e, table.clone(T.stats or {}))
        s.team, s.f.team = team, team
        gunner.new(s, { level = T.level })
        return s
    end
    a, b = one("a", "a"), one("b", "b")
    next_duel()
end
function tick(dt)
    if store.finished then return end
    if game then
        game:update(dt)
        if tally.games >= T.games then
            store.result, store.finished = out, true
            return
        end
        if game.s.phase == "over" and game.s.clock <= 0 then
            for _, p in table.clone(game.players) do
                game:leave(p)
            end
            start_match()
        end
    elseif a then
        duel()
    end
    shooter.update(dt)
end
