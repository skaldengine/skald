-- Was Fähigkeiten mit Schützen tun: Sie verletzen nach deren Regeln, alle anderen wie bisher.
local ability = require("skald/ability")
local walk = require("skald/shooter/walk")
local fire = require("skald/shooter/fire")

-- Taste einer Fähigkeit: Richtung, Ort oder Ziel dazu, dann los
local function use(s, c)
    local n = c.ability
    if n and n ~= s.key then
        local k = ability.load(n)
        local o = { dir = s:aim(), from = s:eye() }
        if k.target == "point" then
            local h = world:ray(o.from, o.dir, k.range)
            o.pos = if h then h.pos + h.normal * 0.05 else v3(1, 0, 1) * (o.from + o.dir * k.range)
        elseif k.target == "enemy" or k.target == "friend" then
            local h = world:shoot({ from = o.from, dir = o.dir, range = k.range, by = s.e, width = 0.35 })[1]
            o.target = h and h.zone and h.entity or nil
            if k.target == "friend" and not o.target then o.target = s.e end
        elseif #k.effect > 0 and k.effect[1].kind == "dash" and (c.x ~= 0 or c.y ~= 0) then
            o.dir = dir_of(s.s.yaw) * c.y + dir_of(s.s.yaw - 90) * c.x
        end
        s.u:use(n, o)
    elseif not n and s.key then
        s.u:release()
    end
    s.key = n
end

return function(M)
    local plain = ability.hurt
    function ability.hurt(e, amount, x)
        if not M.decides then return end
        local s = M.of(e)
        if not s then return plain(e, amount, x) end
        s:hurt(amount, {
            by = M.of(x.by), pos = x.pos, dir = x.dir, armour = x.desc.armour, weapon = x.name, type = "", ready = true,
        })
    end
    local mend, state, blink = ability.heal, ability.kinds.buff, ability.kinds.blink
    function ability.heal(e, amount)
        if M.decides then mend(e, amount) end
    end
    -- Zustände von anderen sagt der Server, eigene gelten sofort
    function ability.kinds.buff(x)
        if M.decides or x.on == x.by then state(x) end
    end
    function ability.kinds.blink(x)
        local s = M.of(x.by)
        if not s or s.led ~= "far" then blink(x) end
    end
    function ability.kinds.shove(e, v)
        local s = M.of(e)
        if s then walk.push(s, v) else e.vel = v end
    end
    function ability.kinds.blast(x) fire.blast(x.pos, x.desc, M.of(x.by), x.name) end
    return use
end
