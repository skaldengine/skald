-- scene: simulation
-- time: 60
-- Bot for `skald test`: a day and a half in the town. People work by day and sleep at night, bread is baked and eaten,
-- carts drive. A house is built, undone and built again, a street likewise, a fire breaks out and is over by the next
-- day, and nobody starves meanwhile.
local first = { people = sim:count("people"), houses = sim:count("buildings"), day = sim.day }
local seen = { work = 0, carts = 0, asleep = 0, born = 0, burnt = 0 }
local built, burning, wait_look = false, nil, 0

on("sim", function(e)
    if e.name == "born" then seen.born += 1 end
    if e.name == "burnt" then seen.burnt += 1 end
    if e.name == "starved" then fail(`{sim:name(e.id)} starved on day {sim.day}`) end
end)

local function near(a, b, slack) return math.abs(a - b) <= slack end

-- Around the plaza outwards until a place is free
local function free(kind)
    for r = 60, 700, 14 do
        for a = 0, 350, 12 do
            local at = v3(math.sin(math.rad(a)) * r, 0, -55 + math.cos(math.rad(a)) * r)
            local f = sim:fits(kind, at, 0)
            if f.ok then return f end
        end
    end
    fail(`no place for a {kind}: {sim:fits(kind, v3(60, 0, -20), 0).why}`)
end
local function build()
    local before = sim.money
    local f = free("house")
    local id, why = sim:build("house", f.pos, f.yaw)
    if not id then fail(`the house was not built: {why}`) end
    local now = sim:count("buildings")
    if before - sim.money < f.cost * 0.99 then fail(`the house cost {before - sim.money} instead of {f.cost}`) end
    if sim:fits("house", f.pos, f.yaw).ok then fail("two houses fit into the same place") end
    sim:undo()
    if sim:count("buildings") ~= now - 1 then fail("the house is still there after undo") end
    if not near(sim.money, before, 0.5) then fail(`undo gave {sim.money} back, before there were {before}`) end
    sim:redo()
    if sim:count("buildings") ~= now then fail("redo did not build the house") end
    -- A street from the next one into the open, where no other one is near
    local from, to = nil, nil
    for x = -300, 300, 40 do
        local r = sim:nearest_road(v3(x, 0, 420), 120)
        for _, s in { 1, -1 } do
            local far = r and r.pos + v3(-r.dir.z, 0, r.dir.x) * 45 * s
            if r and not sim:nearest_road(lerp(r.pos, far, 0.8), 25) then from, to = r.pos, far end
        end
    end
    if not from then fail("every place south of the river has a street") end
    local s = sim:road("lane", { from, to })
    if not s.built then fail(`the lane was not built: {s.why}`) end
    if not sim:nearest_road(lerp(from, to, 0.9), 3) then fail("the lane is not there") end
    sim:undo()
    if sim:nearest_road(lerp(from, to, 0.9), 3) then fail("the lane is still there after undo") end
    burning = sim:find("buildings", "kind == house", 1)[1]
    sim:ignite(burning)
    built = true
end
local function report()
    local people, mood = sim:count("people"), sim:mean("people", "mood")
    if seen.work < 5000 then fail(`at most {seen.work} people were at work`) end
    if seen.asleep < 0.6 then fail(`only {seen.asleep * 100} % were at home at night`) end
    if seen.carts < 10 then fail(`only {seen.carts} carts drove`) end
    if not near(people, first.people, first.people * 0.06) then fail(`{people} people, before {first.people}`) end
    if mood < 0.45 then fail(`the mood is {mood}`) end
    local bread = sim:series("made.bread")
    if #bread < 24 then fail(`only {#bread} hours were written down`) end
    if sim:mean("people", "food") < 0.4 then fail("people are hungry") end
    if sim:explain(sim:find("people", "age > 20", 1)[1]) == "" then fail("nobody can say what they do") end
    if sim:count("buildings", "burning > 0") > 0 then fail("it still burns") end
    pass(string.format("%d people, mood %.2f, %d at work, %d carts, %d born, %d burnt down", people, mood, seen.work,
        seen.carts, seen.born, seen.burnt))
end
return function(dt)
    if first.people < 19000 then fail(`the town began with {first.people} people`) end
    sim.speed = 100
    if not built and sim.hour > 9 then build() end
    wait_look -= dt
    if wait_look <= 0 then
        wait_look = 0.25
        seen.carts = math.max(seen.carts, sim:count("carts"))
        if sim.hour > 9 and sim.hour < 11 then
            seen.work = math.max(seen.work, sim:count("people", "doing == work and place == job"))
        elseif sim.hour > 1 and sim.hour < 4 then
            seen.asleep = math.max(seen.asleep, sim:count("people", "place == home") / sim:count("people"))
        end
    end
    if sim.day > first.day + 1.5 then report() end
    return {}
end
