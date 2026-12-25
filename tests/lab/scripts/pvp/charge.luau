-- The planted charge of the arena: a red lamp and a tone, faster and faster until it goes off
local C = {}
local left, lit = 0, 0
function C.tick(game, dt)
    local m, thing = game.s.mode, game.things and game.things[1]
    local e = thing and thing.e
    if game.cfg.mode ~= "bomb" or not e or not e.alive then return end
    if m.state ~= "planted" then
        if lit ~= 0 then
            e:light(false)
            e.glow, lit = 1, 0
        end
        return
    end
    left -= dt
    if left <= 0 then
        left = lerp(0.12, 1.1, clamp(m.fuse / game.cfg.bomb.fuse, 0, 1))
        lit = 1
        audio:play("pvp_piep", { pos = e.pos, vol = 0.9 })
    end
    lit = math.max(0.02, lit - dt * 6)
    e.glow = 0.3 + 3 * lit
    e:light({ pos = v3(0, 0.45, -0.15), color = { 1, 0.05, 0.02 }, power = 9 * lit, radius = 0.03, range = 7 })
end
return C
