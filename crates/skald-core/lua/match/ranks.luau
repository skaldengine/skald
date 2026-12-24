-- Rangliste über Partien hinweg: Wertung nach Elo, auch für Mannschaften und jeden gegen jeden, dazu Siege, Abschüsse
-- und Serien. Liegt in `store.ranks`, dort wo entschieden wird. Beschreibung in docs/en/matches.md#a-ranking
local shooter = require("skald/shooter")
local match = require("skald/match")
local R = {}
local DEFAULT = {
    -- Name der Liste, höchster Gewinn einer Partie, Wertung am Anfang. Die ersten `new` Partien zählen doppelt
    board = "all", k = 32, first = 1000, new = 10,
    -- Zählen Siege gegen Testspieler? Wie viel der Partie jemand dabei sein muss, wie viele die Liste behält
    bots = true, least = 0.35, most = 1000,
}
-- Was Testspieler wert sind
R.levels = { easy = 800, normal = 1000, hard = 1200, master = 1400 }

-- Woran jemand wiedererkannt wird. nil: zählt nicht
function R.who(p) return if p.bot then nil else p.name end

local function lists(board)
    local all = store.ranks or {}
    all[board] = all[board] or { matches = 0, people = {} }
    return all, all[board]
end
-- Nur nachsehen: Eine Liste, die es noch nicht gibt, entsteht davon nicht
local function people(board)
    local all = store.ranks
    return all and all[board] and all[board].people or {}
end
local function better(a, b)
    if a.rating ~= b.rating then return a.rating > b.rating end
    if a.wins ~= b.wins then return a.wins > b.wins end
    return a.name < b.name
end
-- Alle der Liste, der Beste zuerst: place, name, rating, best, games, wins, kills, deaths, assists, run
function R.top(n, board)
    local out = {}
    for name, x in people(board or "all") do
        x = table.clone(x)
        x.name = name
        table.insert(out, x)
    end
    table.sort(out, better)
    for i, x in out do
        x.place = i
    end
    if n and #out > n then return table.move(out, 1, n, 1, {}) end
    return out
end
function R.of(name, board)
    for _, x in R.top(nil, board) do
        if x.name == name then return x end
    end
    return nil
end
-- Einen vergessen, oder ohne Namen die ganze Liste
function R.forget(name, board)
    local all, l = lists(board or "all")
    if name then l.people[name] = nil else all[board or "all"] = nil end
    store.ranks = all
end

-- Rechnen --------------------------------------------------------------------
local function expect(own, other) return 1 / (1 + 10 ^ ((other - own) / 400)) end
-- Seiten { rating, wins, score, won } → Gewinn je Seite zwischen −1 und 1, jede gegen jede
function R.gains(sides)
    local out = {}
    for i, a in sides do
        local sum = 0
        for j, b in sides do
            if i == j then continue end
            local won = 0.5
            if a.won ~= b.won then
                won = if a.won then 1 else 0
            elseif a.wins ~= b.wins then
                won = if a.wins > b.wins then 1 else 0
            elseif a.score ~= b.score then
                won = if a.score > b.score then 1 else 0
            end
            sum += won - expect(a.rating, b.rating)
        end
        out[i] = sum / math.max(#sides - 1, 1)
    end
    return out
end

local function value(p)
    if not p.bot then return p.rating end
    local l = p.bot.level
    return R.levels[if type(l) == "table" then l.base or "normal" else l] or R.levels.normal
end
local function look(g, p)
    local id = R.who(p)
    if not id then return end
    local x = people(g.ranks.board)[id]
    p.rating = x and x.rating or g.ranks.first
end

-- Eine Partie ist zu Ende
local function book(g, l, id, gain, won, p)
    local r = g.ranks
    local x = l.people[id]
        or { rating = r.first, best = r.first, games = 0, wins = 0, kills = 0, deaths = 0, assists = 0, run = 0 }
    local change = math.round(gain * r.k * (if x.games < r.new then 2 else 1))
    x.rating = math.max(0, x.rating + change)
    x.best = math.max(x.best, x.rating)
    x.games += 1
    x.last = l.matches
    x.run = if won then x.run + 1 else 0
    if won then x.wins += 1 end
    x.kills += p.kills
    x.deaths += p.deaths
    x.assists += p.assists
    l.people[id] = x
    p.rating, p.gain = x.rating, change
    return { p = p, name = id, rating = x.rating, gain = change }
end
local function shorten(l, most)
    local all = {}
    for name, x in l.people do
        table.insert(all, { name = name, last = x.last or 0 })
    end
    if #all <= most then return end
    table.sort(all, function(a, b) return if a.last == b.last then a.name < b.name else a.last < b.last end)
    for i = 1, #all - most do
        l.people[all[i].name] = nil
    end
end
-- Alle Gegner sind fort: Ihre Seiten zählen als die letzten, sonst schützte Gehen vor der Niederlage
local function deserted(g, sides)
    local r, by = g.ranks, {}
    for _, x in r.gone do
        if sides[1].name == x.side then continue end
        local t = by[x.side] or { sum = 0, n = 0 }
        t.sum, t.n = t.sum + (x.p.rating or r.first), t.n + 1
        by[x.side] = t
    end
    for name, t in by do
        table.insert(sides, { name = name, rating = t.sum / t.n, people = {}, won = false, wins = -1, score = -1 })
    end
end
local function finish(g, winner)
    local r, s = g.ranks, g.s
    local span = math.max(s.ran - r.began, 0.01)
    local sides, at = {}, {}
    for _, name in g:sides() do
        local sum, n, people = 0, 0, {}
        for _, p in g.players do
            if g:side(p) ~= name or p.bot and not r.bots then continue end
            local v = value(p)
            if v then
                sum += v
                n += 1
            end
            local id = R.who(p)
            local part = (s.ran - math.max(r.at[p.key] or 0, r.began)) / span
            if id and part >= r.least then
                table.insert(people, { id = id, p = p })
                r.gone[id] = nil
            end
        end
        if n > 0 then
            table.insert(sides, {
                name = name, rating = sum / n, people = people, won = name == winner, wins = s.wins[name] or 0,
                score = s.score[name] or 0,
            })
            at[name] = #sides
        end
    end
    if #sides == 1 then deserted(g, sides) end
    if #sides < 2 then return end
    local all, l = lists(r.board)
    l.matches += 1
    local out = {}
    for i, gain in R.gains(sides) do
        for _, x in sides[i].people do
            table.insert(out, book(g, l, x.id, gain, sides[i].won, x.p))
        end
    end
    -- Wer vorher ging, hat verloren, gleich wie es für die anderen ausging
    for id, x in r.gone do
        local sum, n = 0, 0
        for _, o in sides do
            if o.name ~= x.side then
                sum -= expect(x.p.rating or r.first, o.rating)
                n += 1
            end
        end
        if n > 0 then table.insert(out, book(g, l, id, sum / n, false, x.p)) end
    end
    r.gone = {}
    if #out == 0 then return end
    shorten(l, r.most)
    store.ranks = all
    emit("match:ranked", { changes = out, board = r.board })
end

-- Ab jetzt zählen die Partien dieses Spiels. o: { board, k, first, new, bots, least, most }
function R.start(g, o)
    local r = table.clone(DEFAULT)
    for k, v in o or {} do
        if DEFAULT[k] == nil then error(`ranks.start: unknown option '{k}'`, 0) end
        r[k] = v
    end
    r.at, r.gone, r.began = {}, {}, g.s.ran
    g.ranks = r
    for _, p in g.players do
        look(g, p)
    end
end
local function now()
    local g = shooter.decides and match.now
    return g and g.ranks and g
end
on("match:join", function(ev)
    local g = now()
    if not g then return end
    g.ranks.at[ev.p.key] = g.s.ran
    look(g, ev.p)
end)
on("match:leave", function(ev)
    local g = now()
    local id = g and R.who(ev.p)
    if not id or not table.find({ "freeze", "live", "after" }, g.s.phase) then return end
    -- Nur kurz hereingesehen
    local r = g.ranks
    if g.s.ran - math.max(r.at[ev.p.key] or 0, r.began) < 20 then return end
    r.gone[id] = { p = ev.p, side = g:side(ev.p) }
end)
on("match:phase", function(ev)
    local g = now()
    if not g or not (ev.phase == "warmup" or ev.phase == "freeze" and ev.round == 1) then return end
    g.ranks.began, g.ranks.gone = g.s.ran, {}
    for _, p in g.players do
        p.gain = nil
    end
end)
on("match:win", function(ev)
    local g = now()
    if g and ev.over then finish(g, ev.team) end
end)

return R
