// The film at the top: six kinds of games. Without JavaScript the still pictures change; that needs only CSS.
// Left alone, the next one follows when a film ends.
(() => {
  const reel = document.querySelector("#reel");
  const hold = reel.querySelector("#pause");
  const picks = [...reel.querySelectorAll("input[name=kind]")];
  const calm = matchMedia("(prefers-reduced-motion: reduce)");
  const film = (pick) => reel.querySelector(`.reel .${pick.value} video`);
  const load = (v) => v && !v.src && (v.src = v.dataset.src);
  const now = () => picks.find((p) => p.checked);
  let stopped = calm.matches || Boolean(navigator.connection?.saveData);
  let seen = true;
  let still; // the clock of a picture without a film

  // Whoever clicked a choice or stands on it with the keyboard keeps it
  const follow = (pick) => {
    const at = picks.indexOf(pick);
    const next = reel.querySelector(".pick:focus-within") ? pick : picks[(at + 1) % picks.length];
    next.checked = true;
    next.dispatchEvent(new Event("change"));
  };
  const label = () => (hold.textContent = stopped ? "Play" : "Pause");
  const run = () => {
    for (const p of picks) {
      const v = film(p);
      if (v && p !== now()) v.pause();
    }
    const pick = now();
    const v = film(pick);
    const bar = pick.closest("label").style;
    clearInterval(still);
    if (stopped || !seen) return v?.pause();
    if (!v) {
      let done = 0;
      still = setInterval(() => {
        done += 0.1 / 7;
        bar.setProperty("--done", Math.min(done, 1));
        if (done >= 1) follow(pick);
      }, 100);
      return;
    }
    load(v);
    v.play().catch(() => {});
  };
  for (const [i, pick] of picks.entries()) {
    const v = film(pick);
    const bar = pick.closest("label");
    pick.addEventListener("change", () => {
      const row = bar.parentElement;
      row.scrollTo({ left: bar.offsetLeft - (row.clientWidth - bar.offsetWidth) / 2, behavior: "smooth" });
      if (v) v.currentTime = 0;
      run();
    });
    if (!v) continue;
    v.onplaying = () => {
      v.classList.add("on");
      load(film(picks[(i + 1) % picks.length]));
    };
    v.ontimeupdate = () => bar.style.setProperty("--done", v.duration ? v.currentTime / v.duration : 0);
    v.onended = () => follow(pick);
  }
  hold.hidden = false;
  hold.onclick = () => {
    stopped = !stopped;
    label();
    run();
  };
  calm.onchange = () => {
    stopped = calm.matches;
    label();
    run();
  };
  label();

  // Films further down run only while they can be seen, the one at the top as well
  const near = document.querySelectorAll("video[data-near]");
  const watch = new IntersectionObserver((all) => {
    for (const e of all) {
      if (e.target === reel) {
        seen = e.isIntersecting;
        run();
      } else if (e.isIntersecting && !stopped) {
        load(e.target);
        e.target.onplaying = () => e.target.classList.add("on");
        e.target.play().catch(() => {});
      } else e.target.pause();
    }
  });
  [reel, ...near].forEach((e) => watch.observe(e));
})();
