-- Belongs to scenes/vault.toml: chests, spoons, the locked door, and who does what when.
local parts = require("skald/parts")
local bag = require("skald/bag")
local dialogue = require("skald/dialogue")
local run = require("run")
local show = require("show")
local hero = require("hero")
local foes = require("foes")
local places = require("places")
local people = require("people")
local goose = require("goose")
local collector = require("collector")
local screen = require("screen")
local loot = data("loot")

-- Chests: what is in them says loot.toml
local function chests()
    for _, e in world:all("chest") do
        local key = run.key(e)
        if store.run.taken[key] then
            e:play("open")
            continue
        end
        parts.add(e, "use", {
            text = "Open",
            reach = 2.0,
            offset = v3(0, 1.2, 0),
            once = true,
            run = function()
                store.run.taken[key] = true
                e:play("open")
                e:squash(1.15, 0.85)
                show.sound("door", 0.35, 1.8)
                show.sparks(e.pos + v2(0, 0.8), 30, show.gold, 3)
                local name = string.match(e.name, "^[^/]+")
                for id, n in loot[name] do
                    -- Coins fly out one by one, everything else goes into the bag
                    if id == "coin" then foes.drop(e.pos, n) else bag.give(id, n) end
                end
            end,
        })
    end
end
local function spoons()
    for _, e in world:all("spoon") do
        if store.run.taken[run.key(e)] then e:remove() end
    end
end
on("touch", function(ev)
    if ev.by ~= hero.who or not table.find(ev.who.tags, "spoon") then return end
    store.run.taken[run.key(ev.who)] = true
    show.sparks(ev.who.pos + v2(0, 0.4), 20, show.ink, 2.5)
    show.sound("coin", 0.5, 1.4)
    ev.who:remove()
    bag.give("spoon")
end)

-- The door behind the ledger room
local door = world:find("door")
local function open()
    door:play("open")
    door:collider(false)
end
local function try()
    if not bag.has("key") then
        show.sound("click", 0.5, 0.7)
        return dialogue.start("things/grate")
    end
    bag.take("key")
    facts.vault.open = true
    parts.remove(door, "use")
    show.sound("door", 0.8, 0.8)
    show.sparks(door.pos + v2(0, 1.6), 40, show.gold, 3)
    cam:shake(0.2)
    open()
end

function start()
    -- All that counts is in store. After loading, the scene begins as its file says and not as it was then
    if world.restored then return world:load("vault") end
    store.playing = true -- also if somebody begins right here: skald play --scene vault
    audio:loop("hum", "hum", 0.10)
    if facts.vault.open then
        open()
    else
        parts.add(door, "use", { text = "Open", reach = 2.2, offset = v3(0, 2.6, 0), run = try })
    end
    chests()
    spoons()
    foes.start(facts.collector.beaten)
    collector.start()
    places.arrive()
    goose.start()
end

function tick(dt)
    screen.step(dt)
    hero.step(dt)
    people.step()
    foes.step(dt)
    collector.step(dt)
    goose.step(dt)
    places.step()
    screen.boss = if collector.state == "fight" then collector else nil
end
function draw() screen.draw() end
