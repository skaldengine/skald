-- What one sees and hears of the match: camera, ball, rings under the people, sounds, the board. Every program does
-- this for itself, from what net.toml shares. Nothing in here changes the match.
local net = require("skald/net")
local men = require("men")
local people = require("people")
local board = require("skald/board")
local B = data("balance")
local P, R = B.pitch, B.ball.radius
local M = { quiet = true, t = 0 } -- quiet: behind the title. t: seconds since then
local S = net.state
local BLUE, RED = { 0.30, 0.60, 1, 1 }, { 1, 0.36, 0.30, 1 }
local KEYS = {
    { "move", "Run" }, { "sprint", "Sprint" }, { "pass", "Pass, other man" }, { "shoot", "Hold: shoot, tackle" },
}

-- ---------------- The ball
-- `ball` is what the server says, without a model. The leather one follows it. On the screen of a guest it is late by
-- the length of the line, his own man is not: so it goes to the feet of his man as soon as he has it
local real, leather = world:find("ball"), world:find("ball_shown")
local near, spin = 0, { 0, 0, 0, 1 }

local function mine(e)
    for _, p in people.list do
        local who = people.who(p)
        if who and who.figure == e then return p end
    end
    return nil
end
local function roll(d)
    local far = vector.magnitude(flat(d))
    if far < 1e-4 then return end
    local axis = vector.normalize(vector.cross(UP, flat(d)))
    local a = far / R / 2
    local s, w = math.sin(a), math.cos(a)
    local x, y, z = axis.x * s, axis.y * s, axis.z * s
    local q = spin
    local new = {
        w * q[1] + x * q[4] + y * q[3] - z * q[2],
        w * q[2] - x * q[3] + y * q[4] + z * q[1],
        w * q[3] + x * q[2] - y * q[1] + z * q[4],
        w * q[4] - x * q[1] - y * q[2] - z * q[3],
    }
    local k = math.sqrt(new[1] ^ 2 + new[2] ^ 2 + new[3] ^ 2 + new[4] ^ 2)
    for i = 1, 4 do
        spin[i] = new[i] / k
    end
    leather:turn_to(spin[1], spin[2], spin[3], spin[4])
end
local function follow(dt)
    local h = S.holder
    local late = not net.server and h ~= nil and mine(h) ~= nil
    near = damp(near, if late then 1 else 0, 14, dt)
    local pos = real.pos
    if h and near > 0.01 then
        local feet = h.pos + dir_of(h.yaw) * 0.5
        pos = lerp(pos, v3(feet.x, R, feet.z), near)
    end
    roll(pos - leather.pos)
    leather.pos = pos
end

-- ---------------- The camera stands on the side and follows the ball
local at = 0
local function look(dt)
    local want = real.pos.x
    for _, p in people.list do
        local who = people.who(p)
        if who and who.figure then want += (who.figure.pos.x - want) * 0.22 end
    end
    at = damp(at, clamp(want, -9.5, 9.5), 2.6, dt)
    local slow = if M.quiet then math.sin(time.now * 0.1) * 2 else 0
    cam.pos, cam.target, cam.fov = v3(at * 0.92 + slow, 12.6, 21.5), v3(at, 0, 2.6), 33
end

-- ---------------- Rings under those who play at this screen
local rings = {}
local function mark()
    for _, p in people.list do
        local who = people.who(p)
        local e = not M.quiet and who and who.figure
        local r = rings[p.n]
        if not r then
            local c = p.color
            r = world:spawn({ model = "mark", scale = 0.75, glow = 0.5, tint = { c[1], c[2], c[3], 1 }, rt = false })
            rings[p.n] = r
        end
        r.visible = e ~= nil and e ~= false
        if e then r.pos = v3(e.pos.x, 0.02, e.pos.z) end
    end
    for n, r in rings do
        local here = false
        for _, p in people.list do
            here = here or p.n == n
        end
        if not here then r.visible = false end
    end
end

-- ---------------- Sounds
local roar = 0
net.on("heard", function(_, what, pos, k)
    local loud = if M.quiet then 0.3 else 1
    if what == "ball" then
        audio:play("ball", { pos = pos, vol = (0.25 + 0.75 * k) * loud, pitch = rand(0.94, 1.06), range = 60 })
    elseif what == "post" then
        audio:play("post", { pos = pos, vol = (0.3 + 0.7 * k) * loud, range = 80 })
        roar = 1
    elseif what == "board" then
        audio:play("hit", { pos = pos, vol = (0.2 + 0.6 * k) * loud, pitch = 0.7, range = 60 })
    elseif what == "tackle" then
        audio:play("slide", { pos = pos, vol = 0.5 * loud, range = 50 })
        fx:burst({ kind = "staub", pos = pos, count = 10, spread = 1.2, size = 0.12, grow = 2, life = 0.6,
            color = { 0.10, 0.12, 0.05, 0.5 } })
    elseif what == "save" then
        audio:play("ball", { pos = pos, vol = 0.8 * loud, pitch = 0.8, range = 60 })
        roar = 1
    elseif what == "whistle" and not M.quiet then
        audio:play("whistle", { vol = 0.5 })
    end
end)
local function crowd(dt)
    -- The nearer to a goal, the louder
    local hot = smooth((math.abs(real.pos.x) - 7) / 9)
    roar = damp(roar, 0, 0.9, dt)
    audio:loop("crowd", "crowd", (0.16 + 0.22 * hot + 0.4 * roar) * (if M.quiet then 0.5 else 1), 0.3)
end
-- The teams of those who sit here: { blue = true }
local function ours()
    local all = {}
    for _, p in people.list do
        local who = people.who(p)
        local m = who and who.figure and men.of[who.figure]
        if m then all[m.team] = true end
    end
    return all
end
net.on("state", function(name, new, old)
    if M.quiet then return end
    if (name == "blue" or name == "red") and new > old then
        audio:play("cheer", { vol = if ours()[name] then 0.9 else 0.5 })
        board.banner("Goal!", 2.4, { color = if name == "blue" then BLUE else RED, small = `{S.blue} : {S.red}` })
        cam:shake(0.2)
        input:rumble(0.5, 0.5, 0.4)
    elseif name == "golden" and new then
        board.banner("Golden goal", 2.4, { small = "The next one wins" })
    elseif name == "phase" and new == "over" then
        local best = if S.blue > S.red then "blue" else "red"
        audio:play(if ours()[best] then "win" else "lose", { vol = 0.6 })
        board.banner(if best == "blue" then "Blue wins" else "Red wins", 3, {
            color = if best == "blue" then BLUE else RED, small = `{S.blue} : {S.red}`,
        })
    end
end)

-- ---------------- The board above, what is over the heads, the keys
local function scores()
    local x = ui.width / 2
    ui:rect(x - 250, 30, 500, 58, { 0.02, 0.025, 0.035, 0.66 }, 8)
    ui:rect(x - 250, 30, 8, 58, BLUE, 4)
    ui:rect(x + 242, 30, 8, 58, RED, 4)
    ui:text(x - 222, 68, "Blue", { size = 24, color = BLUE })
    ui:text(x + 222, 68, "Red", { size = 24, color = RED, align = 1 })
    ui:text(x - 74, 72, tostring(S.blue), { size = 38, align = 0.5 })
    ui:text(x + 74, 72, tostring(S.red), { size = 38, align = 0.5 })
    local secs = math.ceil(S.left)
    local clock = if S.golden then "Golden" else string.format("%d:%02d", secs // 60, secs % 60)
    ui:text(x, 67, clock, { size = if S.golden then 18 else 24, align = 0.5, color = { 1, 0.85, 0.5, 1 } })
end
local function heads()
    for _, q in net.players do
        local e = q.figure
        if not e then continue end
        local p = mine(e)
        local x, y, seen = ui:project(e.pos + UP * 2.15)
        -- `seen` only means before the camera: the far end of the pitch is beside the picture
        seen = seen and x > 0 and x < ui.width and y > 0 and y < 1080
        local c = if p then p.color else { 1, 1, 1, 0.75 }
        if not seen and p then
            -- Out of the picture: a sign at its edge
            x, y = clamp(x, 40, ui.width - 40), clamp(y, 130, 1040)
            ui:rect(x - 9, y - 9, 18, 18, c, 9)
        elseif seen then
            if p then
                ui:line(x - 9, y - 8, x, y + 2, 4, c)
                ui:line(x + 9, y - 8, x, y + 2, 4, c)
            end
            if #net.players > 1 then
                ui:text(x, y - 16, q.name, { size = 17, align = 0.5, color = c, shadow = 0.8 })
            end
            local k = e.net.wind
            if p and k > 0 then
                -- How far the shot is drawn back. In the red part it goes over the goal
                ui:rect(x - 34, y - 34, 68, 9, { 0, 0, 0, 0.6 }, 4)
                ui:rect(x - 34, y - 34, 68 * k, 9, if k > 0.82 then RED else c, 4)
            end
        end
    end
end
function M.tick(dt)
    if not M.quiet then M.t += dt end
    follow(dt)
    look(dt)
    mark()
    crowd(dt)
end
function M.draw()
    if M.quiet then return end
    scores()
    heads()
    board.keys(KEYS, { a = clamp((16 - M.t) / 0.8, 0, 1) })
    if #people.list == 1 and M.t < 30 then
        -- Only the second half of the keyboard has a key for it, see input.toml
        board.press("join", "Another person at this screen", { device = if input.pad then "pad" else "keys2" })
    end
    if S.phase == "over" then board.press("pass", "Play again") end
end

return M
