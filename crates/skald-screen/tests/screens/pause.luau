return function(U, v, f)
    local bad = U.color.bad
    return function()
        local keys = U.hint("menu_ok", "Choose", "caption")
        keys.at = "center"
        return U.panel({
            w = 420,
            pad = { 34, 40 },
            gap = 12,
            color = U.color.text,
            U.text("Paused", "title", { w = "grow", align = "center" }),
            U.button("Continue", U.close, { w = "grow", first = true, enter = { x = -40, time = 0.3 } }),
            U.button(nil, function() end, {
                turned = f.volume,
                focused = f.heard,
                w = "grow",
                gap = 16,
                U.text("Volume", "small", { w = "grow" }),
                U.bar({ w = 160, value = v().volume }),
            }),
            U.button("Settings", f.settings, { w = "grow", enter = { x = -40, time = 0.3, delay = 0.05 } }),
            U.button("Quit", f.quit, {
                w = "grow",
                line = U.faded(bad, 0.5),
                focus = { fill = U.faded(bad, 0.2), line = bad, scale = 1.03 },
            }),
            keys,
        })
    end,
        { modal = true, pause = true, dim = 0.55, rise = 18, order = 20, margin = 24, closed = f.resumed }
end
