-- Fertige Figuren: Wache, Nahkämpfer, Schütze, Tier, Rudel, Bewohner, Händler, Boss, Begleiter. Jede ist nur eine
-- Liste aus `parts` mit guten Zahlen. `o.options` und `o.fight` ergänzen eigene Möglichkeiten, `o.drop` nimmt welche
-- weg.
local squad = require("skald/ai/squad")
local parts = require("skald/ai/parts")
local frame = require("skald/ai/frame")
local M = { boss = require("skald/ai/boss"), companion = require("skald/ai/companion") }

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
    local fight = frame.fight(frame.blades(o), o)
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
    local list = {
        frame.duty(o),
        parts.investigate({ stay = o.stay }),
        parts.fall_back(),
        frame.fight(frame.bows(o), o),
    }
    if not o.stay then table.insert(list, parts.search()) end
    local me = frame.base(e, o, "archer", { fov = 120, range = 36 }, list)
    me.ranged, me.stay = true, o.stay
    return me
end

local NOSE = { fov = 200, range = 20, hear = 1.6, close = 3 }

-- Tier: lauert, weicht zurück, flieht verletzt. o: { attacks, home, roam = 14, brave = 0.35 }
function M.beast(e, o)
    local far = frame.longest(o.attacks)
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
    local far = frame.longest(o.attacks)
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

-- Bewohner: Tageslauf, Angst. o: { plan = { {6, "work"}, … }, safe = "home", social, shelter, wary, spread }
function M.civilian(e, o)
    local plan = o.plan or { { 0, "talk" } }
    local list = { parts.routine(plan), parts.flee({ safe = o.safe, shy = o.shy, speed = o.speed, call = o.call }) }
    if o.social and o.social > 0 then table.insert(list, parts.chat({ chance = o.social })) end
    if (o.shelter or "") ~= "" then table.insert(list, parts.take_shelter({ shelter = o.shelter })) end
    if o.wary and o.wary > 0 then table.insert(list, parts.keep_away({ far = o.wary })) end
    local me = frame.base(e, o, "civilian", MILD, list)
    -- Nicht alle gehen zur selben Minute los, aber jeder jeden Tag zu seiner
    me.plan, me.late = plan, (e.id * 37 % 101 / 100 - 0.5) * (o.spread or 0)
    me.walks, me.greets = 1.3, o.lines ~= nil and o.lines.greet ~= nil
    return me
end

-- Dorfbewohner: redet unterwegs, stellt sich unter, hält sich aus Kämpfen heraus, merkt sich Diebe. Sparsam genug für
-- Hunderte
function M.villager(e, o)
    local usual = { social = 0.3, shelter = "shelter", wary = 14, spread = 0.6, law = 60, every = 0.5 }
    local me = M.civilian(e, with(o, usual))
    me.kind, me.easy = "villager", true
    return me
end

-- Händler: steht zu den Öffnungszeiten am Stand, begrüßt, wer kommt, und ruft um Hilfe, wenn es gefährlich wird
-- o: { stall = "trade", open = {8, 19}, greet = 3.5, lines = {…}, refuses = -0.5, plan (nach Ladenschluss), safe,
-- call = 30 }
function M.trader(e, o)
    local flee = parts.flee({ safe = o.safe, shy = o.shy, speed = o.speed, call = o.call or 30 })
    local free = if o.plan then parts.routine(o.plan) else parts.post(nil, o.yaw)
    local me = frame.base(e, o, "trader", MILD, { free, parts.tend(o), flee })
    me.plan, me.stall = o.plan, { spot = o.stall or "trade", open = o.open }
    return me
end

-- Aus dem Nichts: nur was in `options` und `fight` steht
function M.mind(e, o) return frame.base(e, o, "mind", {}, {}) end

return M
