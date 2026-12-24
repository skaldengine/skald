-- Partie über die Leitung, die Seite, die entscheidet: Leute kommen und gehen, Testspieler füllen auf, und was
-- geschieht, wird den anderen gesagt. Ohne Verbindung läuft dasselbe, nur hört niemand zu.
local net = require("skald/net")
local match = require("skald/match")
local drive = require("skald/match/drive")
local wire = require("skald/match/wire")
local veil = require("skald/match/veil")
local crew = require("skald/match/crew")
local loot = require("skald/match/loot")
local gear = require("skald/match/gear")
local S = {}
local game, opts
local told, sent, since, queue = {}, {}, 0, {}

local function active() return game ~= nil and net.server end

-- Leute --------------------------------------------------------------------
local function enter(p)
    if p.figure or opts.watch and p == net.me then return end
    -- Wer ihm Platz macht, ist schon weg, gemeldet wird es erst danach
    game:prune()
    local mine = p == net.me
    local o = {
        key = `p{p.id}`, name = p.name, player = mine, bot = p.bot, level = opts.level, seed = p.id,
    }
    if mine then
        o.team, o.loadout = opts.team, opts.loadout
        if not net.online and opts.name then o.name = opts.name end
    end
    -- Wer eben noch dabei war, spielt weiter, wo er war
    local was = if p.bot then nil else crew.known(p.name)
    if was then o.loadout = was.loadout end
    if not p.bot and not o.team then o.team = crew.side(game, was and was.team) end
    local q = game:join(o)
    q.net, q.login = p, p.name
    if not p.bot then
        q.s.led = true
        crew.back(game, q)
    end
    p.figure = q.e
    S.fields(q)
    if mine then opts.mine(q) end
    since = 9
end
local function of(p)
    for _, q in game.players do
        if q.net == p then return q end
    end
    return nil
end
-- So viele Testspieler, dass jede Mannschaft voll ist. Kommt ein Mensch, geht einer
local wait, short_of = 0, nil
local function people(dt)
    wait -= dt
    if wait > 0 then return end
    wait = 0.25
    -- Hat das Spiel jemandem die Figur genommen, kommt er mit einer neuen wieder
    for _, p in net.players do
        if not p.figure and (p.bot or p.here) and not of(p) then enter(p) end
    end
    if opts.bots == false then return end
    local teams = #game.cfg.teams
    -- Wo niemand wieder aufsteht, geht mitten in der Runde kein Testspieler, der noch steht: Seine Seite verlöre einen
    local stays = game.mode.once and game.s.phase == "live"
    local over, short = nil, #game.players < game.cfg.size * math.max(teams, 1)
    for _, q in game.players do
        local n = if teams > 0 then game:size(q.team) else #game.players
        if q.bot and n > game.cfg.size and not q.s.carries and not (stays and q.alive) then over = q end
    end
    if over then
        net.kick(over.net)
    elseif short then
        for _ = #game.players + 1, game.cfg.size * math.max(teams, 1) do
            if not net.add_bot(match.names[(game.count + #net.players) % #match.names + 1]) then
                -- Sonst spielten hier vier gegen vier, wo acht gegen acht steht, und niemand wüsste, warum
                if short_of ~= game.cfg.name then
                    short_of = game.cfg.name
                    print(`match: {game.cfg.name} wants {game.cfg.size * math.max(teams, 1)} players, but `
                        .. `net.toml has room for {#net.players}. Raise players there`)
                end
                break
            end
        end
    end
end
function S.start(g, o)
    game, opts, told, sent, since, queue, wait, short_of = g, o, {}, {}, 9, {}, 0, nil
    veil.start(g)
    crew.start()
    for _, p in net.players do
        enter(p)
    end
end
net.on("join", function(p)
    if active() then enter(p) end
end)
net.on("leave", function(p)
    local q = active() and of(p)
    if q then
        crew.keep(game, q)
        game:leave(q)
    end
    drive.views[p.id] = nil
end)
on("match:leave", function(ev)
    if active() then told[ev.p.key], sent[ev.p.key] = nil, nil end
end)

-- Was jeder sieht ----------------------------------------------------------
function S.fields(q)
    local s, a = q.s, q.s.arms
    local new = {
        team = q.team, kit = q.worn or "", down = s:dead(), held = s.held or false, health = math.ceil(s.f.hp),
        armour = math.ceil(s.s.armour), kills = q.kills, deaths = q.deaths, assists = q.assists, points = q.points,
        damage = math.floor(q.damage), rating = q.rating or 0, gain = q.gain or 0, busy = s.busy or false,
        arms = if loot.on(game) then gear.text(s) else "",
    }
    if q.bot then
        new.duck = s.s.duck
        for k, v in drive.look(s, { aim = a.aim > 0.4 }, s.s.yaw + a.rx, s.s.pitch + a.ry) do
            new[k] = v
        end
    end
    local old, f = told[q.key] or {}, q.e.net
    for k, v in new do
        if old[k] ~= v then f[k] = v end
    end
    -- Ein leeres Feld steht in keiner Tabelle, deshalb eigens
    local r = if s.leaving then nil else s.ride
    new.car = r and r.shared and r.e.id or nil
    if old.car ~= new.car or r and old.place ~= s.place then
        f.ride, f.seat = if new.car then r.e else nil, s.place or 0
    end
    new.place = s.place
    told[q.key] = new
end

-- Stand der Partie: Zeichen sieht nur die eigene Mannschaft. ALL: für alle, die nur zusehen
local ALL = "*"
local function stand(team)
    local s = table.clone(game.s)
    s.pings, s.ran, s.mode = {}, nil, if team == ALL then game.s.mode else veil.mode(team)
    for _, x in game.s.pings do
        if x.team == team then
            table.insert(s.pings, {
                by = x.by, team = x.team, pos = x.pos, kind = x.kind, left = x.till - time.now, age = time.now - x.at,
            })
        end
    end
    return s
end
local function state(now)
    local text = {}
    local function post(p, key, team)
        if not text[team] then
            local s = stand(team)
            text[team] = wire.pack(s)
            -- Eine Uhr, die nur läuft, ist nichts Neues
            s.clock = 0
            if s.ring then
                s.ring = table.clone(s.ring)
                s.ring.left = 0
            end
            for _, x in s.pings do
                x.left, x.age = 0, 0
            end
            text[team .. "?"] = wire.pack(s)
        end
        if now or sent[key] ~= text[team .. "?"] then
            sent[key] = text[team .. "?"]
            net.send_to(p, "match_state", text[team])
        end
    end
    for _, q in game.players do
        if q.net and not q.bot and q.net ~= net.me then post(q.net, q.key, q.team) end
    end
    for _, p in net.watchers do
        post(p, `w{p.id}`, ALL)
    end
end
-- Jedem sein Rucksack, wenn sich darin etwas änderte. Was andere tragen, erfährt niemand
local function bags()
    for _, q in if loot.on(game) then game.players else {} do
        if q.bot or not q.bag or not q.net or q.net == net.me then continue end
        local text, plain = loot.pack(q)
        if q.bag.told ~= plain then
            q.bag.told = plain
            net.send_to(q.net, "match_bag", text)
        end
    end
end
-- Nach jedem Schritt: Felder immer, der Stand fünfmal je Sekunde, Ereignisse nach dem Stand
function S.flush(dt)
    people(dt)
    crew.step(game, dt)
    for _, q in game.players do
        S.fields(q)
    end
    veil.step(dt)
    since += dt
    if not net.online then
        queue = {}
        return
    end
    if since > 0.2 or #queue > 0 then
        S.beat = (S.beat or 0) + since
        local full = since > 5 or S.beat > 1 or #queue > 0
        if full then S.beat = 0 end
        state(full)
        bags()
        since = 0
    end
    for _, x in queue do
        for _, q in game.players do
            local p = q.net
            if q.bot or not p or p == net.me then continue end
            if not x.team or x.team == q.team then net.send_to(p, "match_event", x.name, x.text) end
        end
        local seen = if x.team then {} else net.watchers
        if #seen > 0 then net.send_to(seen, "match_event", x.name, x.text) end
    end
    queue = {}
end
for _, name in { "phase", "win", "zone", "flag", "bomb", "score", "ping", "ring", "place" } do
    on(`match:{name}`, function(ev)
        if not active() or not net.online then return end
        local out = table.clone(ev)
        for k, v in out do
            -- Mitspieler gehen als ihr Schlüssel hinüber
            if type(v) == "table" and v.key and v.s then out[k] = "@" .. v.key end
        end
        local team = if name == "ping" and ev.p.team ~= "" then ev.p.team else ev.only
        table.insert(queue, { name = name, text = wire.pack(out), team = team })
    end)
end

require("skald/match/hits")(active)

-- Was Mitspieler wollen ------------------------------------------------------
net.on("match_view", function(p, third, left) drive.views[p.id] = { third = third, left = left } end)
net.on("match_ping", function(p, pos, kind)
    local q = active() and of(p)
    if q and q.alive and dist(pos, q.e.pos) < 150 then
        game:ping(q, pos, if table.find({ "go", "danger", "enemy", "item" }, kind) then kind else "go")
    end
end)
net.on("match_watch", function(p, whom)
    if active() then veil.watch(of(p), whom and of(whom)) end
end)
net.on("match_kit", function(p, name)
    local q = active() and of(p)
    if q then game:equip(q, name) end
end)
net.on("match_use", function(p, name)
    local q = active() and of(p)
    if q then loot.use(game, q, name) end
end)
net.on("match_toss", function(p, name, n)
    local q = active() and of(p)
    if q then loot.toss(game, q, name, n) end
end)

return S
