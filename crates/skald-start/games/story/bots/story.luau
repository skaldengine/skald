-- scene: start
-- time: 200
-- Bot for `skald test`: talks to Wren, finds the three splinters, saves and loads on the way, lights the stone and
-- comes back. It fails when something in the story does not lead on, or a save forgets something.
local dialogue = require("skald/dialogue")
local quests = require("skald/quests")
local story = require("skald/story")
local save = require("skald/save")
local bag = require("skald/bag")
local hero, wren = world:find("hero"), world:find("wren")
local want = store._bot or { phase = "talk" }
store._bot = want
local since, taps = 0, 0

local function phase(name)
    want.phase = name
    store._bot = want
    since = 0
end
local function to(p, near)
    if dist(hero.pos, p) < near then return nil end
    local d, ahead = vector.normalize(flat(p - hero.pos)), vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead), sprint = true }
end
local function tap()
    taps += 1
    return { use = taps % 15 == 0 }
end
-- Through a conversation, with these answers where they are on offer
local function talk(answers)
    if not dialogue.active then return to(wren.pos, 1.8) or tap() end
    local list = dialogue.choices()
    if #list == 0 then
        dialogue.next()
        return {}
    end
    for _, a in answers do
        for _, c in list do
            if (c.text or c):find(a, 1, true) then
                dialogue.choose(a)
                return {}
            end
        end
    end
    fail(`none of the answers expected: {table.concat(answers, ", ")}`)
    return {}
end

local PHASES = {}
function PHASES.talk()
    if quests.state("stone") == "active" and not dialogue.active then
        if not facts.wren.name then fail("Wren never spoke of her brother") end
        phase("search")
        return {}
    end
    return talk({ "What was it for", "Is somebody up there", "I'll look for" })
end
function PHASES.search()
    local n = bag.count("splinter")
    if n == 1 and not want.saved then
        want.saved = true
        phase("load")
        save.write("bot")
        return {}
    end
    if n == 3 then
        phase("kindle")
        return {}
    end
    local best, far = nil, 1000
    for _, e in world:all("splinter") do
        local d = dist(e.pos, hero.pos)
        if e.visible and d < far then best, far = e, d end
    end
    if not best then fail(`{n} splinters found, and no more to be seen`) end
    return to(best.pos, 0.3) or {}
end
function PHASES.load()
    if not want.loaded then
        want.loaded = true
        store._bot = want
        save.write("bot")
        save.load("bot")
        return {}
    end
    if since < 0.5 then return {} end
    if not world.restored then fail("the scene does not know that it was loaded") end
    if bag.count("splinter") ~= 1 then fail("the splinter was lost in the save") end
    phase("search")
    return {}
end
function PHASES.kindle()
    if facts.stone.lit and not story.active then
        phase("back")
        return {}
    end
    if story.active then return {} end
    return to(world:find("crystal").pos, 1.6) or tap()
end
function PHASES.back()
    if facts.wren.thanked and not dialogue.active then
        -- The quest notices it a moment later
        if quests.state("stone") == "done" then pass(`the story is over after {math.floor(time.now)} s`) end
        if since > 20 then fail(`the quest is {quests.state("stone")} at the end`) end
        return {}
    end
    return talk({})
end
return function(dt)
    since += dt
    if since > 60 then fail(`stuck in '{want.phase}' at {hero.pos}`) end
    return PHASES[want.phase]()
end
