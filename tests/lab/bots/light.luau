-- scene: light
-- time: 40
-- Bot for `skald test`: changes lamps from a script, lights 600 candles and carries the lantern through the hall.
local hero, lantern = world:find("hero"), world:find("lantern")
local screen, rod, statue = world:find("screen1"), world:find("rod1"), world:find("statue")

local function is(what, got, want)
    if got ~= want then fail(`{what} is {got}, expected {want}`) end
end
--- Runs a change that has to be refused, and looks for a word in the message
local function refused(change, word)
    local ok, why = pcall(change)
    if ok then fail(`the lamp accepted a wrong value, expected on error with "{word}"`) end
    if not string.find(tostring(why), word, 1, true) then fail(`the error does not name "{word}": {why}`) end
end

local function lamps()
    is("kind of the screen", screen:light().kind, "rect")
    is("height of the screen", math.floor(screen:light().size[2] * 10 + 0.5), 19)
    -- A change keeps every key it does not name
    is("new power", rod:light({ power = 5 }).power, 5)
    is("kind after a change", rod:light().kind, "tube")
    rod.power = 3
    is("power through the field", rod:light().power, 3)
    refused(function() rod:light({ colour = { 1, 0, 0 } }) end, "colour")
    refused(function() rod:light({ kind = "spot", texture = "light_missing" }) end, "light_rose")
    refused(function() rod:light({ channels = { 9 } }) end, "channels")
    is("kind after refused changes", rod:light().kind, "tube")
    rod:light(false)
    is("a removed lamp", rod:light(), nil)
    is("a new lamp", rod:light({ kind = "spot", outer = 20, kelvin = 3000, unit = "lm", power = 800 }).unit, "lm")
    is("channels of the statue", #statue.channels, 2)
end

local function candles()
    local n = 0
    for _, e in world:all("light_candle") do
        if e:light() then n += 1 end
    end
    return n
end

local step, held = 0, 0
return function(dt)
    if step == 0 then
        lamps()
        is("candles at the start", candles(), 130)
        step = 1
        return { use = true }
    end
    if step == 1 then
        is("candles after the button", candles(), 600)
        step = 2
    end
    -- The lantern hangs in the hand all the way
    held = math.max(held, dist(lantern.pos, hero.pos))
    if held > 1.6 then fail(`the lantern is {held} m away from the hero`) end
    if hero.pos.z < -19 then pass(`all lamps obey, 600 candles burn, the lantern stayed within {held} m`) end
    -- Input is relative to the camera, around the plinth and straight on
    local goal = if hero.pos.z > -8 then v3(-0.75, 0, -9) else v3(-0.6, 0, -22)
    local d, ahead = vector.normalize(flat(goal - hero.pos)), vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead), sprint = true }
end
