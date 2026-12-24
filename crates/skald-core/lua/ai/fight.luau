-- Möglichkeiten im Kampf: heran, zuschlagen, umkreisen, zurückweichen
local squad = require("skald/ai/squad")
local M = {}

local function foe_dist(me) return if me.foe then dist(me.foe.pos, me.e.pos) else math.huge end
M.foe_dist = foe_dist

-- Auf jemanden zugehen, bis er in Reichweite ist
function M.close_in(o)
    return {
        name = "close in",
        want = function(me)
            local d = foe_dist(me)
            if d < o.reach then return 0 end
            return clamp(0.4 + d * 0.02, 0, 0.75), string.format("%.1f m away", d)
        end,
        run = function(me)
            while me.foe do
                -- Wer ihn sieht, läuft zu ihm, wer nicht, zur letzten Stelle
                local goal = if me.foe.seen then me.foe.who else me.foe.pos
                me.e:look(me.foe.who)
                local fast = foe_dist(me) > (o.walk_below or 5)
                me.e:go_to(goal, { speed = if fast then o.speed or 4.2 else o.walk or 1.9, near = o.reach * 0.85 })
                wait(0.25)
            end
        end,
        exit = function(me)
            me.e:halt()
            me.e:look(nil)
        end,
    }
end

-- Mit Marke zuschlagen. attacks = { { clip, damage, reach = {von, bis}, … }, … } wie bei skald/combat
function M.strike(attacks, o)
    o = o or {}
    local longest = 0
    for _, a in attacks do
        longest = math.max(longest, a.reach[2])
    end
    return {
        name = "strike",
        lock = true,
        want = function(me)
            local f, d = me.f, foe_dist(me)
            if not me.foe.seen or d > longest or not f:ready() then return 0 end
            if time.now < (me.rest or 0) then return 0, "catching breath" end
            local prio = 3 - d - (if f.hp < f.max_hp * 0.3 then 1 else 0)
            -- Wer drängen soll oder schon in der Flanke steht, kommt eher dran
            if me.role == "press" or me.role == "flank" then prio += 1.5 end
            if o.prio then prio += o.prio(me) end
            if not squad.ask(me, me.foe.who, "melee", prio) then return 0, squad.why(me) end
            return 0.9, string.format("has the turn, %.1f m", d)
        end,
        run = function(me)
            local e, f = me.e, me.f
            e:halt()
            squad.hold(me)
            squad.space(me, me.foe.who, "melee")
            local n = math.random(1, o.combo or 2)
            for k = 1, n do
                local foe = me.foe
                if not foe or not foe.who.alive then break end
                local d = dist(foe.who.pos, e.pos)
                local can = {}
                for _, a in attacks do
                    if d >= a.reach[1] and d <= a.reach[2] then table.insert(can, a) end
                end
                if #can == 0 then break end
                me:turn_to(foe.who.pos, 420)
                local a = can[math.random(1, #can)]
                squad.struck(me, foe.who, "melee")
                f:attack(a)
                me:note("act", a.clip, string.format("%.1f m", d))
                wait_for(function() return f:ready() or f:dead() end, 4)
                if f.state == "taumeln" or f:dead() then break end
            end
            squad.free(me)
            local r = o.rest or { 0.8, 2.2 }
            me.rest = time.now + rand(r[1], r[2])
        end,
        exit = function(me) squad.free(me) end,
    }
end

-- Ohne Marke: den Gegner umkreisen, Abstand halten, ihm in die Seite kommen
function M.circle(o)
    o = o or {}
    local from, to = (o.range or { 2.8, 4.6 })[1], (o.range or { 2.8, 4.6 })[2]
    return {
        name = "circle",
        want = function(me)
            local d = foe_dist(me)
            if d > to + 3 then return 0 end
            return 0.5, "waits for an opening"
        end,
        run = function(me)
            local e = me.e
            while me.foe and me.foe.who.alive do
                local foe = me.foe.who
                e:look(foe)
                local list = me:seek({
                    at = foe.pos,
                    radius = to + 0.5,
                    step = 1.3,
                    from = e.pos,
                    range = { foe, from, to, 1.2 },
                    apart = { if me.squad then me.squad:places(me) else {}, 2.4, 1.2 },
                    flank = { foe, o.flank or 0.5 },
                    sight = { foe, 0.4 },
                    path = 0.9,
                    count = 3,
                })
                local p = list[1] and list[math.random(1, #list)]
                -- Wer auf seine Suche warten musste, hat ihn vielleicht inzwischen verloren
                if p and foe.alive then
                    me.taken = p.pos
                    e:go_to(p.pos, { speed = o.speed or 1.5, near = 0.3, face = foe })
                end
                wait(rand(1.1, 2.4) * me.slow)
            end
        end,
        exit = function(me)
            me.e:halt()
            me.e:look(nil)
        end,
    }
end

-- Verletzt: Abstand gewinnen, möglichst hinter etwas
function M.retreat(o)
    return {
        name = "retreat",
        cooldown = 9,
        lock = 2.5,
        want = function(me)
            local f = me.f
            if not f or f.hp > f.max_hp * (o.below or 0.3) or foe_dist(me) > 8 or not f:ready() then return 0 end
            return 0.95, string.format("%d of %d health", f.hp, f.max_hp)
        end,
        run = function(me)
            local foe = me.foe.who
            -- Immer ein Stück weiter weg als jetzt, sonst bliebe er stehen, wenn er gerade weit genug weg ist
            local far = math.max(8, foe_dist(me) + 4)
            local list = me:seek({
                at = me.e.pos,
                radius = 14,
                step = 2,
                from = me.e.pos,
                range = { foe, far, far + 8, 1 },
                cover = { foe, 0.8 },
                path = 0.4,
                count = 2,
            })
            if list[1] then me:reach(list[1].pos, { speed = o.speed or 4, near = 0.5 }, 4) end
            if foe.alive then me:turn_to(foe.pos, 300) end
            wait(rand(1, 2))
        end,
    }
end

return M
