-- scene: erzaehlung
-- time: 150
-- Bot for `skald test`: watches the film, tries the wrong lamp, lights all three in their order and hears the end.
-- Fails when the film misses a cue, a task comes out of order, or a line does not stand as long as its speaker wants.
local dialogue, story = require("skald/dialogue"), require("skald/story")
local subtitles = require("skald/subtitles")
local hero, warden = world:find("hero"), world:find("warden")
local E = erzaehlung
local film = { at = {}, roll = 0, waved = false, dark = 99, fov = 0 }
local plan = { 3, 1, 2, 3 } -- the last lamp first, that has to be refused
local leg, tapped, slow = 1, 0, nil

local function expect(ok, text)
    if not ok then fail(text) end
end
local function to(p, near)
    if dist(hero.pos, p) < near then return nil end
    local d, ahead = vector.normalize(flat(p - hero.pos)), vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead), sprint = true }
end
local function tap()
    tapped += 1
    return if tapped % 15 == 0 then { use = true } else {}
end

local begun, last_fov = nil, nil
local function watch(dt)
    begun = begun or { pos = cam.pos, t = time.now }
    if not film.first then
        film.first = true
        -- cut = false: the flight begins where the game was
        expect(vector.magnitude(cam.pos - hero.pos) < 6, `the film begins {cam.pos - hero.pos} away from the hero`)
    end
    film.roll = math.max(film.roll, math.abs(cam.roll))
    film.dark = math.min(film.dark, world.env.exposure)
    film.waved = film.waved or warden.clip == "winken"
    -- The second shot runs at constant speed: every step of the angle is the same
    if cam.fov < 41 and cam.fov > 27 and film.waved and last_fov and last_fov > cam.fov then
        table.insert(film.at, (last_fov - cam.fov) / dt)
    end
    last_fov = cam.fov
end
local function after_film()
    expect(film.roll > 2, `the flight never tipped, most was {film.roll} degrees`)
    expect(film.dark < 1, `the light of the flight never came, darkest was {film.dark}`)
    expect(film.waved, "nobody waved in the film")
    expect(#film.at > 60, "the angle of the second shot stands still")
    for _, v in film.at do
        expect(math.abs(v - 4) < 0.4, `the angle runs at {v} degrees per second, linear means 4`)
    end
    for _, l in E.lampen do
        expect(not l.brennt, "a lamp still burns after the film")
    end
end
local ORDER = {
    "owl", "lamps_out",
    "begin lamp1", "done lamp1", "begin lamp2", "done lamp2", "begin lamp3", "done lamp3",
    "begin back", "done back",
}
local function over()
    for i, what in ORDER do
        expect(E.spur[i] == what, `step {i} was "{E.spur[i]}", expected "{what}"`)
    end
    expect(#E.spur == #ORDER, `{#E.spur} steps instead of {#ORDER}`)
    expect(E.falsch == 1, "the wrong lamp was not refused")
    expect(E.lohn == 3, `the conversation paid {E.lohn}, expected 3`)
    expect(E.breite > 200, "the task was never drawn")
    if not slow then return fail("the last line of the warden was never shown") end
    -- Eight letters per second in cast.toml, fifteen would be the rule
    expect(slow.secs > #slow.text / 9, `{#slow.text} letters stand only {slow.secs} s`)
    pass(`film, three lamps in order and the end after {math.floor(time.now)} s`)
end

return function(dt)
    if E.film then
        watch(dt)
        return {}
    end
    if E.film == nil or not story.current and not E.aus and not E.beschaeftigt then return {} end
    if not film.over then
        film.over = true
        after_film()
    end
    if E.aus then
        over()
        return {}
    end
    local line = subtitles.current()
    if dialogue.active and line and string.find(line.text, "Now they can") then slow = line end
    if dialogue.active or E.beschaeftigt then return {} end
    local i = plan[leg]
    if not i then return to(warden.pos, 1.7) or tap() end
    if E.lampen[i].brennt or leg == 1 and E.falsch == 1 then
        leg += 1
        return {}
    end
    return to(E.lampen[i].e.pos, 1.3) or tap()
end
