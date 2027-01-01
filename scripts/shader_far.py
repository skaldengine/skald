from shader_host import STEPS, numbers

FARS = ("the haze of [sky]", "haze with a cloud in front", "fog without [sky]")
EDGE = 33


def way(step):
    return 1000 ** (step / (STEPS - 1))


def far():
    wrong = []
    for name, row in zip(FARS, numbers("far_haze", len(FARS))):
        line = [r[0] for r in row]
        print(f"{name:29}", *(f"{way(s):.4g} km: {line[s]:.3f}" for s in (0, 20, 33, 34, 40, 56, 100)))
        steps = [abs(b - a) for a, b in row]
        if max(steps) > 0.001:
            wrong.append(f"{name}: at {way(steps.index(max(steps))):.0f} km it jumps by {max(steps):.3f}")
        if name != FARS[1] and any(b > a + 1e-6 for a, b in zip(line, line[1:])):
            wrong.append(f"{name}: something farther away stands in less of it")
        if line[EDGE + 7] > line[EDGE] - 0.01:
            wrong.append(f"{name}: beyond 10 km it does not grow any more")
    return wrong
