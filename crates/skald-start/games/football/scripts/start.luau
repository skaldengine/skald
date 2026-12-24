-- Belongs to scenes/start.toml. The title and then a match: alone, with others at this screen, as the host or as a
-- guest, always with this same script. referee.luau has the rules, touch.luau what feet do with the ball, mind.luau and
-- keeper.luau what the computer thinks, show.luau what one sees and hears. All numbers are in balance.toml.
local net = require("skald/net")
local board = require("skald/board")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local men = require("men")
local mind = require("mind")
local people = require("people")
local referee = require("referee")
local ball = require("ball")
local show = require("show")
local title = require("title")
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it

local LEVEL = "normal" -- of the computer: easy, normal or hard, see balance.toml
mind.level = data("balance").level[LEVEL]
local real = world:find("ball")
local playing = false

local function begin(versus)
    menu.close()
    playing, show.quiet = true, false
    if not net.server then return end
    referee.versus = versus
    referee.begin()
end
local function home(trouble) title.open({ play = begin, trouble = trouble }) end

function start()
    input:cursor(false)
    input:apart(true) -- two devices never move the same man
    -- A guest whom the server has sent here
    if net.online then return begin(false) end
    referee.warm_up()
    home(store.trouble)
    store.trouble = nil
end

-- How a man walks for whoever plays him, here and on the server
net.move(function(e, i, dt)
    local m = men.of[e]
    if m then men.walk(m, men.keys(i), dt) end
end)
net.on("join", function(p)
    if playing and not referee.man_of(p) then referee.seat(p) end
end)
net.on("leave", function(p) referee.leave(p) end)
net.on("side", function(p) referee.other_side(p) end)
net.on("again", function() referee.again() end)
-- The connection has ended, or there never was one
net.on("closed", function(why)
    if not playing then return home(why) end
    store.trouble = why
    world:load(world.scene)
end)

local function leave()
    net.leave()
    world:load(world.scene)
end
-- `p`: who opened the menu
local function pause(p)
    local who = people.who(p)
    local items = {
        { "Resume", "back" },
        { "Change sides", function() if who then net.send_as(who, "side") end end },
        { "Settings", "settings" },
        { "Leave the match", leave },
        { "Quit", "quit" },
    }
    if net.server then table.insert(items, 2, { "Start again", referee.begin }) end
    local at = title.address()
    local note = if at then `Others join at {at}    {CREDIT}` else CREDIT
    -- With other people in it the match does not wait for the menu
    menu.pause({ items = items, live = net.online, note = note })
end

function tick(dt)
    if net.server then
        referee.tick(dt)
        real.pos = ball.pos
    end
    show.tick(dt)
    -- `skald host` opens the door after the scene has begun, and does not ask what to play
    if not playing and net.online and net.server then return begin(false) end
    if not playing or menu.is_open() then return end
    local why = people.tick()
    if why then board.note(why, 3) end
    local p = people.pressed("pause")
    if p then return pause(p) end
    if net.state.phase == "over" then
        p = people.pressed("pass")
        local who = p and people.who(p)
        if who then net.send_as(who, "again") end
    end
end

function draw() show.draw() end
