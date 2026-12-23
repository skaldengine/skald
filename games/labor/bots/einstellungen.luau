-- scene: einstellungen
-- time: 60
-- Bot for `skald test`: works through the menus with keys, pointer and controller and checks what each step changed.
-- It fails when the game moves behind an open menu, a value does not arrive, or a binding is lost.
local menu = require("skald/menu")
local base = require("skald/menu/base")

local out, step = {}, nil
local hero = world:find("hero")

local function press(name, n)
    for _ = 1, n or 1 do
        out = { [name] = true, pad = out.pad }
        coroutine.yield()
        out = { pad = out.pad }
        coroutine.yield()
    end
end
local function idle(n)
    for _ = 1, n do
        coroutine.yield()
    end
end
local function want(ok, text)
    if not ok then error(text, 0) end
end
local function page() return base.top() end

-- Mit den Tasten zu einer Option gehen
local function reach(key)
    local group = string.match(key, "^(%w+)%.")
    if key == "game.language" then
        group = "access"
    end
    for _ = 1, 12 do
        if page().tabs[page().tab].name == group then break end
        press("menu_next")
    end
    local t = page().tabs[page().tab]
    want(t.name == group, "no tab '" .. group .. "'")
    for _ = 1, 40 do
        if t.rows[t.at].key == key then return t.rows[t.at] end
        press("menu_down")
    end
    want(false, "no row '" .. key .. "'")
    return nil
end

local function values()
    -- Ein Schalter, ein Regler, eine Auswahl
    local before = settings:get("picture.depth_of_field")
    reach("picture.depth_of_field")
    press("menu_ok")
    want(settings:get("picture.depth_of_field") ~= before, "the switch did not change")
    press("menu_reset")
    want(settings:get("picture.depth_of_field") == before, "reset did not bring the default back")
    reach("picture.bloom")
    local bloom = settings:get("picture.bloom")
    press("menu_left", 3)
    want(settings:get("picture.bloom") == bloom - 30, "three steps left are not -30 %")
    reach("graphics.preset")
    settings:set("graphics.preset", "high")
    idle(2)
    press("menu_left")
    want(settings:get("graphics.preset") == "medium", "one step below high is not medium")
    reach("graphics.fog")
    press("menu_right")
    want(settings:get("graphics.preset") == "custom", "a single change does not make the preset custom")
    settings:set("graphics.preset", "high")
    want(settings:get("graphics.fog") ~= "low", "the preset did not bring its values back")
end

local function pointer()
    -- Den Regler der Helligkeit mit der Maus ziehen
    reach("picture.brightness")
    idle(20)
    out = { pad = false, pointer_x = 5, pointer_y = 5 }
    idle(2)
    local t = page().tabs[page().tab]
    local w = math.min(1660, ui.width - 120)
    local x, y = (ui.width - w) / 2 + 22, 218 + (t.at - 1 - t.shown + 0.5) * 54
    local wide = w * 0.6 - 40
    local side = wide * 0.46
    local at = x + wide - side + (side - 124 - 16) * 0.75
    out = { pad = false, pointer_x = at, pointer_y = y }
    idle(2)
    out = { pad = false, pointer_x = at, pointer_y = y, menu_click = true }
    idle(2)
    out = { pad = false, pointer_x = at, pointer_y = y }
    idle(2)
    local v = settings:get("picture.brightness")
    want(math.abs(v - 125) < 6, "a click at three quarters of the slider gave " .. v .. " %, expected 125 %")
    settings:reset("picture.brightness")
    out = { pad = true }
end

local function keys()
    settings:bind("dodge", "keys", 1, "KeyG")
    want(#settings:clashes("block", "keys", "KeyG") == 1, "a key used twice was not reported")
    for _, a in settings:actions() do
        if a.name == "dodge" then want(a.keys[1] == "KeyG", "the new key did not arrive") end
    end
    settings:reset_keys("dodge", "keys")
    want(#settings:clashes("block", "keys", "KeyG") == 0, "reset_keys did not free the key")
    -- Umbelegen im Menü, die Taste kommt wie vom Fenster
    for _ = 1, 12 do
        if page().tabs[page().tab].keys then break end
        press("menu_next")
    end
    local t = page().tabs[page().tab]
    press("menu_down")
    local a = t.rows[t.at].action
    press("menu_ok")
    want(page().raw, "the menu does not wait for a button")
    settings:_hear("Mode")
    idle(3)
    want(not page().raw, "the menu still waits after a button came")
    local got = nil
    for _, b in settings:actions() do
        if b.name == a.name then got = b end
    end
    want(table.find(got.pad, "Mode"), "the button did not arrive at '" .. a.name .. "'")
    settings:reset_keys(a.name, "pad")
end

local function run()
    idle(90)
    want(menu.is_open(), "the title is not open")
    want(time.dt > 0, "the game stands still behind the title")
    press("menu_down")
    press("menu_ok")
    want(page().full, "the title did not open the settings")
    values()
    pointer()
    keys()
    press("menu_back")
    want(not page().full, "back did not close the settings")
    press("menu_up")
    press("menu_ok")
    want(not menu.is_open(), "the title is still open")
    idle(30)
    -- Laufen, anhalten: hinter der Pause steht alles
    out = { y = 1, pad = true }
    idle(40)
    want(vector.magnitude(hero.vel) > 1, "the hero does not walk after the title")
    press("pause")
    out = { y = 1, pad = true }
    idle(5)
    local pos, now = hero.pos, time.now
    idle(30)
    want(menu.is_open(), "the pause menu did not open")
    want(time.now == now and dist(hero.pos, pos) < 0.001, "the game runs behind the pause menu")
    out = { pad = true }
    press("menu_back")
    idle(10)
    want(not menu.is_open() and time.scale == 1 and time.now > now, "the game does not go on after the pause")
    pass("title, settings, pointer, bindings and pause work")
end

return function()
    step = step or coroutine.create(run)
    if coroutine.status(step) == "dead" then return out end
    local ok, e = coroutine.resume(step)
    if not ok then fail(tostring(e)) end
    return out
end
