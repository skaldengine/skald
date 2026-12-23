-- Fertige Figuren: Wache, Nahkämpfer, Schütze, Tier, Rudel, Bewohner, Händler. Jede ist nur eine Liste aus `parts` mit
-- guten Zahlen. `o.options` und `o.fight` ergänzen eigene Möglichkeiten, `o.drop` nimmt welche weg.
local squad = require("skald/ai/squad")
local parts = require("skald/ai/parts")
local frame = require("skald/ai/frame")
local M = { boss = require("skald/ai/boss") }

local function longest(attacks)
    local far = 0
    for _, a in attacks do
        far = math.max(far, a.reach[2])
    end
    return far
end
-- Angaben, die gelten, wenn nichts anderes dasteht
local function with(o, more)
    local out = table.clone(more)
    for k, v in o do
        out[k] = v
    end
    return out
end

-- o: { team, route = {…} oder post, yaw, hp, attacks = {…}, squad, speed }
function M.melee(e, o)
    local far = longest(o.attacks)
    local speed = o.speed or 4.4
    local ring = o.ring or { far + 0.6, far + 2.6 }
    local press = parts.close_in({ reach = far * 0.95, speed = speed, walk = o.stalk })
    -- Wer keine Marke hat, bleibt draußen im Kreis statt sich vorzudrängen
    local want = press.want
    press.want = function(me)
        local d = parts.foe_dist(me)
        local s, why = want(me)
        if d < ring[2] and not squad.ask(me, me.foe.who, "melee", 3 - d) then return 0, "waits for a turn" end
        if d < ring[2] and s > 0 then return 0.8, "has the turn" end
        return s, why
    end
    local fight = frame.fight({
        parts.strike(o.attacks, { combo = o.combo, rest = o.rest }),
        press,
        parts.circle({ range = ring, flank = o.flank }),
        parts.retreat({ below = o.retreat or 0.25 }),
        parts.flank({ range = { ring[1], ring[2] + 2 }, reach = far, speed = speed }),
    }, o)
    local list = { frame.duty(o), parts.investigate(), parts.search(), parts.fall_back(), fight }
    return frame.base(e, o, "melee", { fov = 130, range = 26 }, list)
end

-- Wie ein Nahkämpfer. Mit help = "alarm" läuft er allein erst zur Glocke
function M.guard(e, o)
    local me = M.melee(e, o)
    me.kind = "guard"
    return me
end

-- o: { arrow = Modell, bow = { clip, damage, speed, from, range = {8, 30}, every = {2, 3.5} }, stay, cover, duck }
function M.archer(e, o)
    -- Wer sich versteckt, sieht ihn eine Weile nicht und weiß doch, wo er ist
    if o.cover then o = with(o, { lose = 9 }) end
    local b = o.bow or {}
    local fight = { parts.shoot(b, o), parts.take_position(b, o), parts.keep_watch() }
    if o.cover then table.insert(fight, parts.use_cover(b, o)) end
    local list = {
        frame.duty(o),
        parts.investigate({ stay = o.stay }),
        parts.fall_back(),
        frame.fight(fight, o),
    }
    if not o.stay then table.insert(list, parts.search()) end
    local me = frame.base(e, o, "archer", { fov = 120, range = 36 }, list)
    me.ranged, me.stay = true, o.stay
    return me
end

local NOSE = { fov = 200, range = 20, hear = 1.6, close = 3 }

-- Tier: lauert, weicht zurück, flieht verletzt. o: { attacks, home, roam = 14, brave = 0.35 }
function M.beast(e, o)
    local far = longest(o.attacks)
    local speed = o.speed or 6
    local fight = frame.fight({
        parts.strike(o.attacks, { combo = 1, rest = o.rest or { 1.2, 3 } }),
        parts.close_in({ reach = far * 0.9, speed = speed, walk = 3, walk_below = 3 }),
        parts.circle({ range = o.ring or { far + 1, far + 4 }, flank = 1.2, speed = 2.4 }),
    }, o)
    return frame.base(e, o, "beast", NOSE, {
        parts.roam({ home = o.home, radius = o.roam, speed = o.walk }),
        parts.stalk({ speed = o.stalk }),
        fight,
        parts.run_away({ brave = o.brave, speed = speed * 0.9 }),
    })
end

-- Rudel, jedes mit eigenem `squad`: Der Erste führt, die anderen ziehen mit. Die Beute wird eingekreist, und zuerst
-- schnappt zu, wer hinter ihr steht
function M.pack(e, o)
    local tactics = { morale = 0.4, flankers = 0, regroup = 10 }
    o = with(o, { squad = "pack" })
    o.tactics = with(o.tactics or {}, tactics)
    local far = longest(o.attacks)
    local speed = o.speed or 6
    local ring = o.ring or { far + 1, far + 3.5 }
    local rush = parts.close_in({ reach = far * 0.9, speed = speed, walk = 3, walk_below = 3 })
    local want = rush.want
    -- Im Ring wartet jeder, bis er dran ist
    rush.want = function(me)
        if parts.foe_dist(me) > ring[2] + 3 then return want(me) end
        if time.now < (me.rest or 0) then return 0, "catches its breath" end
        local prio = if parts.behind(me) > 100 then 2 else 0
        if not squad.ask(me, me.foe.who, "melee", prio) then return 0, "waits in the ring" end
        local s = want(me)
        return if s > 0 then 0.85 else 0, "has the turn"
    end
    local fight = frame.fight({
        parts.strike(o.attacks, {
            combo = 1,
            rest = o.rest or { 1.5, 3.5 },
            prio = function(me) return if parts.behind(me) > 100 then 2 else 0 end,
        }),
        rush,
        parts.surround({ range = ring, speed = speed * 0.6 }),
    }, o)
    local lead = parts.roam({ home = o.home, radius = o.roam or 25, speed = o.walk })
    return frame.base(e, o, "pack", NOSE, {
        lead,
        parts.follow({ who = "leader", speed = (o.walk or 1.1) * 1.4, run = speed * 0.8 }),
        parts.stalk({ speed = o.stalk }),
        parts.fall_back({ speed = speed * 0.9 }),
        parts.run_away({ brave = o.brave or 0.5, together = true, speed = speed * 0.9 }),
        fight,
    })
end

local MILD = { fov = 150, range = 16, quick = 0.8 }

-- Bewohner: Tageslauf, Angst. o: { plan = { {6, "work"}, … }, safe = "home" }
function M.civilian(e, o)
    local flee = parts.flee({ safe = o.safe, shy = o.shy, speed = o.speed, call = o.call })
    return frame.base(e, o, "civilian", MILD, { parts.routine(o.plan or { { 0, "talk" } }), flee })
end

-- Händler: steht zu den Öffnungszeiten am Stand, begrüßt, wer kommt, und ruft um Hilfe, wenn es gefährlich wird
-- o: { stall = "trade", open = {8, 19}, greet = 3.5, lines = {…}, plan (nach Ladenschluss), safe, call = 30 }
function M.trader(e, o)
    local flee = parts.flee({ safe = o.safe, shy = o.shy, speed = o.speed, call = o.call or 30 })
    local free = if o.plan then parts.routine(o.plan) else parts.post(nil, o.yaw)
    return frame.base(e, o, "trader", MILD, { free, parts.tend(o), flee })
end

-- Aus dem Nichts: nur was in `options` und `fight` steht
function M.mind(e, o) return frame.base(e, o, "mind", {}, {}) end

return M
