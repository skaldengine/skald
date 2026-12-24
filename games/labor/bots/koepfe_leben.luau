-- scene: koepfe_leben
-- time: 330
-- Bot for `skald test`: nobody plays. Work, a theft and what follows from it, an evening nobody watches, a new morning.
return function()
    local v = store.life
    if v.work and v.work < 3 then fail(`only {v.work} of 4 work in the morning`) end
    if v.tool == false then fail("the smith has nothing in her hand") end
    if v.early and v.reports == 0 then fail("nobody ran for the watch") end
    if v.early and v.early > 0 then fail("the watch knew of the theft before anybody told it") end
    if v.fine and v.crimes == 0 then fail("the watch never heard of the theft") end
    if v.fine and v.fine ~= 30 then fail(`the fine is {v.fine}, not 30 as in people.toml`) end
    if v.forgiven ~= nil and v.refusals == 0 then fail("the trader sold to a thief") end
    if v.forgiven == false then fail("the trader still refuses after the fine was paid") end
    if v.eat and v.eat < 3 then fail(`only {v.eat} of 4 eat at noon`) end
    if v.far and v.far < 5 then fail(`only {v.far} of 5 live on without a body far away`) end
    if v.evening and v.evening < 4 then fail(`only {v.evening} of 5 would be in the tavern`) end
    if v.jump and v.jump > 2.2 then fail(`somebody jumped {v.jump} m when the camera came back`) end
    if v.awake and v.awake > 0 then fail(`{v.awake} did not wake up when the camera came back`) end
    if v.home and v.home < 4 then fail(`only {v.home} of 5 went home at night`) end
    if v.morning and v.morning < 4 then fail(`only {v.morning} of 5 are at their place in the morning`) end
    if v.done then
        if v.date ~= 2 then fail(`it is day {v.date}, not day 2`) end
        pass(`{v.work} worked, {v.eat} ate, {v.evening} in the tavern, jump {v.jump} m, {v.home} at home`)
    end
    if time.now > 320 then fail("the day did not end") end
    return {}
end
