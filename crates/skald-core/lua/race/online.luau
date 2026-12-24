-- Rennen über das Netz mit `model = "rollback"`: Jeder Rechner rechnet alle Autos, geschickt werden nur die Eingaben.
-- Wer kommt, bekommt ein Auto, wer mitten im Rennen kommt, das eines Gegners, und für wen geht, fährt der Computer.
local drive = require("skald/drive")
local race = require("skald/race")
local net = require("skald/net")
local glyphs = require("skald/glyphs")
local say = require("skald/drive/hud").say
local O = { state = "waiting", left = 0, seats = {}, names = {} }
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
-- `guest`: Das Auto gehört ihm nicht, er sieht nur zu
local function sit(s, e, guest)
    local p, mine, view = s.p, net.me == s.p, o.view
    if s.seat then
        view = s.seat.view
        s.seat:remove()
    end
    s.seat = drive.seat(e, {
        input = p.input, rumble = if mine and not guest then input else false, view = view, steer = not guest,
    })
    s.guest = guest or false
    if not guest then p.figure = e end
end
-- Wer auf der Aufstellung steht, bis es losgeht, steht dort allein
local function own(s)
    s.slot = 1
    local k = 1
    while k <= #O.seats do
        if O.seats[k] ~= s and O.seats[k].slot == s.slot then
            s.slot, k = s.slot + 1, 1
        else
            k += 1
        end
    end
    local e = world:spawn({ name = s.p.name, car = make_of(s.p), tags = { "car" } })
    e.car:grid(math.min(s.slot, world:track().slots))
    e.car.held = true
    sit(s, e)
end
-- Ein Auto, das noch der Computer fährt
local function take(s)
    local e = if O.state == "race" then race.take() else nil
    if not e then return false end
    sit(s, e)
    O.names[e.name] = s.p.name
    return true
end
-- Mitten im Rennen ohne freies Auto: dem Ersten zusehen, bis das nächste beginnt. Auf der Aufstellung stünde
-- er allen im Weg
local function watch(s)
    local first = race.state ~= "none" and race.order()[1]
    if first then sit(s, first.car, true) end
    return first ~= nil and first ~= false
end
-- Wer jetzt da ist, stellt sich auf. Den Rest des Felds fährt der Computer
local function begin()
    local all = {}
    for i, s in O.seats do
        if s.guest or not s.seat.e.alive then own(s) end
        all[i] = s.seat.e
    end
    O.names = {}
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
    local s = { id = p.id, p = p, ready = false, guest = false }
    table.insert(O.seats, s)
    if not take(s) and not watch(s) then own(s) end
    if #O.seats == 1 and O.state == "waiting" then O.left = o.wait end
end
local function leave(p)
    local s, i = find(p)
    if not s then return end
    table.remove(O.seats, i)
    local e = s.seat.e
    s.seat:remove()
    if not s.guest and O.state == "race" and table.find(race.players, e) then
        -- Sonst nähme das Netz es mit
        p.figure = nil
        if e.alive then O.names[e.name] = nil end
        race.leave(e)
        -- Wer nur zusah, darf jetzt fahren
        for _, other in O.seats do
            if other.guest and take(other) then break end
        end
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
    local track = world:track()
    if not track then
        error("skald/race/online needs a track: write track = \"name\" above the first table of the scene", 2)
    end
    if o.cars > track.slots then
        error(`skald/race/online: cars = {o.cars}, but [grid] of the track has slots = {track.slots}`, 2)
    end
    if not net.server then error("skald/race/online needs model = \"rollback\" in net.toml", 2) end
    net.on("join", come)
    net.on("leave", leave)
    on_tick(function(dt)
        if O.state ~= "race" and due(dt) then
            for _, s in O.seats do s.ready = false end
            begin()
        end
        for _, s in O.seats do
            -- Wem er zusah, der ist gegangen
            if s.guest and not s.seat.e.alive then watch(s) end
            s.seat:drive(dt)
            if s.p == net.me then s.seat:look(dt) end
        end
    end)
    on_draw(function()
        local s = net.me and find(net.me)
        if not (o.hud and s and s.seat.e.alive) then return end
        if O.state ~= "waiting" then race.hud({ player = s.seat.e, names = O.names }) end
        s.seat:hud()
        local x, look = ui.width / 2, { size = 30, align = 0.5, color = { 1, 1, 1, 0.9 } }
        if O.state == "race" then
            if s.guest then say(x, 120, "You drive in the next race", look) end
            return
        end
        say(x, 120, `Next race in {math.max(math.ceil(O.left), 0)}`, look)
        local ready = 0
        for _, other in O.seats do
            if other.ready then ready += 1 end
        end
        if s.ready then
            say(x, 160, `{ready} of {#O.seats} are ready`, { size = 24, align = 0.5, color = look.color })
        elseif #O.seats >= o.least then
            glyphs.hint(o.ready, "Ready", x - 60, 150, 36)
        end
    end)
end
-- Der eigene Platz an diesem Bildschirm
function O.mine()
    local s = net.me and find(net.me)
    return s and s.seat
end
return O
