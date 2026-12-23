-- Rennen über das Netz mit `model = "rollback"`: Jeder Rechner rechnet alle Autos, geschickt werden nur die Eingaben.
-- Wer kommt, bekommt ein Auto, wer mitten im Rennen kommt, das eines Gegners, und für wen geht, fährt der Computer.
local drive = require("skald/drive")
local race = require("skald/race")
local net = require("skald/net")
local say = require("skald/drive/hud").say
local O = { state = "waiting", left = 0, seats = {} }
local OPTIONS = {
    car = false, cars = 8, least = 1, wait = 20, again = 12, laps = 3, level = 0.8, ready = "use", view = "chase",
    makes = false, paints = false, hud = true, on_finish = false,
    wear = 1, pits = false,
}
local o = nil

local function make_of(p)
    return if type(o.car) == "function" then o.car(p) else o.car
end
local function find(p)
    for i, s in O.seats do
        if s.id == p.id then return s, i end
    end
    return nil
end
local function sit(p, e)
    local mine = net.me == p
    local seat = drive.seat(e, { input = p.input, rumble = if mine then input else false, view = o.view })
    p.figure = e
    return seat
end
-- Wer jetzt da ist, stellt sich auf. Den Rest des Felds fährt der Computer
local function begin()
    local all = {}
    for i, s in O.seats do
        all[i] = s.seat.e
    end
    race.start({
        players = all, rivals = math.max(o.cars - #all, 0), makes = o.makes or { make_of(O.seats[1].p) },
        paints = o.paints or nil, laps = o.laps, level = o.level, wear = o.wear, pits = o.pits,
        on_finish = function(results)
            O.state, O.left = "results", o.again
            if o.on_finish then o.on_finish(results) end
        end,
    })
    O.state = "race"
end
local function come(p)
    local s = { id = p.id, p = p, ready = false }
    table.insert(O.seats, s)
    local e = if O.state == "race" then race.take() else nil
    if not e then
        e = world:spawn({ name = p.name, car = make_of(p), tags = { "car" } })
        -- Mitten im Rennen ohne freies Auto: Zusehen, bis das nächste beginnt
        e.car:grid(math.min(#O.seats, world:track().slots))
        e.car.held = true
    end
    s.seat = sit(p, e)
    if #O.seats == 1 and O.state == "waiting" then O.left = o.wait end
end
local function leave(p)
    local s, i = find(p)
    if not s then return end
    table.remove(O.seats, i)
    local e = s.seat.e
    s.seat:remove()
    if O.state == "race" and table.find(race.players, e) then
        -- Sonst nähme das Netz es mit
        p.figure = nil
        race.leave(e)
    end
    if #O.seats == 0 then O.state, O.left = "waiting", o.wait end
end
-- Lange genug gewartet, oder alle haben gedrückt?
local function due(dt)
    if #O.seats < o.least then
        O.left = o.wait
        return false
    end
    O.left -= dt
    local ready = true
    for _, s in O.seats do
        if s.p.input:pressed(o.ready) then s.ready = true end
        ready = ready and s.ready
    end
    return ready or O.left <= 0
end

function O.start(opts)
    if o then error("race.online was already started in this scene", 2) end
    o = table.clone(OPTIONS)
    for k, v in opts do
        if OPTIONS[k] == nil then error(`skald/race/online has no option '{k}', see racing.md`, 2) end
        o[k] = v
    end
    if not o.car then error("skald/race/online needs car = \"name\" or a function(player) that returns one", 2) end
    net.on("join", come)
    net.on("leave", leave)
    on_tick(function(dt)
        if O.state ~= "race" and due(dt) then
            for _, s in O.seats do s.ready = false end
            begin()
        end
        for _, s in O.seats do
            s.seat:drive(dt)
            if s.p == net.me then s.seat:look(dt) end
        end
    end)
    on_draw(function()
        local s = net.me and find(net.me)
        if not (o.hud and s and s.seat.e.alive) then return end
        if O.state ~= "waiting" then race.hud({ player = s.seat.e }) end
        s.seat:hud()
        if O.state == "race" then return end
        local text = `Next race in {math.max(math.ceil(O.left), 0)}`
        say(ui.width / 2, 120, text, { size = 30, align = 0.5, color = { 1, 1, 1, 0.9 } })
    end)
end
-- Der eigene Platz an diesem Bildschirm
function O.mine()
    local s = net.me and find(net.me)
    return s and s.seat
end
return O
