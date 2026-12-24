-- Wer auffällt: Der Server rechnet alles selbst, deshalb kann niemand weiter laufen oder öfter schießen, als er darf.
-- Ein Programm kann aber besser zielen als ein Mensch. Hier wird nur gezählt und gemeldet, nie jemand hinausgeworfen.
-- Kostet nichts, solange `online.new` kein `fair` bekommt. Beschreibung in docs/en/matches.md#who-stands-out
local net = require("skald/net")
local arms = require("skald/arms")
local shooter = require("skald/shooter")
-- Ab `least` Schüssen, Treffern, Siegen zählt der Anteil. turn: Grad in einem Augenblick, denied: Eingaben je Minute
local DEFAULT = {
    shots = 80, hits = 0.75, marks = 30, heads = 0.6, kills = 6, snaps = 0.5, turn = 50, denied = 240,
}
local F = { game = nil, limits = DEFAULT }
local BACK = 0.12 -- Sekunden: So lang ist ein Augenblick
local KEPT = 400 -- Nach so vielen Schüssen zählt das Frühere nur noch halb
local tally, past, known = {}, {}, {}
local minute = 0

local function of(p)
    local t = tally[p.key]
    if not t then
        t = {
            name = p.name, shots = 0, hits = 0, heads = 0, kills = 0, snaps = 0, denied = 0, base = nil, mark = -1,
            trail = {}, why = {},
        }
        tally[p.key] = t
    end
    return t
end
-- Nur Waffen, bei denen ein Schuss einmal trifft oder nicht. Schrot und Klingen sagen nichts übers Zielen
local function single(weapon)
    if not weapon then return false end
    if known[weapon] == nil then
        -- Es kann auch eine Fähigkeit sein
        local ok, w = pcall(arms.load, weapon)
        known[weapon] = ok and w.kind == "ray" and w.pellets == 1
    end
    return known[weapon]
end
local function person(s)
    local p = F.game and shooter.decides and s and s.p
    return if p and not p.bot then p else nil
end
local function tell(p, t, why, text)
    if t.why[why] then return end
    t.why[why] = text
    print(`match: {p.name} stands out: {text}`)
    emit("match:suspect", { p = p, why = why, text = text })
end
local function percent(n, of_) return `{math.floor(n / of_ * 100 + 0.5)} %` end
local function weigh(p, t)
    local l = F.limits
    if t.shots >= l.shots and t.hits >= t.shots * l.hits then
        tell(p, t, "hits", `{percent(t.hits, t.shots)} of {math.floor(t.shots)} shots hit`)
    end
    if t.hits >= l.marks and t.heads >= t.hits * l.heads then
        tell(p, t, "heads", `{percent(t.heads, t.hits)} of {math.floor(t.hits)} hits are in the head`)
    end
    if t.kills >= l.kills and t.snaps >= t.kills * l.snaps then
        tell(p, t, "snaps", `{percent(t.snaps, t.kills)} of {math.floor(t.kills)} kills right after a jerk of the view`)
    end
end

-- limits: was anders sein soll als DEFAULT
function F.start(g, limits)
    F.game, F.limits, tally, past, minute = g, table.clone(DEFAULT), {}, {}, 0
    for k, v in limits or {} do
        if DEFAULT[k] == nil then error(`online.new: fair: unknown option '{k}'`, 0) end
        F.limits[k] = v
    end
end
function F.stop() F.game = nil end

-- Uhren: Kommt der Server selbst nicht nach, werden bei allen Eingaben abgewiesen, dann sagt es nichts über einen
local function clocks(g)
    local over, people = {}, 0
    for _, p in g.players do
        if p.bot or not p.net or p.net == net.me then continue end
        local t, n = of(p), net.stats(p.net).denied or 0
        people += 1
        t.denied = if t.base then math.max(0, n - t.base) else 0
        if t.denied >= F.limits.denied then table.insert(over, p) end
        t.base = n
    end
    if #over > 1 and #over * 2 >= people then return end
    for _, p in over do
        local t = of(p)
        tell(p, t, "clock", `asked for more time than had passed, {t.denied} inputs within a minute`)
    end
end
-- Einmal je Schritt, nach den Schüssen: Wohin jeder eben noch blickte
function F.step(g, dt)
    if g ~= F.game or dt <= 0 then return end
    for _, p in g.players do
        if p.bot or not p.alive then continue end
        local trail = of(p).trail
        table.insert(trail, { t = time.now, yaw = p.s.s.yaw })
        while time.now - trail[1].t > BACK do
            table.remove(trail, 1)
        end
    end
    if not net.online then return end
    minute += dt
    if minute >= 60 then
        minute = 0
        clocks(g)
    end
end
local function jerk(t, yaw)
    local most = 0
    for _, x in t.trail do
        if time.now - x.t <= BACK then most = math.max(most, math.abs((yaw - x.yaw + 180) % 360 - 180)) end
    end
    return most
end

on("fire", function(ev)
    local p = person(ev.s)
    if not p or not single(ev.weapon) then return end
    local t = of(p)
    t.shots += 1
    if t.shots >= KEPT then
        for _, k in { "shots", "hits", "heads", "kills", "snaps" } do
            t[k] /= 2
        end
    end
    weigh(p, t)
end)
on("hurt", function(ev)
    local p = person(ev.by)
    if not p or ev.by == ev.s or not single(ev.weapon) then return end
    local t = of(p)
    -- Durch zwei hindurch ist auch nur ein Treffer
    if t.mark == p.s.arms.shots then return end
    t.mark = p.s.arms.shots
    t.hits += 1
    if ev.zone == "head" then t.heads += 1 end
end)
on("match:kill", function(ev)
    local p = ev.by and person(ev.by.s)
    if not p or p == ev.p or not single(ev.weapon) then return end
    local t = of(p)
    t.kills += 1
    if jerk(t, p.s.s.yaw) >= F.limits.turn then t.snaps += 1 end
    weigh(p, t)
end)
on("match:leave", function(ev)
    local t = F.game and tally[ev.p.key]
    if not t then return end
    -- Wer auffiel, bleibt im Bericht, auch wenn er geht
    if next(t.why) then table.insert(past, t) end
    tally[ev.p.key] = nil
end)

-- Alle Menschen und alle, die auffielen: { name, shots, hits, heads, kills, snaps, denied, why = { Grund → Satz } }
function F.report()
    local out = {}
    local function add(t)
        table.insert(out, {
            name = t.name, shots = math.floor(t.shots), hits = math.floor(t.hits), heads = math.floor(t.heads),
            kills = math.floor(t.kills), snaps = math.floor(t.snaps), denied = t.denied, why = table.clone(t.why),
        })
    end
    for _, t in tally do
        add(t)
    end
    for _, t in past do
        add(t)
    end
    table.sort(out, function(a, b) return a.name < b.name end)
    return out
end

return F
