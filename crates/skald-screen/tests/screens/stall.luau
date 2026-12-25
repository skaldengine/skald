return function(U, v, f)
    return function()
        return U.panel({
            w = 460,
            pad = 30,
            gap = 14,
            U.text("The stall", "heading"),
            U.row({
                w = "grow",
                justify = "between",
                U.text(`Coins: {v().coins}`, "small"),
                U.text(`Bread: {v().bread}`, "small"),
            }),
            U.rule({ w = "grow" }),
            U.button("Buy bread for 2", f.buy, { w = "grow", id = "buy", first = true, disabled = v().poor }),
            U.button("Leave", U.close, { w = "grow", id = "leave" }),
        })
    end,
        { modal = true, pause = true, dim = 0.4 }
end
