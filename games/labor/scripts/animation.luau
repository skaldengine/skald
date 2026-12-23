-- Training yard for recorded motion. Move, sprint, walk (hold), block = guard, attack = combo that reaches the next
-- post, dodge = roll, heavy = get knocked down and stand up again, use = hold up the left arm, also while running.
local camera = require("skald/camera")

local hero = world:find("hero")
local posts = { world:find("post1"), world:find("post2"), world:find("post3") }
local WALK, JOG, RUN, GUARD = 1.7, 4.4, 6.6, 1.9
-- How far from a post the hero has to stand so that the blade meets it
local REACH = 1.45
local COMBO = { "strike1", "strike2", "strike3" }
local S = { step = 0, free = true, hits = 0, busy = nil :: string? }
-- `store` keeps copies: tell the bot after every change
local function note()
    store.yard = { busy = S.busy, free = S.free, hits = S.hits, miss = S.miss }
end
note()

function start()
    camera.yaw, camera.pitch, camera.dist = hero.yaw + 150, 8, 4.4
    world.fade = 0
    tween(0.8, function(k) world.fade = k end)
end

local function nearest(max)
    local best, far = nil, max
    for _, p in posts do
        local d = dist(hero.pos, p.pos)
        if d < far then
            best, far = p, d
        end
    end
    return best, far
end

local function act(clip, options)
    S.busy, S.free = clip, false
    hero.vel = v3()
    note()
    return hero:play(clip, options)
end

local function strike()
    S.step = S.step % #COMBO + 1
    local clip, post = COMBO[S.step], nearest(4.2)
    local o = { fade = 0.16 }
    if post then
        local away = vector.normalize(flat(hero.pos - post.pos))
        o.to, o.yaw, o["until"] = post.pos + away * REACH, yaw_to(hero.pos, post.pos), "an"
        S.target, S.goal = post, o.to
    else
        S.target, S.goal = nil, nil
    end
    act(clip, o)
end

on("anim", function(ev)
    if ev.who ~= hero then return end
    if ev.name == "frei" then S.free = true end
    if ev.name == "an" and S.target then
        -- Measured by the bot: did the hero arrive where the strike was meant to be made?
        S.miss = dist(hero.pos, S.goal)
        S.hits += 1
        fx:burst({
            kind = "brocken",
            pos = S.target.pos + UP * 1.35 + vector.normalize(flat(hero.pos - S.target.pos)) * 0.1,
            count = 14,
            vel = UP * 1.2,
            spread = 2.2,
            size = 0.012,
            life = 0.8,
            gravity = 9,
            color = { 0.45, 0.3, 0.18, 1 },
        })
        cam:shake(0.12)
    end
    note()
end)
-- What follows when a clip is over and nothing else was pressed
local AFTER = { strike1 = "strike1_end", strike2 = "strike2_end", knocked = "rise" }
on("done", function(ev)
    if ev.who ~= hero or ev.clip ~= S.busy then return end
    local next = AFTER[ev.clip]
    if next then
        S.busy = next
        S.free = next ~= "rise"
        hero:play(next, { fade = 0.12 })
    else
        S.busy, S.free, S.step = nil, true, 0
    end
    note()
end)

-- For pictures and films: run in this direction without a key
function run_to(way) S.auto = way end

local function wish()
    if S.auto then return vector.normalize(S.auto), 1 end
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local amount = math.min(vector.magnitude(way), 1)
    if amount < 0.1 then return nil, 0 end
    return vector.normalize(way), amount
end

function tick(dt)
    local way, amount = wish()
    local guard = input:down("block")
    hero:param("guard", if guard then 1 else 0)
    if S.free then
        if input:pressed("attack") then
            strike()
        elseif input:pressed("dodge") then
            if way then hero.yaw = yaw_to(v3(), way) end
            act("roll", { fade = 0.12 })
        elseif input:pressed("heavy") then
            act("knocked", { fade = 0.1 })
        end
    end
    if input:pressed("use") then
        S.torch = not S.torch
        hero:overlay("arm", if S.torch then "torch" else nil, { fade = 0.35 })
    end
    -- Moving ends the tail of a strike
    if S.busy and S.free and way then
        hero:stop(0.3)
        S.busy, S.step = nil, 0
        note()
    end
    if not S.busy then
        local v = if guard then GUARD elseif input:down("walk") then WALK elseif input:down("sprint") then RUN else JOG
        hero.vel = if way then way * v * (if amount < 0.6 then 0.45 else 1) else v3()
        local post = guard and nearest(9)
        if post then
            turn(hero, yaw_to(hero.pos, post.pos), 420, dt)
        elseif way then
            turn(hero, yaw_to(v3(), way), 520, dt)
        end
    end
    camera.follow(hero, nil, dt)
end

local HINT = "WASD move   Shift sprint   Alt walk   F guard   Left mouse strike   Space roll   "
    .. "Right mouse fall   E raise the left arm"
function draw()
    local fade = clamp(12 - time.now, 0, 1) * clamp(time.now - 1, 0, 1)
    if fade > 0 then
        ui:text(ui.width / 2, 1035, HINT, { size = 17, align = 0.5, color = { 1, 1, 1, 0.8 * fade }, shadow = 0.8 })
    end
end
