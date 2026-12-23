-- scene: story
-- time: 240
-- Bot for `skald test`: talks to Ketil, saves in the middle of the conversation, loads, collects the wood, loads again,
-- lights the beacon and comes back. It fails when a save forgets something.
local dialogue = require("skald/dialogue")
local quests = require("skald/quests")
local save = require("skald/save")
local bag = require("skald/bag")

local hero, ketil = world:find("hero"), world:find("ketil")
local want = if store._bot then store._bot else { phase = "talk", since = 0 }
store._bot = want
local since, tapped, over = 0, 0, 0

local function next_phase(name)
    want.phase = name
    store._bot = want
    since = 0
end
local function need(ok, text) if not ok then fail(`{want.phase}: {text}`) end end
local function to(p, near)
    if dist(hero.pos, p) < near then return nil end
    local d, ahead = vector.normalize(flat(p - hero.pos)), vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead) }
end
local function tap(action)
    tapped += 1
    return if tapped % 12 == 0 then { [action] = true } else {}
end
-- A save read back must give the same place, facts and things
local function remember()
    want.at = { hero.pos.x, hero.pos.y, hero.pos.z }
    want.told, want.wood = facts.ketil.told, bag.count("wood")
    want.line = #dialogue.history
    store._bot = want
end
local function compare()
    need(world.restored, "the scene does not know that it was loaded")
    need(facts.ketil.told == want.told, "the fact ketil.told was lost")
    need(bag.count("wood") == want.wood, `{bag.count("wood")} bundles in the bag, expected {want.wood}`)
    local p = v3(want.at[1], want.at[2], want.at[3])
    need(vector.magnitude(hero.pos - p) < 0.3, `the hero is at {hero.pos}, expected {p}`)
end

local phases = {}
function phases.talk()
    if not dialogue.active then return to(ketil.pos, 1.7) or tap("use") end
    local list = dialogue.choices()
    if #list == 0 then
        dialogue.next()
        return {}
    end
    need(#list == 4, `{#list} answers instead of 4`)
    dialogue.choose("Show him the lantern")
    next_phase("lantern")
    return {}
end
function phases.lantern()
    local list = dialogue.choices()
    if #list == 0 then
        dialogue.next()
        return {}
    end
    need(facts.ketil.told and not bag.has("lantern"), "the lantern is still in the bag")
    need(world:find("lantern").visible, "the lantern does not stand by the fire")
    remember()
    next_phase("load")
    save.write("bot", { name = "In the middle of it", picture = false })
    return {}
end
function phases.load()
    if not want.loaded then
        want.loaded = true
        store._bot = want
        -- The save is older than this note, so it is written once more
        save.write("bot", { name = "In the middle of it", picture = false })
        facts.ketil.told = false
        world:find("lantern").visible = false
        save.load("bot")
        return {}
    end
    if since < 0.3 then return {} end
    compare()
    need(world:find("lantern").visible, "the lantern is gone after loading")
    need(dialogue.active, "the conversation does not go on after loading")
    if #dialogue.choices() == 0 then return {} end
    need(#dialogue.choices() == 3, `{#dialogue.choices()} answers after loading, expected 3`)
    dialogue.choose("I'll light it")
    next_phase("promise")
    return {}
end
function phases.promise()
    if dialogue.active then
        dialogue.next()
        return {}
    end
    need(quests.state("beacon") == "active", "the quest has not begun")
    next_phase("wood")
    return {}
end
-- Around the fire and the walls instead of through them
local WAY = {
    bundle0 = { v3(5.6, 0, 38.6), v3(8.8, 0, 36.4) },
    bundle1 = { v3(6.4, 0, 36.2), v3(1.2, 0, 39.4), v3(-2.4, 0, 37.4) },
    bundle2 = { v3(5.6, 0, 39) },
}
local leg = 1
function phases.wood()
    if quests.state("beacon", "light") == "active" then
        remember()
        next_phase("again")
        save.write("bot", { picture = false })
        save.load("bot")
        return {}
    end
    for _, name in { "bundle0", "bundle2", "bundle1" } do
        local b = world:find(name)
        if b.visible then
            local p = WAY[name][leg]
            if p then
                local go_on = to(p, 0.7)
                if go_on then return go_on end
                leg += 1
                return {}
            end
            local go_on = to(b.pos, 1.2)
            if go_on then return go_on end
            return tap("use")
        end
        if want[name] == nil then
            want[name] = true
            leg = 1
        end
    end
    return {}
end
function phases.again()
    if since < 0.3 then return {} end
    compare()
    for _, b in world:all("bundle") do
        need(not b.visible, `{b.name} lies there again after loading`)
    end
    leg = 1
    next_phase("light")
    return {}
end
local UPHILL = { v3(-2.6, 0, 39.6), v3(-6.2, 0, 39.6), v3(-7.6, 0, 41.2) }
function phases.light()
    if facts.beacon.lit then
        -- The quest looks at the facts in the next frame
        if quests.state("beacon", "back") ~= "active" then return {} end
        need(bag.count("wood") == 0, "the wood is still in the bag")
        need(world:find("beacon").power > 50, "the beacon is dark")
        leg = 3
        next_phase("back")
        return {}
    end
    if require("skald/story").active then return {} end
    local p = UPHILL[leg]
    if p then
        local go_on = to(p, 0.7)
        if go_on then return go_on end
        leg += 1
        return {}
    end
    return to(world:find("beacon").pos, 1.7) or tap("use")
end
function phases.back()
    if facts.beacon.answered and not dialogue.active then
        -- The quest looks at its conditions after the bot has had its turn
        over += 1
        if quests.state("beacon") ~= "done" and over < 30 then return {} end
        need(quests.state("beacon") == "done", "the quest is not done")
        need(require("skald/codex").knows("runa"), "the codex does not know Runa")
        save.delete("bot")
        pass(`told the truth, lit the beacon and came back in {math.floor(save.played)} s`)
        return {}
    end
    if dialogue.active then
        dialogue.next()
        return {}
    end
    local p = UPHILL[leg]
    if p then
        local go_on = to(p, 0.7)
        if go_on then return go_on end
        leg -= 1
        return {}
    end
    return to(ketil.pos, 1.7) or tap("use")
end

return function(dt)
    since += dt
    if since > 60 then fail(`{want.phase}: nothing happens, the hero is at {hero.pos}`) end
    return phases[want.phase]()
end
