-- scene: flach_knochen
-- time: 20
-- 2D: Die Hand liegt am Irrlicht, der Fuß auf dem Stein, Schritte und Hiebe kommen an, danach hängt der Arm wieder.
local hero, wisp, guard = world:find("hero"), world:find("wisp"), world:find("guard")
local FOOT = v2(-0.34, 0.2 + 10 / 110)
local t, struck, up, stood = 0, 0, 0, false

local function near(what, a, b, most)
    local d = vector.magnitude(a - b)
    if d > most then fail(`{what} is {math.floor(d * 100)} cm away from where it should be`) end
end

return function(dt)
    t += dt
    if t < 1.2 then return { x = 0, y = 0 } end
    if not stood then
        stood = true
        near("the hand of the hero", hero:bone("lantern"), wisp.pos, 0.05)
        near("the foot of the guard", guard:bone("foot_r"), guard.pos + FOOT, 0.03)
        if hero:bone("head").y < hero.pos.y + 1 then fail("the head of the hero is not on its shoulders") end
    end
    up = math.max(up, hero.pos.y)
    if hero.pos.x > 13.4 then
        if up < 0.95 then fail(`the hero did not walk over the step, its highest point was {up}`) end
        if store.steps < 8 then fail(`only {store.steps} steps were reported`) end
        if store.swings < 2 or not store.slashed then fail(`{struck} strikes, but {store.swings} were reported`) end
        if hero:bone("lantern").y > hero.pos.y + 1.1 then fail("the hand still reaches for the wisp") end
        pass(`{store.steps} steps, {store.swings} strikes`)
    end
    -- Zuschlagen, während er geht
    local hit = struck < 3 and t > 2.5 + struck * 1.2
    if hit then struck += 1 end
    return { x = 1, y = 0, attack = hit }
end
