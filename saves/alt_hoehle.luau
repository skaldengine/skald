-- scene: hoehle
-- time: 30
local save = require("skald/save")
local t, da = 0, false
local function text(v)
    if type(v) ~= "table" then return if type(v) == "string" then string.format("%q", v) elseif type(v) == "number" then string.format("%.17g", v) else tostring(v) end
    local n, r = 0, {}
    for _ in v do n += 1 end
    if n > 0 and n == #v then
        for _, x in ipairs(v) do table.insert(r, text(x)) end
    else
        for k, x in pairs(v) do table.insert(r, "[" .. (if type(k) == "string" then string.format("%q", k) else tostring(k)) .. "]=" .. text(x)) end
    end
    return "{" .. table.concat(r, ",") .. "}"
end
return function(dt)
    t += dt
    if t > 1 and not da then da = true hin(76) end
    if t > 5 then
        local p = (spiel or hoehle)().h.e.pos
        store._probe = { p.x, p.y, p.z }
        save.write("bot", { picture = false })
        local _, data = _saves.read("bot")
        local s = text(data)
        for i = 1, #s, 200 do print("ALT|" .. string.sub(s, i, i + 199) .. "|") end
        pass("geschrieben")
    end
    return {}
end
