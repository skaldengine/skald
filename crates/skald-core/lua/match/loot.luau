-- Beute: was herumliegt, hinlegen, aufheben, fallen lassen, und wohin Testspieler dafür gehen. Entschieden wird es beim
-- Server, die Dinge selbst sind geteilte Figuren mit der Marke `match_loot`. Was jemand trägt, steht in `bag`.
-- Beschreibung in docs/en/matches.md#loot
local shooter = require("skald/shooter")
local items = require("skald/match/items")
local bag = require("skald/match/bag")
local ring = require("skald/match/ring")
local bots = require("skald/match/loot/bots")
local hand = require("skald/match/loot/hand")
local wire = require("skald/match/wire")
local L = {
    -- Sekunden zwischen zwei Blicken auf den Boden, so nah hebt man im Gehen auf, so viel Hingeworfenes bleibt liegen
    beat = 0.15, touch = 1.1, most = 200,
}

function L.on(g) return items.on(g.cfg) end
function L.title(weapon) return shooter.arms.load(weapon).title end
local function decides(g) return shooter.decides and items.on(g.cfg) end

-- Was herumliegt ------------------------------------------------------------
-- x: { name, n, mag }. Gibt den Eintrag zurück: { e, name, n, mag, pos, shy, dropped }
function L.put(g, x, pos, o)
    o = o or {}
    local d = g.cfg.items[x.name]
    pos = v3(pos.x, world:ground(pos.x, pos.z, pos.y + 0.6), pos.z)
    local r = d.rot
    local e = world:spawn({
        model = d.model, scale = d.scale, pos = pos + UP * d.up, glow = d.glow, tags = { "match_loot" },
        rot = { r[1] + rand(0, 360), r[2], r[3] },
    })
    -- Ohne net.toml gibt es keine Felder, dann braucht sie auch niemand
    pcall(function() e.net.item, e.net.n = x.name, x.n end)
    local lie = { e = e, name = x.name, n = x.n, mag = x.mag, pos = pos, shy = o.shy, dropped = o.dropped }
    table.insert(g.lies, lie)
    if o.dropped then
        g.tossed = (g.tossed or 0) + 1
        -- Wo man wieder aufsteht, läge sonst bald alles voll
        for i, y in if g.tossed > L.most then g.lies else {} do
            if y.dropped then
                L.gone(g, i)
                break
            end
        end
    end
    return lie
end
function L.gone(g, i)
    local x = table.remove(g.lies, i)
    if x.dropped then g.tossed -= 1 end
    x.over = true
    if x.e.alive then x.e:remove() end
end
function L.clear(g)
    for i = #(g.lies or {}), 1, -1 do
        L.gone(g, i)
    end
    g.lies, g.tossed = {}, 0
end
-- Eine freie Stelle im Umkreis. Weit herum muss man von den Ankunftsorten aus hinkommen
local function spot(g, x, i)
    if x.radius <= 0 then return if i == 1 then x.pos else x.pos + dir_of(i * 137) * 0.5 end
    for _ = 1, 12 do
        local pos = x.pos + dir_of(rand(0, 360)) * (x.radius * math.sqrt(rand()))
        if x.radius <= 8 then
            if not nav.ready then return pos end
            pos = nav:spot(pos)
            if pos and nav:reach(x.pos, pos) then return pos end
        else
            pos = ring.stand(g, pos)
            if pos then return pos end
        end
    end
    return x.pos
end
-- Mit jeder Runde neu
function L.begin(g)
    L.clear(g)
    if not decides(g) then return end
    for _, x in g.cfg.loot do
        for i = 1, x.n do
            local name = items.draw(g.cfg, x.of, rand())
            local d, pos = g.cfg.items[name], spot(g, x, i)
            L.put(g, { name = name, n = d.n }, pos)
            -- Zu einer Waffe die Munition gleich daneben
            local feeds = if d.kind == "weapon" then items.ammo(g.cfg, d.weapon) else {}
            for k = 1, if #feeds > 0 then d.with else 0 do
                local f = g.cfg.items[feeds[1]]
                L.put(g, { name = f.name, n = f.n }, pos + dir_of(k * 80 + i * 50) * 0.45)
            end
        end
    end
end
-- Alles, was in der Nähe liegt, das Nächste zuerst: { e, name, n, pos, far }. Auch bei einem Mitspieler
function L.around(g, pos, r)
    local out = {}
    local function add(e, name, n, at)
        local far = dist(at, pos)
        if far < r and math.abs(at.y - pos.y) < 2 and g.cfg.items[name] then
            table.insert(out, { e = e, name = name, n = n, pos = at, far = far })
        end
    end
    if shooter.decides then
        for _, x in g.lies or {} do
            add(x.e, x.name, x.n, x.pos)
        end
    else
        for _, e in world:all("match_loot") do
            add(e, e.net.item, e.net.n, e.pos)
        end
    end
    table.sort(out, function(a, b) return a.far < b.far end)
    return out
end

-- Aufheben und hergeben --------------------------------------------------------
local function throw(g, p, x, a, far, shy)
    local from = if p.e.alive then p.e.pos else p.bag.pos
    local to = from + dir_of(a) * far
    if nav.ready then to = nav:walk(from, to) end
    L.put(g, x, to, { dropped = true, shy = shy })
end
local function pick(g, p, i, n)
    local x = g.lies[i]
    local old = bag.take(g, p, x.name, n, x.mag)
    x.n -= n
    if x.n <= 0 then L.gone(g, i) else pcall(function() x.e.net.n = x.n end) end
    if old then L.put(g, old, x.pos, { dropped = true, shy = p.key }) end
    emit("match:loot", { p = p, item = x.name, n = n, what = "taken" })
end
local function gather(g, p)
    local pos = p.e.pos
    -- Rückwärts, weil dabei etwas verschwinden kann
    for i = #g.lies, 1, -1 do
        local x = g.lies[i]
        if not x then continue end
        local far = dist(x.pos, pos)
        -- Was er hinwarf, hebt er erst wieder auf, wenn er weg war
        if x.shy == p.key and far > 2.5 then x.shy = nil end
        if far > L.touch or x.shy == p.key or math.abs(x.pos.y - pos.y) > 1.5 then continue end
        local n = bag.takes(g, p, x.name, x.n, false)
        if n > 0 then pick(g, p, i, n) end
    end
end
bots.pick = pick
-- Das Nächste, das er mit der Taste nehmen kann
local function nearest(g, p)
    local best, near
    for i, x in g.lies do
        local far = dist(x.pos, p.e.pos)
        if far > g.cfg.bag.reach or math.abs(x.pos.y - p.e.pos.y) > 1.5 or near and far >= near then continue end
        if bag.takes(g, p, x.name, x.n, true) > 0 then
            best, near = i, far
        end
    end
    return best
end
function L.grab(g, p)
    local i = nearest(g, p)
    if i then pick(g, p, i, bag.takes(g, p, g.lies[i].name, g.lies[i].n, true)) end
    return i ~= nil
end
function L.toss(g, p, name, n)
    if not decides(g) or not p.bag or not p.alive or p.s.held then return false end
    local x = bag.toss(g, p, name, n)
    if not x then return false end
    throw(g, p, x, p.s.s.yaw, 1, p.key)
    emit("match:loot", { p = p, item = x.name, n = x.n, what = "dropped" })
    return true
end
-- Wer fällt oder geht, lässt alles liegen
local function spill(g, p)
    if not p.bag then return end
    local all = bag.empty(g, p)
    for i, x in all do
        throw(g, p, x, i * 360 / #all, if #all > 1 then 0.8 else 0.3)
    end
end

-- Für die Leitung: als Text, und noch einmal ohne, was sich von selbst ändert, damit nur Neues geschickt wird
function L.pack(p)
    local b, a = p.bag, p.s.arms
    local guns = {}
    for i, name in a.list do
        if i ~= a.at then guns[name] = { a.mags[i], a.stock[i] } end
    end
    local out = { items = b.items, extra = b.extra, found = b.found, using = b.using, guns = guns }
    local text = wire.pack(out)
    if not b.using then return text, text end
    out.using = { item = b.using.item }
    return text, wire.pack(out)
end
function L.use(g, p, name) return p.bag ~= nil and decides(g) and bag.use(g, p, name) end

-- Jeden Schritt -------------------------------------------------------------------
function L.step(g, dt)
    if not items.on(g.cfg) or dt <= 0 then return end
    for _, p in g.locals do
        hand.keys(g, p)
    end
    if not shooter.decides or not g.lies then return end
    g.peek = (g.peek or 0) - dt
    local now = g.peek <= 0
    if now then g.peek = L.beat end
    local counts = g.s.phase == "live" or g.s.phase == "warmup"
    for _, p in g.players do
        bag.step(g, p, dt)
        if not counts or not p.bag or not p.alive or not p.e.alive then continue end
        local asks = p.s.using and not p.asked
        p.asked = p.s.using
        if asks and not p.s.ride and not p.bot then L.grab(g, p) end
        if not now or p.s.ride then continue end
        gather(g, p)
        if p.bot then bots.care(g, p) end
    end
end

-- Ziel eines Testspielers, nil = er braucht nichts von hier
function L.goal(g, p) return if decides(g) and g.lies then bots.goal(g, p) else nil end

-- Für `game:use("bandage")` und `game:toss("bandage", 1)`, auch über die Leitung. `p`: wer vor diesem Bildschirm
function L.setup(G)
    function G:use(name, p)
        if self.ask then return self.ask("use", name) end
        p = p or self.me
        return p ~= nil and L.use(self, p, name)
    end
    function G:toss(name, n, p)
        if self.ask then return self.ask("toss", name, n or 1) end
        p = p or self.me
        return p ~= nil and L.toss(self, p, name, n or 1)
    end
end
local function now()
    local g = require("skald/match").now
    return if g and decides(g) then g else nil
end
on("match:spawn", function(ev)
    local g = now()
    if g then bag.fresh(g, ev.p) end
end)
-- Wer dazukommt, steht schon
on("match:join", function(ev)
    local g = now()
    if g and ev.p.alive then bag.fresh(g, ev.p) end
end)
on("match:kill", function(ev)
    local g = now()
    if g then spill(g, ev.p) end
end)
on("match:leave", function(ev)
    local g = now()
    if g and g.lies then spill(g, ev.p) end
end)

return L
