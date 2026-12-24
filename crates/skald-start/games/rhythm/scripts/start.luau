-- Belongs to scenes/start.toml. Four keys, four lanes: press a key when its note crosses the line, and you play the
-- melody. Songs stand in songs.toml, what happens during one in scripts/play.luau.
local board = require("skald/board")
local glyphs = require("skald/glyphs")
local phase = require("skald/phase")
local score = require("skald/score")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local play = require("play")
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it

local BOOK = data("songs")
local GRADES = { { 0.95, "S" }, { 0.85, "A" }, { 0.70, "B" }, { 0, "C" } }
local game
store.song = math.min(store.song or 1, #BOOK.song) -- there may be fewer than last time

local function again() game:go("ready") end

local function grade()
    for _, g in GRADES do
        if play.share() >= g[1] then return g[2] end
    end
    return "C"
end
on("song_over", function(ev)
    if ev.song == play.song then game:go("over", true) end
end)
function start()
    play.setup()
    game = phase.new({
        ready = {
            secs = 2.2,
            next = "play",
            start = function()
                local d = BOOK.song[store.song]
                play.close()
                board.banner(d.name, 2.2, { small = d.by })
            end,
        },
        play = {
            start = function() play.begin(BOOK.song[store.song], BOOK.late) end,
            tick = function(g)
                if play.spirit <= 0 then g:go("over", false) end
            end,
        },
        over = {
            start = function(g, done)
                g.done = done
                if done then
                    g.record = score.best("song" .. store.song, play.points)
                    audio:play("win")
                else
                    -- The notes stop where they are
                    play.song:stop()
                    audio:play("lose")
                    world:find("dancer"):play("droop", { hold = true })
                end
                board.banner(if done then `Grade {grade()}` else "Out of time", 2)
            end,
            tick = function(g)
                if g.t < 2.2 or not input:pressed("use") then return end
                if g.done then store.song = store.song % #BOOK.song + 1 end
                g:go("ready")
            end,
            draw = function(g)
                if g.t < 2.2 then return end
                local c = play.counts
                board.list({
                    { "Points", play.points, mark = g.record },
                    { "Most so far", score.record("song" .. store.song) or 0 },
                    { "Exact, good, just so", `{c[1]}, {c[2]}, {c[3]}` },
                    { "Missed", c[4] },
                    { "Longest row", play.best_row },
                }, { title = BOOK.song[store.song].name, w = 480 })
                board.press("use", if g.done then "Next song" else "Try again")
            end,
        },
    }, "ready")
end
function tick(dt)
    if input:pressed("pause") then menu.pause({ restart = again, note = CREDIT }) end
    play.tick(dt, game.name == "play")
end
function draw()
    -- The keys, in front of the line they belong to
    for lane = 1, 4 do
        local x, y = ui:project(play.place(lane, 0.8))
        local w = glyphs.width(`lane{lane}`, 40)
        glyphs.action(`lane{lane}`, x - w / 2, y, 40, if game.name == "over" then 0.3 else 0.9)
    end
    -- One line says it all, until the first notes have come
    if game.name ~= "over" and time.now < 9 then
        board.press({ "lane1", "lane2", "lane3", "lane4" }, "Press when the note crosses the line")
    end
    if game.name ~= "play" then return end
    board.bar(play.spirit, { at = "top left", text = BOOK.song[store.song].name, low = 0.25 })
    board.count(play.points, { at = "top right", icon = "star", key = "points" })
    if play.row >= 5 then board.count(play.row, { at = "top", text = "in a row", key = "row", size = 44 }) end
end
