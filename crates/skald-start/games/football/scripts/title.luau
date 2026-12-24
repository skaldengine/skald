-- The title: with each other or against each other, host a game, join one. scripts/start.luau says what `play` does.
local net = require("skald/net")
local menu = require("skald/menu")
local PORT = ":7461" -- the usual one, nobody has to know it. `port` in net.toml changes it
local T = {}
local play -- play(versus) begins a match

-- What others type to join, nil if this is not a host. `net.invite()` has a key in addition, for people elsewhere
function T.address()
    if not net.online or not net.server then return nil end
    local at = string.match(net.invite(), "^[^#]+") or ""
    return if string.sub(at, -#PORT) == PORT then string.sub(at, 1, -#PORT - 1) else at
end

local function trouble(why)
    local line = string.gsub(string.match(tostring(why), "[^\n]+") or "", "^runtime error: ", "")
    menu.ask({ title = "That did not work", text = line, choices = { { "OK" } } })
end

local function host()
    local function open(versus)
        local ok, why = pcall(net.host, { name = "TITLE" })
        if not ok then return trouble(why) end
        play(versus)
    end
    menu.ask({
        title = "Who plays whom?", text = "Everybody can change sides in the pause menu",
        choices = {
            { "All against the computer", function() open(false) end },
            { "Against each other", function() open(true) end },
        },
        back = function() end,
    })
end

-- Once we are in, the server's scene begins here and the script with it. If not, `closed` in scripts/start.luau
local function connect(address)
    local ok, why = pcall(net.join, address)
    if not ok then return trouble(why) end
    local shown = string.match(address, "^[^#]+") -- the rest is the key of that game
    menu.ask({ title = "Joining …", text = shown, choices = { { "Cancel", net.leave } }, back = net.leave })
end
local function enter()
    menu.enter({
        title = "Address of the host", text = "It is in the pause menu of the host", value = store.address or "",
        done = function(address)
            store.address = address
            connect(address)
        end,
    })
end
-- Games in this network. The list grows while one looks at it
local function join()
    local list = { { value = "", label = "Type an address …" } }
    local ok, why = pcall(net.find, function(games)
        while #list > 1 do
            table.remove(list)
        end
        for _, g in games do
            table.insert(list, {
                value = g.address, label = `{g.name}   {g.players} of {g.most} people`,
                missing = if not g.fits then "another version" elseif g.locked then "has a password"
                    elseif g.players >= g.most then "full" else nil,
            })
        end
    end)
    if not ok then print(`no search in this network: {why}`) end
    menu.pick({
        title = "Join a game", values = list, value = "",
        closed = function() net.find(nil) end,
        pick = function(at)
            if at == "" then enter() else connect(at) end
        end,
    })
end

-- o: { play = f(versus), trouble = text? }
function T.open(o)
    play = o.play
    menu.close()
    menu.title({
        title = "TITLE", sub = "Three against three",
        items = {
            { "Play against the computer", function() play(false) end },
            { "Play against each other", function() play(true) end },
            { "Host a game", host, stay = true },
            { "Join a game", join, stay = true },
            { "Settings", "settings" },
            { "Quit", "quit" },
        },
    })
    if o.trouble then trouble(o.trouble) end
end

return T
