-- Einstellungen und Menüs: Titel, Pause und alle Optionen kommen fertig aus skald/menu.
local menu = require("skald/menu")
local camera = require("skald/camera")
local story = require("skald/story")
local glyphs = require("skald/glyphs")

local hero, core = world:find("hero"), world:find("core")
local rings = {}
for i = 0, 2 do
    table.insert(rings, world:find("ring" .. i))
end
local AXES = { { 34, 20 }, { -62, 34 }, { 118, 55 } } -- Kippung der Achse, Grad je Sekunde
local playing = store.playing == true

menu.style({ accent = { 0.96, 0.66, 0.30 } })

local function play()
    playing, store.playing = true, true
    camera.yaw, camera.pitch, camera.dist = -20, 6, 3.4
    local line = "Every ring turns at its own pace. Watch them with and without motion blur."
    go(function() story.say("Guardian", line, 5) end)
end

local function title()
    menu.title({
        title = "Armillary",
        sub = "A room for every setting",
        items = { { "Enter the court", play }, { "Settings", "settings" }, { "Quit", "quit" } },
        note = "Skald lab: scenes/einstellungen.toml",
    })
end

function start()
    if not playing then title() end
end

local function turn_rings()
    for i, r in rings do
        local a = AXES[i]
        r:rotate(a[1], time.now * a[2] * 2, 90)
    end
    core:rotate(time.now * 14, 23, 0)
    core.glow = 1.0 + 0.12 * math.sin(time.now * 2.1)
end

local function walk(dt)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local amount = math.min(vector.magnitude(way), 1)
    if amount < 0.1 then
        hero.vel = v3()
        return
    end
    hero.vel = vector.normalize(way) * amount * (if input:down("sprint") then 5.2 else 1.9)
    turn(hero, yaw_to(v3(), way), 480, dt)
end

function tick(dt)
    turn_rings()
    story.update(time.real_dt)
    if not playing then
        -- Hinter dem Titel wandert der Blick langsam um das Becken
        local a = math.rad(28 + 9 * math.sin(time.now * 0.09))
        cam.pos = v3(-math.sin(a) * 13.0, 1.9 + 0.25 * math.sin(time.now * 0.13), math.cos(a) * 12.4)
        cam.target = v3(-2.3, 2.35, 0)
        return
    end
    if input:pressed("pause") then menu.pause({ note = "The court waits." }) end
    walk(dt)
    camera.follow(hero, nil, dt)
    if input:pressed("attack") then
        cam:shake(0.5)
        input:rumble(0.7, 0.4, 0.2)
        fx:burst({
            kind = "sparks",
            pos = core.pos,
            count = 260,
            vel = UP * 1.2,
            spread = 4,
            size = 0.01,
            life = 1.4,
            gravity = 3,
            color = { 6.0, 2.4, 0.6, 1 },
        })
    end
end

function draw()
    story.draw()
    if playing and not menu.is_open() then
        local x = 70
        for _, h in { { "attack", "Sparks" }, { "sprint", "Run" }, { "pause", "Pause" } } do
            x += glyphs.hint(h[1], h[2], x, 1020, 34, 0.85) + 40
        end
    end
end
