-- What the others do in their turn: whoever can reach somebody strikes, the rest come closer.
local field = require("field")
local M = {}

-- The one it hurts most: down before wounded, wounded before healthy
function M.choose(u)
    local best, spot, worth = nil, nil, -math.huge
    for _, t in field.alive(not u.ours) do
        local s = field.spot(u, t)
        if not s then continue end
        local does, left = field.effect(u, t), t.d.hp - field.hurt(t)
        local w = (if does >= left then 100 else 0) + does * 10 - left
        if w > worth then
            best, spot, worth = t, s, w
        end
    end
    return best, spot
end
-- Everybody one after the other. Yields
function M.turn()
    for _, u in field.alive(false) do
        if #field.alive(true) == 0 then return end
        local t, spot = M.choose(u)
        if t then
            if spot.steps > 0 then field.walk(u, spot.x, spot.z) end
            field.act(u, t)
        else
            local c = field.closer(u, field.alive(true))
            if c then field.walk(u, c.x, c.z) end
        end
    end
end
return M
