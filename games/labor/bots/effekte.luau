-- scene: effekte
-- time: 40
-- Bot for `skald test`: every effect of the show starts, sources follow their things, can be slowed down and stopped,
-- and what was set free dies again.
local mill = world:find("mill")
local step, since, before, id = 0, 0, 0, nil

return function(dt)
    since += dt
    local n = fx:count()
    if n ~= n or n > 200000 then fail(`{n} particles`) end
    if step == 0 and since > 3 then
        if n < 300 then fail(`only {n} particles around the burning mill`) end
        fx:rate(mill, 0)
        step, since, before = 1, 0, store.shown
    elseif step == 1 and since > 21 then
        if store.shown < before + 6 then fail(`the show stopped at {store.shown}: {store.last}`) end
        -- A thousand a second for one second, far away from everything else
        before = fx:count()
        id = fx:play("dust_motes", { pos = v3(60, 5, 60), rate = 40 })
        step, since = 2, 0
    elseif step == 2 and since > 1 then
        if n < before + 1000 then fail(`a source with 40 times the rate only made {n - before} particles`) end
        fx:move(id, v3(50, 5, 50))
        fx:stop(id)
        step, since, before = 3, 0, n
    elseif step == 3 and since > 13 then
        if n > before - 1000 then fail(`{n} particles after their source ended, before {before}`) end
        pass(`{store.shown} effects, {n} particles`)
    end
    return {}
end
