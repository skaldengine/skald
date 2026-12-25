-- scene: himmel
-- time: 75
-- Bot for `skald test`: one day of weather. The hero stands in the rain and gets wet, stands under the roof of the
-- hut and dries there although it still rains, the ground gets wet and dries, lightning is followed by thunder
-- that is late by the distance.
local hero, weather, sky = world:find("hero"), world.weather, world.sky
local top = { rain = 0, wet = 0, puddles = 0, hero = 0, wind = 0 }
local flashes, thunders, waiting = 0, 0, {}
local last, passed, noon, dark = sky.time, 0, -1, 1
local snow
local hut, outside = world:find("hut/walls"), hero.pos
local roof -- when the hero went under the roof, and how wet

on("lightning", function(e)
    flashes += 1
    if e.distance < 0 then fail("lightning without a distance") end
    table.insert(waiting, { at = time.now, distance = e.distance })
end)
on("thunder", function(e)
    thunders += 1
    for i, w in waiting do
        if math.abs(w.distance - e.distance) < 1 then
            local late = time.now - w.at
            if math.abs(late - w.distance / 343) > 0.1 then fail(`thunder from {w.distance} m came after {late} s`) end
            table.remove(waiting, i)
            return
        end
    end
    fail("thunder without lightning")
end)

-- Three seconds in the hut while it pours. Afterwards back into the meadow
local function shelter()
    if not roof and hero.wet > 0.9 and weather.rain > 0.6 then
        roof = { at = time.now, wet = hero.wet }
    elseif roof and not roof.done then
        hero.pos = hut.pos + v3(0, 0.5, 0)
        if time.now < roof.at + 3 then return end
        if weather.rain < 0.3 then fail("the storm was over before the hero came out of the hut") end
        if hero.wet > roof.wet - 0.05 then
            fail(`{hero.wet} wet after three seconds under the roof, before {roof.wet}`)
        end
        hero.pos, roof.done = outside, true
    end
end

local function report()
    if not roof then fail("the hero never got wet enough to look for a roof") end
    if noon < 0.8 then fail(`the sun only reaches a height of {noon} at noon`) end
    if dark > -0.2 then fail("the sun does not set") end
    if top.rain < 0.6 then fail(`the storm only rained {top.rain}`) end
    if top.wet < 0.8 then fail(`the ground only got {top.wet} wet`) end
    if top.puddles < 0.3 then fail(`puddles only filled to {top.puddles}`) end
    if weather.wet > 0.4 then fail(`the ground is still {weather.wet} wet at night`) end
    if top.hero < 0.5 then fail(`the hero only got {top.hero} wet in the rain`) end
    if hero.wet > top.hero * 0.6 then fail(`the hero is still {hero.wet} wet at night`) end
    if flashes < 2 or thunders < 2 then fail(`{flashes} flashes, {thunders} thunders`) end
    if top.wind < 8 then fail(`the storm only blew {top.wind} m/s`) end
end

return function(dt)
    local hour = sky.time
    passed += (hour - last) % 24
    last = hour
    noon, dark = math.max(noon, sky.sun.y), math.min(dark, sky.sun.y)
    top.rain, top.wet = math.max(top.rain, weather.rain), math.max(top.wet, weather.wet)
    top.puddles, top.wind = math.max(top.puddles, weather.puddles), math.max(top.wind, weather.wind_speed)
    top.hero = math.max(top.hero, hero.wet)
    shelter()
    -- The second part: snow settles and melts
    if snow then
        if time.now > snow + 8 and weather.snow_depth < 0.02 then fail(`only {weather.snow_depth} m of snow`) end
        if time.now > snow + 8 then pass(`{flashes} flashes, {top.rain} rain, {weather.snow_depth} m of snow`) end
        return {}
    end
    if passed > 22 then
        report()
        store.own_weather = true
        snow = time.now
        weather:set("blizzard", 2)
    end
    return {}
end
