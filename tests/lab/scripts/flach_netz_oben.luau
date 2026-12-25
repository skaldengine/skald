-- 2D von oben über das Netz: Funken färben Kristalle. Wer rollt, ist schneller, und wer sich überdeckt, schiebt sich
-- auseinander. Dasselbe Skript läuft auf dem Server und bei jedem Mitspieler.
local net = require("skald/net")
local topdown = require("skald/topdown")
local COLORS = {
    { 1, 0.55, 0.3 },
    { 0.35, 0.75, 1 },
    { 0.55, 1, 0.45 },
    { 1, 0.45, 0.85 },
}
local crystals = world:all("flach_crystal")
local heroes, mine = {}, nil

local function color(k) return COLORS[(k - 1) % #COLORS + 1] end

-- ---------------- Nur wer entscheidet
net.on("join", function(p)
    local c = color(p.id)
    p.figure = world:spawn({
        sprite = { image = "cave/ember", glow = 2 },
        pos = v2(6 + (p.id - 1) % 4 * 4, 4.2),
        tint = { c[1], c[2], c[3], 0.8 },
        body = { kind = "mover", size = { 0.6, 0.6 }, offset = { 0, 0 }, apart = 1 },
        tags = { "flach_spirit" },
        light = { pos = { 0, 0, 0.6 }, color = c, power = 1.3, range = 4.5 },
    })
end)
local function wake()
    for _, p in net.players do
        local e = p.figure
        if not e then continue end
        for _, c in crystals do
            if c.net.by ~= p.id and vector.magnitude(c.pos + v2(0, 0.4) - e.pos) < 0.9 then
                local t = color(p.id)
                c.net.by = p.id
                c.tint = { t[1], t[2], t[3], 0.8 }
                net.send("flach_wake", p, c.pos)
            end
        end
    end
end

-- ---------------- Überall
net.move(function(e, input, dt)
    if not heroes[e] then heroes[e] = net.keep(e, topdown.new(e, { speed = 4.5 })) end
    heroes[e]:step(dt, topdown.input(input))
end)
net.on("flach_wake", function(_, p, at)
    local c = color(if p then p.id else 1)
    fx:burst({
        kind = "sparks",
        pos = at + v2(0, 0.4),
        count = 24,
        spread = 3,
        size = 0.05,
        life = 0.5,
        gravity = 0,
        color = { c[1] * 3, c[2] * 3, c[3] * 3, 1 },
    })
end)

function tick()
    if net.server then wake() end
    local me = net.me and net.me.figure
    if me and me ~= mine then
        mine = me
        canvas.follow = me
        canvas:jump()
    end
end
function draw()
    local count = {}
    for _, c in crystals do
        count[c.net.by] = (count[c.net.by] or 0) + 1
    end
    for i, p in net.players do
        local c = color(p.id)
        local look = { size = 20, color = { c[1], c[2], c[3], 1 }, shadow = 1 }
        ui:text(24, 20 + i * 26, `{p.name}  {count[p.id] or 0}`, look)
    end
end
