-- scene: start
-- time: 10
-- Bot for `skald test`: turns the view and looks whether the cube is still where it belongs.
local cube = world:find("cube")
return function()
    if time.now > 3 then
        if not cube.alive then fail("the cube is gone") end
        if vector.magnitude(cam.target - cube.pos) > 2 then fail("the camera does not look at the cube") end
        pass("the cube floats and the camera turns around it")
    end
    return { look_x = 1 }
end
