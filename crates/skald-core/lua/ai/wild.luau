-- Möglichkeiten für Tiere: Witterung aufnehmen, weglaufen, die Beute einkreisen
local M = {}

-- Vorsichtig dorthin, wo etwas war
function M.stalk(o)
    o = o or {}
    return {
        name = "stalk",
        want = function(me)
            if me.level ~= "suspicious" and me.level ~= "searching" then return 0 end
            return 0.6, "smells something"
        end,
        run = function(me)
            while me.foe do
                me.e:look(me.foe.pos + v3(0, 1, 0))
                me:reach(me.foe.pos, { speed = o.speed or 1, near = 5 }, 6)
                me:scan(rand(0.6, 1.4))
                wait(0)
            end
        end,
        exit = function(me) me.e:look(nil) end,
    }
end

-- Schwer verletzt weglaufen. together: Je mehr vom Rudel in der Nähe sind, desto länger hält es stand
function M.run_away(o)
    o = o or {}
    return {
        name = "run away",
        want = function(me)
            if not me.f then return 0 end
            local least = o.brave or 0.35
            if o.together and me.squad then
                local n = 0
                for _, m in me.squad:others(me) do
                    if dist(m.e.pos, me.e.pos) < 15 then n += 1 end
                end
                least /= 1 + 0.4 * n
            end
            if me.f.hp > me.f.max_hp * least then return 0 end
            return 0.97, "badly hurt"
        end,
        run = function(me)
            while me.foe do
                local list = me:seek({
                    at = me.e.pos,
                    radius = 24,
                    step = 3.5,
                    from = me.e.pos,
                    away = { me.foe.pos, 1.5 },
                    path = 0.3,
                    count = 2,
                })
                if list[1] then me:reach(list[1].pos, { speed = o.speed or 5.4, near = 1 }, 6) end
                wait(0.5)
            end
        end,
    }
end

-- Steht er hinter dem Gegner? 0 = genau davor, 180 = genau dahinter
function M.behind(me)
    local foe = me.foe.who
    return math.abs(wrap(yaw_to(foe.pos, me.e.pos) - foe.yaw))
end

-- Plätze im Ring, gleichmäßig verteilt, der erste hinter der Beute. Wer am nächsten steht, bekommt den Platz
local function ring(me)
    local s, foe = me.squad, me.foe.who
    local r = s.ring
    if not r or r.foe ~= foe.id or time.now > r.till or not r.at[me.e.id] then
        r = { foe = foe.id, till = time.now + 2.5, at = {} }
        local base, list = foe.yaw + 180, {}
        for _, m in s.list do
            if m.e.alive and not m.gone and (m == me or m.foe and m.foe.who == foe) then
                table.insert(list, { id = m.e.id, a = (yaw_to(foe.pos, m.e.pos) - base) % 360 })
            end
        end
        table.sort(list, function(a, b) return if a.a ~= b.a then a.a < b.a else a.id < b.id end)
        for k, m in list do
            r.at[m.id] = base + (k - 1) * 360 / #list
        end
        s.ring = r
    end
    return r.at[me.e.id]
end

-- Von allen Seiten: jeder an seinen Platz im Ring, bis er dran ist. Ohne Rudel hinter die Beute
function M.surround(o)
    o = o or {}
    local from, to = (o.range or { 3, 6 })[1], (o.range or { 3, 6 })[2]
    return {
        name = "surround",
        want = function(me)
            if not me.foe or dist(me.foe.pos, me.e.pos) > to + 4 then return 0 end
            return 0.55, "closes the ring"
        end,
        run = function(me)
            local r = rand(from, to)
            while me.foe do
                local foe = me.foe.who
                me.e:look(foe)
                local yaw = if me.squad then ring(me) else foe.yaw + 180
                -- Nie quer durch die Beute: höchstens ein Stück weit im Bogen
                local now = yaw_to(me.foe.pos, me.e.pos)
                local step = clamp(wrap(yaw - now), -50, 50)
                local p = nav:spot(me.foe.pos + dir_of(now + step) * r)
                local fast = math.abs(step) > 30
                if p then
                    local speed = if fast then o.speed or 3.2 else o.walk or 1.6
                    me.e:go_to(p, { speed = speed, near = 0.4, face = foe })
                end
                wait(rand(0.4, 0.8) * me.slow)
            end
        end,
        exit = function(me)
            me.e:halt()
            me.e:look(nil)
        end,
    }
end

return M
