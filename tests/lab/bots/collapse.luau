-- scene: collapse
-- time: 60
-- Bot for `skald test`: both buildings stand by themselves. Without two of its piers the house comes down, the ogre
-- runs the footbridge over, and the rubble comes to rest and stays.
local step, since, left = 0, 0, 1
local function need(ok, what)
    if not ok then fail(what) end
end
local function next_step()
    step, since = step + 1, time.now
end
return function()
    local house, bridge = world:find("house"), world:find("footbridge")
    local past = time.now - since
    if step == 0 and past > 2 then
        need(not house.broken and not bridge.broken, "a building broke by itself")
        need(world:find("table").pos.y > 2.5, "the table fell through the floor")
        knock_out(-2)
        next_step()
    elseif step == 1 and past > 5 then
        need(house.broken, "the blast did nothing to the house")
        knock_out(0)
        knock_out(2)
        next_step()
    elseif step == 2 and past > 9 then
        left = house.standing
        need(table.find(fallen, "house"), `the house did not come down, {left} of it stands`)
        need(left < 0.85, `{left} of the house still stands without its front piers`)
        charge()
        next_step()
    elseif step == 3 and past > 8 then
        need(bridge.broken and bridge.standing < 0.6, `the ogre left {bridge.standing} of the footbridge standing`)
        need(table.find(fallen, "footbridge"), "nobody heard the footbridge come down")
        next_step()
    elseif step == 4 and past > 10 then
        need(house.standing <= left, "the house grew")
        local function percent(x) return math.floor(x * 100) end
        pass(`{percent(house.standing)} % of the house and {percent(bridge.standing)} % of the bridge stand`)
    end
    return {}
end
