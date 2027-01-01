local B = require("skald/menu/base")
local G = require("skald/glyphs")
local C = {}

local STEPS = { "left", "right", "quarter", "force", "throttle", "brake", "clutch", "handbrake" }
local OPTIONAL = { clutch = true, handbrake = true }

function C.open()
    local p = { raw = true, full = true, at = 1, good = 0, t = 0 }
    local function go(k)
        p.at, p.t, p.missed = k, 0, nil
        if k > #STEPS then
            settings:calibrate(nil)
            emit("setting", { key = "steering" })
            B.pop(p)
        else
            settings:calibrate(STEPS[k])
        end
    end
    function p.update(n, dt)
        p.t += dt
        p.good = math.max(0, p.good - dt)
        if n.back or n.pause or not settings.wheel then
            B.sound("back")
            return go(#STEPS + 1)
        end
        local done, found = settings:calibrated()
        if done and not found then
            B.sound("back")
            if STEPS[p.at] == "quarter" then
                settings:calibrate("quarter")
                p.missed, p.t = "turn_missed_quarter", 0
                return
            end
            p.missed, p.t = if settings.wheel_pulls == "unknown" then "turn_missed_weak" else "turn_missed_kept", 0
        elseif done then
            B.sound("ok")
            p.good = 0.8
            return go(p.at + 1)
        end
        if n.ok and p.t > 0.5 then
            B.sound("move")
            go(p.at + 1)
        end
    end
    function p.leave() settings:calibrate(nil) end
    function p.draw(k)
        local step = STEPS[math.min(p.at, #STEPS)]
        ui:rect(0, 0, ui.width, 1080, B.col("shade", 0.86 * k))
        local x = ui.width / 2
        B.text(x, 330, settings.wheel or "", 17, { align = 0.5, a = k, color = "dim" })
        local count = string.format("%d / %d", math.min(p.at, #STEPS), #STEPS)
        B.text(x, 400, count, 17, { align = 0.5, a = k, color = "accent" })
        local over = p.missed and step == "force"
        local what = if over then "turn_missed" else "turn_" .. step
        B.text(x, 470, B.say(what), 36, { align = 0.5, a = k, max = ui.width - 160 })
        local how = if p.at < 4 then "turn_hold_wheel" else "turn_hold_pedal"
        if step == "force" then how = "turn_hold_free" end
        if OPTIONAL[step] then how = "turn_skip" end
        how = p.missed or how
        B.text(x, 532, B.say(how), 20, { align = 0.5, a = 0.85 * k, color = "dim", max = ui.width - 160 })
        if p.good > 0 then B.text(x, 612, B.say("measured"), 20, { align = 0.5, a = k * p.good, color = "good" }) end
        local at = x - 190
        at += G.hint("menu_ok", B.say(if over then "turn_next" else "skip"), at, 740, 34, k) + 40
        G.hint("menu_back", B.say("done"), at, 740, 34, k)
    end
    go(1)
    B.push(p)
end

return C
