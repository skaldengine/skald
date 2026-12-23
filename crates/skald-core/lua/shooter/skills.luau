-- Was Fähigkeiten mit Schützen tun: Sie verletzen nach deren Regeln, alle anderen wie bisher.
local ability = require("skald/ability")
local walk = require("skald/shooter/walk")
local fire = require("skald/shooter/fire")

return function(M)
    local plain = ability.hurt
    function ability.hurt(e, amount, x)
        if not M.decides then return end
        local s = M.of(e)
        if not s then return plain(e, amount, x) end
        s:hurt(amount, {
            by = M.of(x.by), pos = x.pos, dir = x.dir, armour = x.desc.armour, weapon = x.name, type = "",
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
end
