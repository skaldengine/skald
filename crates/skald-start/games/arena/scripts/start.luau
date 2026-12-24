-- Belongs to scenes/start.toml. The title, and then a match: alone with bots, as the host, as a guest, or several at
-- one screen, always with this same script. The rules are in matches/, the guns in weapons/, and the rest does
-- `skald/match/online`: skald docs matches
local net = require("skald/net")
local online = require("skald/match/online")
local display = require("skald/match/board")
local board = require("skald/board")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local title = require("title")
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it

local MATCHES = { "clash", "hold", "last" } -- one after the other, with the same people
local LEVEL = "normal" -- of the bots: easy, normal or hard
local PADS = { "pad1", "pad2", "pad3", "pad4" }

-- What the keys do, shown to everybody for the first seconds.
local KEYS = {
    { "move", "Walk" }, { "fire", "Shoot" }, { "aim", "Aim" }, { "reload", "Reload" }, { "sprint", "Run" },
    { "leap", "Jump" }, { "weapon_next", "Next gun" }, { "scores", "Table" },
}
local SECS = 14

local game -- the match, nil while the title is shown
local since = {} -- when each person at this screen came in

local function begin()
    menu.close()
    game = online.new(MATCHES, {
        name = "You", team = "red", loadout = "soldier", level = LEVEL,
        -- With others: first a waiting room, in which all say that they are ready and vote for the next match
        lobby = net.online,
    })
end

-- Somebody presses D-pad right on a gamepad: comes in, or goes again
local function person(pad)
    if online.leave(pad) then return end
    local p, why = online.join(pad)
    if not p then board.note(why, 3) end
end
-- The first gamepad plays at once, the others come in when they like
local function together()
    begin()
    for _, d in PADS do
        if input:device(d).connected then return person(d) end
    end
    board.note("D-pad right on a gamepad to join", 6)
end

local function home(trouble) title.open({ play = begin, together = together, trouble = trouble }) end

function start()
    input:cursor(false)
    input:apart(true) -- two devices never move the same figure
    audio:loop("wind", "wind", 0.3, 2)
    if net.online then return begin() end -- came in as a guest: the server has sent us here
    home(store.trouble)
    store.trouble = nil
end

-- The same match from the beginning
local function again()
    for _, p in game.players do
        p.s.held = false
    end
    game:begin()
end
local function leave()
    net.leave()
    world:load(world.scene)
end
local function pause()
    local items = {
        { "Resume", "back" },
        { "Settings", "settings" },
        { "Leave the match", leave },
        { "Quit", "quit" },
    }
    if net.server then table.insert(items, 2, { "Next match", online.next }) end
    if not net.online then table.insert(items, 2, { "Start again", again }) end
    local at = title.address()
    local note = if at then `Others join at {at}    {CREDIT}` else CREDIT
    -- With other people in it the match does not wait for the menu
    menu.pause({ items = items, live = net.online, note = note })
end

function tick(dt)
    if not game then
        -- `skald play --host` and `skald host` do not ask what to play
        if net.online and net.server then return begin() end
        return title.look()
    end
    for _, me in game.locals do
        local i = me.s.seat and me.s.seat.input or input
        if me.alive and i:pressed("ping") then game:point(me) end
    end
    for _, d in PADS do
        local i = input:device(d)
        if i.connected and i:pressed("join") then person(d) end
    end
    if input:pressed("pause") and not menu.is_open() then pause() end
    online.update(dt)
end

-- Below the crosshair, in the picture of each person and for the device in their hands
local function keys()
    local several = #game.locals > 1
    for _, me in game.locals do
        local seat = me.s.seat
        if not seat or game.phase == "lobby" then continue end
        since[me] = since[me] or time.now
        local a = clamp((since[me] + SECS - time.now) / 0.8, 0, 1)
        local view = if several then seat.pane else 1
        local _, y, _, h = ui:view(view)
        board.keys(KEYS, {
            a = a, at = "bottom", y = y + h * 0.64, size = if several then 20 else 26, device = seat.input,
            view = if several then view else nil,
        })
    end
end

function draw()
    if not game then return end
    game:draw()
    if not menu.is_open() then keys() end
end

-- The connection has ended, or there never was one. A match that ran begins the scene again, see skald/match/online
net.on("closed", function(why)
    if game then
        store.trouble = why
    else
        home(why)
    end
end)

-- The code of a room is in the waiting room. This says why there is none
net.on("room", function(code, why)
    if game and not code then board.note(`Nobody can join over the internet: {why}`, 10) end
end)

-- Sounds of the match
display.look.sounds.hit = "hit"
on("hurt", function(ev)
    local p = ev.s and ev.s.p
    if game and p and table.find(game.locals, p) then audio:play("hurt", { vol = 0.6 }) end
end)
on("match:zone", function() audio:play("point", { vol = 0.5 }) end)
on("match:win", function(ev)
    if game and game.me then audio:play(if ev.team == game.me.team then "win" else "lose", { vol = 0.6 }) end
end)
