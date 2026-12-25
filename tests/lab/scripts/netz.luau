-- Zwei Mannschaften werfen sich Fässer ins Feuer. Dasselbe Skript läuft auf dem Server und bei jedem Mitspieler.
local net = require("skald/net")
local camera = require("skald/camera")
local gehen, leute, anzeige = require("netz/gehen"), require("netz/leute"), require("netz/anzeige")

local fires = { blue = world:find("fire_blue"), green = world:find("fire_green") }
local wings = { [world:find("wing_left")] = { 90, 98 }, [world:find("wing_right")] = { 270, -98 } }
local goals = { blue = fires.blue.pos + UP * 2.05, green = fires.green.pos + UP * 2.05 }
local OTHER = { blue = "green", green = "blue" }
local PAINT = { blue = "netz_blau", green = "netz_gruen" }
local MOST = 5
local kegs, open, shut, flare = {}, 0, 0, { blue = 0, green = 0 }

-- ---------------- Nur wer entscheidet: Figuren, Fässer, Punkte
local function place(p, team)
    local side = if team == "blue" then -1 else 1
    return v3(side * rand(5, 8), 0, rand(-6, 6)), side * 90
end
net.on("join", function(p)
    local n = { blue = 0, green = 0 }
    for _, q in net.players do
        if q.figure then n[q.figure.net.team] += 1 end
    end
    local team = if n.green < n.blue then "green" else "blue"
    local pos, yaw = place(p, team)
    local e = world:spawn({
        character = "netz_spieler",
        pos = pos,
        rot = { yaw, 0, 0 },
        tags = { "netz_player" },
        paint = { ki_w_cloak = PAINT[team], ki_w_scarf = PAINT[team], ki_w_fur = "ki_pelz", ki_w_tunic = "ki_braun" },
    })
    e.net.team, e.net.health = team, 100
    p.figure = e
end)
local function throw(e, dir)
    local by, team = net.player(e), e.net.team
    net.after(0.2, function()
        if not e.alive or e.net.down then return end
        local k = world:spawn({
            model = "ki_fass",
            pos = gehen.hand(e) - UP * 0.15,
            rot = { e.yaw + 90, 0, 90 },
            scale = 0.42,
            mass = 6,
            tags = { "netz_keg" },
            collider = { shape = "cylinder", size = { 0.34, 0.42 }, offset = { 0, 0.42, 0 } },
        })
        k.net.team = team
        k:push(dir * gehen.SPEED)
        table.insert(kegs, { e = k, by = by, from = e, team = team, t = 0, hit = {} })
    end)
end
local function hurt(e, by)
    e.net.health = math.max(0, e.net.health - 34)
    if e.net.health > 0 then
        e:play("treffer", { fade = 0.05 })
        return
    end
    e.net.down = true
    e:play("tod", { fade = 0.08, hold = true })
    net.after(3, function()
        if not e.alive then return end
        e:stop(0.1)
        local pos, yaw = place(net.player(e), e.net.team)
        e:teleport(pos, yaw)
        e.net.down, e.net.health = false, 100
    end)
end
local function point(k, side)
    local name = "netz_" .. k.team
    net.send("netz_point", k.by, k.team, goals[side])
    if k.from.alive then
        k.from.net.kegs += 1
        if not k.from.net.down then k.from:play("jubel", { fade = 0.15 }) end
    end
    if net.state.netz_won ~= "none" then return end
    net.state[name] += 1
    if net.state[name] >= MOST then
        net.state.netz_won = k.team
        net.after(5, function()
            net.state.netz_blue, net.state.netz_green, net.state.netz_won = 0, 0, "none"
        end)
    end
end
local function fly(dt)
    for i = #kegs, 1, -1 do
        local k = kegs[i]
        k.t += dt
        local gone = k.t > 7 or not k.e.alive
        if not gone then
            local at = k.e.pos
            local v = if k.at and dt > 0 then dist(at, k.at) / dt else gehen.SPEED
            k.at = at
            for side, goal in goals do
                if side ~= k.team and dist(flat(at), flat(goal)) < 0.95 and math.abs(at.y - goal.y) < 0.7 then
                    point(k, side)
                    gone = true
                end
            end
            for _, p in net.players do
                local e = p.figure
                local near = e and v > 4 and not k.hit[e] and not e.net.down and e.net.team ~= k.team
                if near and dist(flat(e.pos), flat(at)) < 0.55 and at.y - e.pos.y > 0 and at.y - e.pos.y < 1.9 then
                    k.hit[e] = true
                    hurt(e, k.by)
                end
            end
        end
        if gone then
            if k.e.alive then k.e:remove() end
            table.remove(kegs, i)
        end
    end
end
net.on("netz_door", function(p)
    local e = p.figure
    if e and not e.net.down and dist(flat(e.pos), v3()) < 5.5 then
        net.state.netz_open = not net.state.netz_open
        shut = 8
    end
end)

-- ---------------- Überall
net.move(function(e, input, dt) gehen.walk(e, input, dt, throw) end)
net.on("netz_point", function(_, by, team, at)
    anzeige.say(if by then `{by.name} fed the fire` else "A keg in the fire", team)
    flare[OTHER[team]] = 1
    audio:play("feuer", { pos = at, vol = 1, pitch = 1.4 })
    audio:play("physik_splittern", { pos = at, vol = 0.8 })
    fx:burst({
        kind = "sparks",
        pos = at,
        count = 160,
        vel = UP * 6,
        spread = 4,
        size = 0.012,
        life = 1.4,
        gravity = 5,
        color = { 9, 4, 1.2, 1 },
    })
end)
net.on("state", function(name, new)
    if name == "netz_won" and new ~= "none" then
        anzeige.say(if new == "blue" then "Blue wins" else "Green wins", new, true)
    elseif name == "netz_open" then
        local sound = if new then "klang_door_open" else "klang_door_close"
        audio:play(sound, { pos = UP, vol = 1, pitch = 0.8, range = 40 })
    end
end)
net.on("field", function(e, name, new, old)
    if name == "health" and new < old then
        audio:play("treffer_held", { pos = e.pos, vol = 0.6 })
        fx:burst({ kind = "dust", pos = e.pos + UP * 1.2, count = 14, spread = 1.4, size = 0.25, life = 0.8 })
    end
end)

function start()
    camera.pitch, camera.dist, camera.side = 8, 3.8, 0.55
    if store.netz_seen then return end
    store.netz_seen = true
    anzeige.say("Throw kegs into the fire behind the wall")
end
local mine = nil
function tick(dt)
    if net.server then
        leute.tick(dt, goals, throw)
        fly(dt)
        shut -= dt
        if net.state.netz_open and shut < 0 then net.state.netz_open = false end
        open = clamp(open + (if net.state.netz_open then dt else -dt) / 1.1, 0, 1)
        for e, w in wings do
            e.yaw = w[1] + w[2] * smooth(open)
        end
    end
    for side, e in fires do
        flare[side] = math.max(0, flare[side] - dt * 0.7)
        e.fire = 12 + 34 * flare[side]
    end
    local me = net.me and net.me.figure
    if me then
        if me ~= mine then
            mine, camera.yaw = me, me.yaw
        end
        camera.follow(me, nil, dt)
        if input:pressed("use") then net.send("netz_door") end
    end
end
function draw() anzeige.draw(time.dt) end
